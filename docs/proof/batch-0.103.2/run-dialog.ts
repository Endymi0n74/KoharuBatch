// Drives the packaged app's own `start_batch` command over the CEF debugger,
// which is the exact path the batch dialog uses: Tauri invoke + progress
// channel. Usage: bun run-dialog.ts <input> <output> [translator|auto]
const port = process.env.CDP_PORT ?? "9333";
const input = process.argv[2];
const output = process.argv[3];
const requested = process.argv[4] ?? "auto";
const translator = requested === "auto" ? null : requested;
if (!input || !output) {
  console.error("usage: bun run-dialog.ts <input> <output> [translator|auto]");
  process.exit(2);
}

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
function send(method: string, params: unknown) {
  const id = ++seq;
  ws.send(JSON.stringify({ id, method, params }));
  return new Promise<any>((resolve) => pending.set(id, resolve));
}
async function evaluate<T>(expression: string): Promise<T> {
  const response = await send("Runtime.evaluate", {
    expression,
    returnByValue: true,
    awaitPromise: true,
  });
  if (response.result?.exceptionDetails) {
    throw new Error(JSON.stringify(response.result.exceptionDetails).slice(0, 2000));
  }
  return response.result?.result?.value as T;
}

const start = (input: string, output: string, translator: string | null) => `(() => {
  const run = { done: false, ok: false, lines: [], started: Date.now(), ms: 0, result: null, error: null };
  window.__koharuRun = run;
  const id = window.__TAURI_INTERNALS__.transformCallback((raw) => {
    if (raw && typeof raw === "object" && "message" in raw) {
      run.lines.push({ at: Date.now() - run.started, line: String(raw.message) });
    }
  });
  window.__TAURI_INTERNALS__.invoke("start_batch", {
    input: ${JSON.stringify(input)},
    output: ${JSON.stringify(output)},
    lang: "fr-FR",
    translator: ${JSON.stringify(translator)},
    onProgress: "__CHANNEL__:" + id,
  }).then((result) => {
    run.ok = true; run.result = result; run.ms = Date.now() - run.started; run.done = true;
  }).catch((error) => {
    run.error = String(error); run.ms = Date.now() - run.started; run.done = true;
  });
  return true;
})()`;

await evaluate(start(input, output, translator));
const deadline = Date.now() + 8 * 60 * 1000;
let seen = 0;
while (Date.now() < deadline) {
  await new Promise((resolve) => setTimeout(resolve, 2000));
  const state = await evaluate<any>("JSON.stringify(window.__koharuRun)");
  const run = JSON.parse(state);
  for (; seen < run.lines.length; seen++) {
    console.error(`[${(run.lines[seen].at / 1000).toFixed(1)}s] ${run.lines[seen].line}`);
  }
  if (run.done) {
    console.log(JSON.stringify({ requested: translator ?? "auto", ...run }, null, 2));
    ws.close();
    process.exit(run.ok ? 0 : 1);
  }
}
console.error("timed out waiting for start_batch");
ws.close();
process.exit(1);
