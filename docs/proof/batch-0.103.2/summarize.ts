// Per-page timings from a dialog run's captured progress lines.
const data = JSON.parse(await Bun.file(process.argv[2] ?? "dialog-auto.json").text());
const secs = (entry: any) => entry.at / 1000;
const of = (stage: string) => data.lines.filter((entry: any) => entry.line.startsWith(`${stage} done on`));

const detect = of("detect");
const inpaint = of("inpaint");
const translate = of("translate");
const last = data.lines[data.lines.length - 1];

const rows: string[] = [];
let previous = secs(inpaint[inpaint.length - 1]);
translate.forEach((entry: any, index: number) => {
  rows.push(`| ${index + 1} | ${(secs(entry) - previous).toFixed(1)} |`);
  previous = secs(entry);
});
console.log(rows.join("\n"));
console.log(
  JSON.stringify(
    {
      pages: translate.length,
      imagePhase: +(secs(inpaint[inpaint.length - 1]) - secs(detect[0])).toFixed(1),
      translatePhase: +(secs(translate[translate.length - 1]) - secs(translate[0])).toFixed(1),
      modelLoad: +(secs(translate[0]) - secs(inpaint[inpaint.length - 1])).toFixed(1),
      longestPage: Math.max(...translate.map((entry: any, i: number) =>
        secs(entry) - (i === 0 ? secs(inpaint[inpaint.length - 1]) : secs(translate[i - 1])))),
      engine: last.line,
      wall: data.ms,
    },
    null,
    1,
  ),
);
