# koharu-batch

One chapter through KoharuBatch's stages from a terminal, without the window:
a folder of page images, a `.cbz`, or one image in, one rendered PNG per page
out.

## What a run does

`run` imports the pages into a temporary project, runs the app's own pipeline
over them — detection, recognition, inpainting, translation — and renders each
translated page into the output folder. The project is working state and is
removed with the run; the images are the result.

- **The same folder or another.** `--output` may be the input folder. A
  rendered page keeps its source's stem (`001.jpg` → `001.png`), so a chapter
  keeps its order and its mapping; a page whose rendered name would replace its
  own scan takes `001-translated.png` instead. Nothing a run did not write is
  overwritten.
- **A page's folder is kept.** Pages below the input folder are exported below
  the output folder (`ch1/001.jpg` → `out/ch1/001.png`), so two folders'
  `001.png` never share a name.
- **The chapter's texts.** `report` prints every block's source and translation
  from a `.khr` project, as Markdown, with JSON when asked.

## The translation model

`--translator auto`, the default, asks the runtime for the GPU KoharuBatch
starts on, reads the card's memory, and takes the best translation model of the
catalog whose whole peak fits. The budget is 80% of the card: a chapter keeps
its translator and the three image models resident for its whole run, so a model
loaded to the brim gets a shrunk context and slower pages instead of better
translations. `--vram-budget MIB` overrides it, and `koharu-batch models` prints
every candidate with what it takes and whether it fits.

The catalog is `koharu-llm`'s, so a model added there joins the choice. The
preference order lives in `src/machine.rs`: the translation-specialized models,
larger before smaller. Estimates use the weights' size in the store once they
are downloaded, and the parameter count at the quantization's bytes per
parameter before.

A model that cannot fit is refused before a page is read, naming its estimate
and the budget. A machine without a GPU the runtime can start on has no local
translation; name a hosted `--translator` instead.

## Verifying

```sh
cargo test -p koharu-batch
cargo run --release -p koharu-batch -- models
cargo run --release -p koharu-batch -- run --input pages --output translated
```

`run` prints the machine, the model it picked and what it takes before the
first page, then one line per finished page stage, then the page count and the
elapsed time.
