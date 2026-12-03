// Drives the installed app's real interface over CEF's debugger with mouse
// events, so the batch dialog is exercised as a user would, not by invoking
// `start_batch` directly. Usage:
//   bun drive-ui.ts dump [filter]
//   bun drive-ui.ts click "<text|css:selector>" 
//   bun drive-ui.ts eval "<expression>"
//   bun drive-ui.ts shot <path>
//   bun drive-ui.ts key <key>
const port = process.env.CDP_PORT ?? "9336";
const [action, ...rest] = process.argv.slice(2);

const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const page = targets.find(
  (target: any) => target.type === "page" && String(target.url).startsWith("http://tauri.localhost/"),
);
if (!page) {
  console.error("no page target", JSON.stringify(targets));
  process.exit(1);
}

const ws = new WebSocket(page.webSocketDebuggerUrl);
await new Promise<void>((resolve, reject) => {
  ws.onopen = () => resolve();
  ws.onerror = (event: any) => reject(new Error(`debugger socket: ${event?.message ?? "error"}`));
});
let seq = 0;
const pending = new Map<number, (message: any) => void>();
ws.onmessage = (event) => {
  const message = JSON.parse(String(event.data));
  if (message.id && pending.has(message.id)) {
    pending.get(message.id)!(message);
    pending.delete(message.id);
  }
};
function send(method: string, params: unknown = {}) {
  const id = ++seq;
  ws.send(JSON.stringify({ id, method, params }));
  return new Promise<any>((resolve) => pending.set(id, resolve));
}
async function evaluate<T>(expression: string): Promise<T> {
  const response = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  if (response.result?.exceptionDetails) {
    throw new Error(JSON.stringify(response.result.exceptionDetails).slice(0, 2000));
  }
  return response.result?.result?.value as T;
}

const findExpression = (needle: string) => `(() => {
  const needle = ${JSON.stringify(needle)};
  const nodes = [...document.querySelectorAll('button, [role="button"], [role="menuitem"], a, input, [aria-label]')];
  const visible = nodes.filter((node) => {
    const rect = node.getBoundingClientRect();
    return rect.width > 0 && rect.height > 0;
  });
  const bySelector = needle.startsWith('css:') ? document.querySelector(needle.slice(4)) : null;
  const match = bySelector ?? visible.find((node) => {
    const text = (node.innerText || node.value || '').trim();
    const aria = node.getAttribute('aria-label') || '';
    return text === needle || aria === needle || text.includes(needle) || aria.includes(needle);
  });
  if (!match) return { found: false, candidates: visible.map((node) => ({
    text: (node.innerText || node.value || '').trim().slice(0, 80),
    aria: node.getAttribute('aria-label') || '',
    tag: node.tagName,
    disabled: Boolean(node.disabled),
  })).slice(0, 40) };
  match.scrollIntoView({ block: 'center' });
  const rect = match.getBoundingClientRect();
  return { found: true, x: rect.x + rect.width / 2, y: rect.y + rect.height / 2,
    text: (match.innerText || match.value || '').trim().slice(0, 120),
    aria: match.getAttribute('aria-label') || '', disabled: Boolean(match.disabled) };
})()`;

async function clickPoint(x: number, y: number, count = 1) {
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y, button: "none" });
  await send("Input.dispatchMouseEvent", { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: count });
  await send("Input.dispatchMouseEvent", { type: "mouseReleased", x, y, button: "left", buttons: 0, clickCount: count });
  await new Promise((resolve) => setTimeout(resolve, 350));
}

if (action === "dump") {
  const filter = rest[0] ?? "";
  const result = await evaluate(`(() => {
    const nodes = [...document.querySelectorAll('button, [role="button"], [role="menuitem"], input, [aria-label]')];
    return nodes.map((node) => {
      const rect = node.getBoundingClientRect();
      return {
        tag: node.tagName,
        text: (node.innerText || node.value || '').trim().slice(0, 90),
        aria: node.getAttribute('aria-label') || '',
        disabled: Boolean(node.disabled),
        x: Math.round(rect.x), y: Math.round(rect.y),
        w: Math.round(rect.width), h: Math.round(rect.height),
      };
    }).filter((node) => node.w > 0 && node.h > 0)
      .filter((node) => ${JSON.stringify(filter)} === '' ||
        node.text.includes(${JSON.stringify(filter)}) || node.aria.includes(${JSON.stringify(filter)}));
  })()`);
  console.log(JSON.stringify(result, null, 1));
} else if (action === "click") {
  const needle = rest.join(" ");
  const target = await evaluate<any>(findExpression(needle));
  if (!target.found) {
    console.error("not found", JSON.stringify(target.candidates, null, 1));
    process.exit(1);
  }
  await clickPoint(target.x, target.y);
  console.log(JSON.stringify(target));
} else if (action === "eval") {
  console.log(JSON.stringify(await evaluate(rest.join(" ")), null, 1));
} else if (action === "shot") {
  const screenshot = await send("Page.captureScreenshot", { format: "png" });
  const data = screenshot.result?.data;
  if (!data) {
    console.error("no screenshot data", JSON.stringify(screenshot).slice(0, 500));
    process.exit(1);
  }
  await Bun.write(rest[0], Buffer.from(data, "base64"));
  console.log(rest[0]);
} else if (action === "start") {
  // Times a run from the mouse press on the run button to the dialog closing.
  const needle = rest[0] ?? "Démarrer";
  const target = await evaluate<any>(findExpression(needle));
  if (!target.found) {
    console.error("not found", JSON.stringify(target.candidates, null, 1));
    process.exit(1);
  }
  const started = Date.now();
  await clickPoint(target.x, target.y);
  const deadline = Date.now() + 10 * 60 * 1000;
  let closedAt: number | null = null;
  while (Date.now() < deadline) {
    await new Promise((resolve) => setTimeout(resolve, 200));
    const open = await evaluate("Boolean(document.querySelector('[role=dialog]'))");
    if (!open) {
      closedAt = Date.now();
      break;
    }
  }
  console.log(JSON.stringify({ button: target.text, started, closedAt, ms: closedAt ? closedAt - started : null }));
} else if (action === "key") {
  const key = rest[0];
  await send("Input.dispatchKeyEvent", { type: "keyDown", key });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key });
} else {
  console.error("usage: dump | click <text> | eval <js> | shot <path> | key <key>");
  process.exit(2);
}
ws.close();
