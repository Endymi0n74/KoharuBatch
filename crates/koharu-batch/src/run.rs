//! One chapter: its pages imported into a temporary working project, the stages
//! run over them, and the rendered pages left in the output folder under their
//! source's names.

use std::{
    collections::{BTreeSet, HashMap},
    fmt::{self, Display},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result, bail, ensure};
use koharu_llm::profile::Term;
use koharu_pipeline::{Event, Outcome, Pipeline, PipelineConfig, Request, Stage, Target};
use koharu_renderer::Renderer;
use koharu_scene::{Edit, Hash, Op, PageId, Session};
use parking_lot::Mutex;
use serde_json::json;

use crate::{
    cli::Run,
    export::Export,
    machine,
    source::{self, Page},
};

// The working project file name inside the temporary work folder.
const PROJECT_FILE: &str = "project.khr";

/// A page stage that failed for the page's own reason, numbered from 1 in
/// reading order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PageFailure {
    pub(crate) page: usize,
    pub(crate) stage: Stage,
    pub(crate) reason: String,
}

impl PageFailure {
    /// One progress line, naming the stage once.
    fn line(&self) -> String {
        format!(
            "{} failed on page {}: {}",
            self.stage, self.page, self.reason
        )
    }
}

/// A chapter that finished with pages failed, with how many and which.
#[derive(Debug)]
pub(crate) struct PageFailures(pub(crate) Vec<PageFailure>);

impl Display for PageFailures {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&summary(&self.0))
    }
}

impl std::error::Error for PageFailures {}

/// One final line naming the number of failed pages, each page, and its unique
/// reason.
fn summary(failures: &[PageFailure]) -> String {
    let pages = if failures.len() == 1 { "page" } else { "pages" };
    let details = failures
        .iter()
        .map(|failure| {
            format!(
                "page {} ({} failed: {})",
                failure.page, failure.stage, failure.reason
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    format!("{} {pages} failed: {details}", failures.len())
}

pub async fn run(arguments: &Run) -> Result<()> {
    let started = Instant::now();
    let output = &arguments.output;
    if output.is_file() {
        bail!(
            "{} is a file, not a folder; pick a folder for the translated images",
            output.display()
        );
    }
    fs_err::create_dir_all(output)?;
    let translator = translator(arguments).await?;
    let config = config(arguments, translator)?;
    let pages = source::pages(&arguments.input)?;
    let export = Export::new(output, &pages);
    // The project is only working state: keep it outside the folder whose
    // contents are the rendered pages.
    let work = tempfile::Builder::new()
        .prefix("koharu-batch-")
        .tempdir()
        .context("couldn't create a temporary work folder")?;
    let session = import(pages, &work.path().join(PROJECT_FILE))?;
    let page_ids: Vec<PageId> = session
        .lock()
        .project()
        .pages()
        .map(|page| page.id)
        .collect();
    let (target, selected) = match &arguments.pages {
        None => (Target::Project, page_ids.len()),
        Some(range) => {
            let chosen = chosen(range, &page_ids)?;
            let selected = chosen.len();
            (Target::Pages(chosen), selected)
        }
    };
    // The pages the run renders: the whole chapter, or those it names, in
    // reading order and with their place in the chapter's names.
    let exported: Vec<(usize, PageId)> = page_ids
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, page)| match &target {
            Target::Project => true,
            Target::Pages(chosen) => chosen.contains(page),
            _ => unreachable!("a run works on pages"),
        })
        .collect();
    let stages = stages(&arguments.stages)?;
    // The app's dialog counts this line with the per-stage ones below, so it
    // stays one line before them.
    println!("{} page stages to run", selected * stages.len());
    let page_numbers: Arc<HashMap<PageId, usize>> = Arc::new(
        page_ids
            .iter()
            .copied()
            .enumerate()
            .map(|(index, page)| (page, index + 1))
            .collect(),
    );
    let pipeline = Pipeline::new(config);
    // A chapter's image stages and its translation run one after the other:
    // both use the same card, and a 7B translator decoding beside detection
    // and inpainting gets a fraction of it. Measured on the reference 8 GiB
    // card, a page's translation took 1 s alone and 15 s with a chapter's
    // image stages in flight, which made twenty pages take ten minutes.
    let (imaging, translating): (BTreeSet<Stage>, BTreeSet<Stage>) = stages
        .iter()
        .copied()
        .partition(|stage| *stage != Stage::Translate);
    let mut failures = Vec::new();
    if !imaging.is_empty() {
        let history = execute(
            &pipeline,
            &session,
            &target,
            imaging,
            arguments.wait,
            Arc::clone(&page_numbers),
        )
        .await?;
        merge_failures(&mut failures, &history, &page_numbers);
    }
    if !translating.is_empty() {
        let history = execute(
            &pipeline,
            &session,
            &target,
            translating,
            arguments.wait,
            Arc::clone(&page_numbers),
        )
        .await?;
        merge_failures(&mut failures, &history, &page_numbers);
    }
    {
        let session = session.lock();
        for (index, page) in &exported {
            let path = export.path(*index);
            if let Some(folder) = path.parent() {
                fs_err::create_dir_all(folder)?;
            }
            render(&session, path, *page)?;
        }
    }
    drop(session);
    drop(work);
    println!(
        "{} pages in {:.1}s; images at {}",
        exported.len(),
        started.elapsed().as_secs_f64(),
        output.display()
    );
    if failures.is_empty() {
        return Ok(());
    }
    failures.sort_by_key(|failure| failure.page);
    Err(PageFailures(failures).into())
}

/// Runs `stages` on `target` and waits for the run to end, or `wait` seconds.
async fn execute(
    pipeline: &Pipeline,
    session: &Arc<Mutex<Session>>,
    target: &Target,
    stages: BTreeSet<Stage>,
    wait: u64,
    pages: Arc<HashMap<PageId, usize>>,
) -> Result<Vec<Event>> {
    let request = Request {
        target: target.clone(),
        stages,
        config: None,
    };
    let progress = tokio::spawn(progress(pipeline.events(), pages));
    let run = pipeline
        .run(Arc::clone(session), request)
        .context("the run wasn't queued")?;
    let history = pipeline.history(run, Duration::from_secs(wait)).await?;
    // The task ends on the run's `Ended` event, which `history` has already
    // seen: aborting it here would drop the stage lines queued behind them.
    if matches!(history.last(), Some(Event::Ended { .. })) {
        let _ = progress.await;
    } else {
        progress.abort();
    }
    outcome(&history, wait)?;
    Ok(history)
}

/// The project to work on: a new one imported from the chapter's pages in the
/// temporary work folder.
fn import(pages: Vec<Page>, output: &Path) -> Result<Arc<Mutex<Session>>> {
    ensure!(!output.exists(), "{} already exists", output.display());
    let mut session =
        Session::create(output).with_context(|| format!("couldn't create {}", output.display()))?;
    let mut ops = Vec::with_capacity(pages.len() * 2);
    for (index, page) in pages.into_iter().enumerate() {
        let background = Some(Hash::of(&page.bytes));
        ops.push(Op::AddFile { bytes: page.bytes });
        ops.push(Op::AddPage {
            id: None,
            index,
            size: None,
            background,
        });
    }
    session
        .apply(Edit {
            label: "Import".to_owned(),
            ops,
        })
        .context("the pages weren't imported")?;
    Ok(Arc::new(Mutex::new(session)))
}

/// Renders one page as a PNG at `path`.
fn render(session: &Session, path: PathBuf, page: PageId) -> Result<()> {
    let rendered = Renderer::get().render(session, page)?.rasterize()?;
    rendered.image.save(&path)?;
    Ok(())
}

/// What a run told, as the terminal's word on it.
fn outcome(history: &[Event], wait: u64) -> Result<()> {
    let finished = history
        .iter()
        .filter(|event| matches!(event, Event::Finished { .. }))
        .count();
    match history.last() {
        Some(Event::Ended {
            outcome: Outcome::Done,
            ..
        }) => Ok(()),
        Some(Event::Ended {
            outcome: Outcome::Failed { stage, reason, .. },
            ..
        }) => bail!("{stage} failed: {reason}"),
        Some(Event::Ended {
            outcome: Outcome::Stopped,
            ..
        }) => bail!("the run stopped after {finished} page stages"),
        _ => bail!("the run didn't finish within {wait}s after {finished} page stages"),
    }
}

/// One line per page stage the run finishes or fails on, so a chapter of
/// thirty pages says where it is.
async fn progress(
    mut events: tokio::sync::broadcast::Receiver<Event>,
    pages: Arc<HashMap<PageId, usize>>,
) {
    while let Ok(event) = events.recv().await {
        match event {
            Event::Finished { page, stage, .. } => println!("{stage} done on {page}"),
            Event::Failed {
                page,
                stage,
                reason,
                ..
            } => {
                let failure = PageFailure {
                    page: pages[&page],
                    stage,
                    reason,
                };
                println!("{}", failure.line());
            }
            Event::Ended { .. } => break,
            _ => {}
        }
    }
}

/// Adds the unique failed pages in `history` to `failures`, numbered in the
/// chapter's reading order.
fn merge_failures(
    failures: &mut Vec<PageFailure>,
    history: &[Event],
    pages: &HashMap<PageId, usize>,
) {
    for event in history {
        let Event::Failed {
            page,
            stage,
            reason,
            ..
        } = event
        else {
            continue;
        };
        let page = pages[page];
        if !failures.iter().any(|seen| seen.page == page) {
            failures.push(PageFailure {
                page,
                stage: *stage,
                reason: reason.clone(),
            });
        }
    }
}

/// The app's pipeline settings, as the flags name them. A model or a language
/// the pipeline doesn't know fails here, before any page is read.
fn config(arguments: &Run, translator: String) -> Result<PipelineConfig> {
    let glossary = arguments
        .glossary
        .iter()
        .map(|pair| term(pair))
        .collect::<Result<Vec<_>>>()?;
    let settings = json!({
        "detector": { "model": arguments.detector },
        "recognizer": { "model": arguments.ocr },
        "inpainter": { "model": arguments.inpainting },
        "translator": {
            "model": translator,
            "target": arguments.target,
            "instructions": arguments.instructions.clone().unwrap_or_default(),
            "glossary": glossary,
            "temperature": arguments.deterministic.then_some(0.0),
        },
    });
    serde_json::from_value(settings)
        .context("a flag names a model or a language the pipeline doesn't know")
}

/// The translation model to load: the flag's own reference, or the best one
/// this machine fits.
async fn translator(arguments: &Run) -> Result<String> {
    let budget = arguments
        .vram_budget
        .map(|mebibytes| mebibytes * 1024 * 1024);
    if arguments.translator != "auto" {
        let reference = arguments.translator.clone();
        if let Some(budget) = budget
            && let Some((model, estimate)) = machine::of_reference(&reference)
            && estimate.total > budget
        {
            bail!(
                "{} is estimated at {}, over the {} budget: name a smaller --translator or raise --vram-budget",
                model.name,
                estimate.display(),
                machine::gigabytes(budget)
            );
        }
        println!("translator {reference}");
        return Ok(reference);
    }
    let machine = machine::Machine::probe().await?;
    let budget = budget.unwrap_or_else(|| machine.budget());
    let choice = machine::choose(&arguments.target, budget)?;
    println!("machine {}", machine.device.description);
    println!(
        "budget {} of the {} card",
        machine::gigabytes(choice.budget),
        machine::gigabytes(machine.total)
    );
    match &choice.refused {
        Some((reference, estimate)) => println!(
            "translator {} at {}; {reference} is {} and doesn't fit",
            choice.reference,
            choice.estimate.display(),
            estimate.display()
        ),
        None => println!(
            "translator {} at {}",
            choice.reference,
            choice.estimate.display()
        ),
    }
    if !choice.estimate.downloaded {
        println!("the weights download before the first page");
    }
    Ok(choice.reference)
}

/// A `SOURCE=TARGET` pair of the command line.
fn term(pair: &str) -> Result<Term> {
    let (source, target) = pair
        .split_once('=')
        .with_context(|| format!("`{pair}` isn't SOURCE=TARGET"))?;
    let (source, target) = (source.trim(), target.trim());
    ensure!(
        !source.is_empty() && !target.is_empty(),
        "`{pair}` names no term"
    );
    Ok(Term {
        source: source.to_owned(),
        target: target.to_owned(),
        note: None,
    })
}

/// The stages to run: all of them, in page order, unless the flags name some.
fn stages(names: &[String]) -> Result<BTreeSet<Stage>> {
    if names.is_empty() {
        return Ok([
            Stage::Detect,
            Stage::Recognize,
            Stage::Inpaint,
            Stage::Translate,
        ]
        .into_iter()
        .collect());
    }
    let stages = names
        .iter()
        .map(|name| serde_json::from_value(json!(name)))
        .collect::<Result<BTreeSet<Stage>, _>>()
        .context("a flag names a stage the pipeline doesn't have")?;
    Ok(stages)
}

/// The pages a `1-10,15` range names, as the project holds them.
fn chosen(range: &str, pages: &[PageId]) -> Result<Vec<PageId>> {
    let mut chosen = Vec::new();
    for part in range
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
    {
        match part.split_once('-') {
            Some((first, last)) => {
                let (first, last) = (first.trim().parse()?, last.trim().parse()?);
                ensure!(first >= 1 && first <= last, "`{part}` isn't a range");
                for index in first..=last {
                    chosen.push(page(pages, index)?);
                }
            }
            None => chosen.push(page(pages, part.parse()?)?),
        }
    }
    ensure!(!chosen.is_empty(), "`{range}` names no page");
    Ok(chosen)
}

fn page(pages: &[PageId], index: usize) -> Result<PageId> {
    let after = index.checked_sub(1).context("pages count from 1")?;
    pages
        .get(after)
        .copied()
        .with_context(|| format!("there is no page {index}"))
}

#[cfg(test)]
mod tests {
    use clap::Parser as _;
    use koharu_pipeline::RunId;

    use super::*;
    use crate::cli::{Arguments, Command};

    fn parse(arguments: &[&str]) -> Run {
        let parsed = Arguments::parse_from(arguments.iter().copied());
        let Command::Run(run) = parsed.command else {
            panic!("the arguments name a run");
        };
        *run
    }

    #[test]
    fn deterministic_translates_at_temperature_zero() {
        let arguments = parse(&[
            "koharu-batch",
            "run",
            "--input",
            "pages",
            "--output",
            "chapter_output",
            "--deterministic",
        ]);
        let config = config(&arguments, "koharu/hy-mt2-7b:Q4_K_M".to_owned())
            .expect("the model and language are known");
        assert_eq!(config.translator.temperature, Some(0.0));
    }

    #[test]
    fn an_unknown_target_fails_before_a_page_is_read() {
        let arguments = parse(&[
            "koharu-batch",
            "run",
            "--input",
            "pages",
            "--output",
            "chapter_output",
            "--target",
            "xx",
        ]);
        assert!(config(&arguments, "koharu/hy-mt2-7b:Q4_K_M".to_owned()).is_err());
    }

    #[test]
    fn failed_pages_are_counted_and_reported_with_one_reason_each() {
        let pages = [
            PageId(koharu_scene::Uuid::now_v7()),
            PageId(koharu_scene::Uuid::now_v7()),
            PageId(koharu_scene::Uuid::now_v7()),
        ];
        let numbers = HashMap::from([(pages[0], 1), (pages[1], 2), (pages[2], 3)]);
        let cut_off = "the model's answer ran on too long and was cut off";
        let blank = "the answer leaves text 01 blank";
        let history = [
            Event::Queued {
                run: RunId(0),
                steps: 6,
            },
            Event::Failed {
                run: RunId(0),
                page: pages[2],
                stage: Stage::Translate,
                reason: blank.to_owned(),
            },
            Event::Failed {
                run: RunId(0),
                page: pages[1],
                stage: Stage::Translate,
                reason: cut_off.to_owned(),
            },
            Event::Failed {
                run: RunId(0),
                page: pages[1],
                stage: Stage::Translate,
                reason: "a repeated failure on the same page".to_owned(),
            },
            Event::Finished {
                run: RunId(0),
                page: pages[0],
                stage: Stage::Translate,
            },
            Event::Ended {
                run: RunId(0),
                outcome: Outcome::Done,
            },
        ];
        assert!(outcome(&history, 30).is_ok(), "the run itself completed");

        let mut failures = Vec::new();
        merge_failures(&mut failures, &history[..history.len() - 1], &numbers);
        failures.sort_by_key(|failure| failure.page);
        assert_eq!(failures.len(), 2);
        assert_eq!(failures[0].page, 2);
        assert_eq!(failures[0].reason, cut_off);
        assert_eq!(failures[1].page, 3);
        assert_eq!(failures[1].reason, blank);

        let line = failures[0].line();
        assert_eq!(line, format!("translate failed on page 2: {cut_off}"));
        assert_eq!(line.matches("translate failed").count(), 1);

        let error = PageFailures(failures).to_string();
        assert!(error.starts_with("2 pages failed: page 2 "), "{error}");
        assert!(
            !error.contains("translate failed: translate failed"),
            "{error}"
        );
        assert_eq!(error.matches("translate failed").count(), 2, "{error}");
        assert!(error.contains(cut_off) && error.contains(blank), "{error}");
        assert!(!error.contains("a repeated failure"), "{error}");
    }

    #[test]
    fn a_run_level_failure_keeps_one_stage_prefix() {
        let page = PageId(koharu_scene::Uuid::now_v7());
        let history = [Event::Ended {
            run: RunId(0),
            outcome: Outcome::Failed {
                page,
                stage: Stage::Translate,
                reason: "the provider was unreachable".to_owned(),
            },
        }];
        let error = outcome(&history, 30).expect_err("a failed run").to_string();
        assert_eq!(error, "translate failed: the provider was unreachable");
        assert_eq!(error.matches("translate failed").count(), 1);
    }

    #[test]
    fn render_writes_each_page_at_its_own_size() {
        if koharu_renderer::Gpu::get().is_err() {
            eprintln!("skipped without a GPU");
            return;
        }
        let directory = tempfile::tempdir().expect("a temporary folder");
        let output_dir = directory.path().join("pages");
        fs_err::create_dir_all(&output_dir).expect("created output folder");
        let mut session = Session::create(directory.path().join(PROJECT_FILE)).expect("a project");
        let ops = [
            json!({"op": "add_page", "id": "$first", "index": 0, "size": {"width": 40, "height": 30}}),
            json!({"op": "add_page", "id": "$second", "index": 1, "size": {"width": 20, "height": 60}}),
            json!({"op": "add_layer", "page": "$first", "index": 0, "layer": {
                "kind": "shape", "path": "M0 0 H40 V30 H0 Z", "fill": [1.0, 0.0, 0.0, 1.0]}}),
        ]
        .into_iter()
        .map(|op| serde_json::from_value(op).expect("an op"))
        .collect();
        let change = session
            .apply(Edit {
                label: "pages".to_owned(),
                ops,
            })
            .expect("an edit");
        let [first, second] = change.pages.added[..] else {
            panic!("two pages");
        };
        render(&session, output_dir.join("image1.png"), first).expect("the first page");
        render(&session, output_dir.join("image2.png"), second).expect("the second page");
        let drawn = image::open(output_dir.join("image1.png"))
            .expect("the first PNG")
            .to_rgba8();
        assert_eq!((drawn.width(), drawn.height()), (40, 30));
        let pixel = drawn.get_pixel(20, 15).0;
        assert!(pixel[3] == 255 && pixel[0] > 200, "{pixel:?}");
        let empty = image::open(output_dir.join("image2.png"))
            .expect("the second PNG")
            .to_rgba8();
        assert_eq!((empty.width(), empty.height()), (20, 60));
    }
}
