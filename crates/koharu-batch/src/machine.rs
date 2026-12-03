//! The machine a chapter runs on, and the translation model that fits it best.
//!
//! `auto` asks the runtime for the GPU KoharuBatch starts on, reads the memory
//! that card has, and picks the best translation model of the catalog whose
//! whole peak fits. A chapter keeps its translator and the three image models
//! resident from its first page to its last, so the budget leaves the card a
//! fifth of its memory: a model loaded to the brim gets a context shrunk to
//! what is left, and its pages slow down instead of its translations
//! improving.
//!
//! The estimates are the catalog's weights — the file's own size once it is
//! downloaded, and elsewhere the parameter count at the quantization's bytes
//! per parameter — plus the context and the image models, which peak at about
//! 0.9 GiB together on the reference machine. They exist to refuse what cannot
//! fit, not to predict a peak exactly: Hy-MT2 7B estimates at 6.3 GiB and
//! measured 5.6 GiB for the whole pipeline on an 8 GiB card.

use anyhow::{Context as _, Result, bail};
use koharu_llm::{CatalogModel, catalog_models, weights_bytes};
use koharu_runtime::Device;

/// One gibibyte.
const GIB: u64 = 1024 * 1024 * 1024;

/// Context and compute buffers around the weights.
const CONTEXT_OVERHEAD: u64 = GIB;
/// Detection, OCR, and inpainting, which load around the translator: 0.9 GiB
/// on the reference machine, the same for both translators measured there.
const PIPELINE_STAGES: u64 = (0.9 * GIB as f64) as u64;
/// The share of a card's memory a chapter may fill; see the module comment.
const BUDGET_MARGIN: f64 = 0.8;

/// The translation models `auto` may pick, best first. The specialized
/// translators come first, larger before smaller; a 2B is a last resort for a
/// small card rather than a preference. Every entry is trained only to
/// translate, which is what keeps a chapter's pages short calls instead of a
/// general model's reasoning.
const PREFERENCE: &[&str] = &[
    "index-translate-35b-a3b-preview",
    "hy-mt3-30b-a3b",
    "index-translate-9b",
    "hy-mt2-7b",
    "hy-mt3-7b",
    "hy-mt3-1.8b",
    "index-translate-2b",
    "hy-mt2-1.8b",
];

/// The card `auto` fits its choice to, and what it has.
#[derive(Clone, Debug)]
pub struct Machine {
    pub device: Device,
    /// The card's physical memory, in bytes.
    pub total: u64,
    /// What the driver reports free now, in bytes.
    pub free: u64,
}

impl Machine {
    /// The device the runtime starts models on, with its memory. Fails when the
    /// machine has no GPU KoharuBatch can use, which local models need.
    pub async fn probe() -> Result<Self> {
        let device = koharu_runtime::device()
            .await
            .context("local translation needs a GPU, and KoharuBatch found none to start on")?;
        let memory = device.memory();
        Ok(Self {
            device: device.clone(),
            total: memory.total,
            free: memory.free,
        })
    }

    /// The memory a chapter may fill, in bytes.
    #[must_use]
    pub fn budget(&self) -> u64 {
        (self.total as f64 * BUDGET_MARGIN) as u64
    }
}

/// What one model at one quantization takes, in bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Estimate {
    /// The weights alone.
    pub weights: u64,
    /// Weights, context, and the image models together.
    pub total: u64,
    /// Whether the weights were read off the store rather than estimated.
    pub downloaded: bool,
}

impl Estimate {
    /// The footprint as the terminal shows it, such as `6.3 GiB`.
    #[must_use]
    pub fn display(&self) -> String {
        gigabytes(self.total)
    }
}

/// A model `auto` may pick, with what it takes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {
    pub model: CatalogModel,
    pub estimate: Estimate,
}

/// What `auto` picked, and why.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Choice {
    /// A `koharu/model:QUANTIZATION` reference, as the translator takes one.
    pub reference: String,
    pub estimate: Estimate,
    /// The budget the choice had to fit.
    pub budget: u64,
    /// The best model the budget refused, when it refused one.
    pub refused: Option<(String, Estimate)>,
}

/// The models that translate into `target`, best first, with their estimates.
/// A model whose peak cannot be estimated, because its id names no parameter
/// count and its weights were never downloaded, is left out rather than
/// guessed at.
#[must_use]
pub fn candidates(target: &str) -> Vec<Candidate> {
    PREFERENCE
        .iter()
        .filter_map(|id| catalog_models().find(|model| model.id == *id))
        .filter(|model| model.translation && supports(model.languages, target))
        .filter_map(|model| {
            Some(Candidate {
                estimate: estimate(&model)?,
                model,
            })
        })
        .collect()
}

/// Whether `languages` lists `target`: the same tag, its language, or a tag
/// `target` extends, so `fr` covers `fr-FR` and `zh-Hans` covers `zh-Hans-CN`.
#[must_use]
pub fn supports(languages: Option<&[&str]>, target: &str) -> bool {
    let Some(languages) = languages else {
        return true;
    };
    let target = target.to_ascii_lowercase();
    let language = target.split(['-', '_']).next().unwrap_or(&target);
    languages.iter().any(|tag| {
        let tag = tag.to_ascii_lowercase();
        target == tag || language == tag || target.starts_with(&format!("{tag}-"))
    })
}

/// The first candidate the budget holds, which is the best that fits.
#[must_use]
pub fn fit(candidates: &[Candidate], budget: u64) -> Option<&Candidate> {
    candidates
        .iter()
        .find(|candidate| candidate.estimate.total <= budget)
}

/// The model `auto` picks for `target` under `budget`, or why it picks none.
pub fn choose(target: &str, budget: u64) -> Result<Choice> {
    let candidates = candidates(target);
    // The candidate just above the one picked is the best the budget refused,
    // which is what explains the pick; the largest ones are far out of reach.
    let mut refused = None;
    let mut picked = None;
    for candidate in &candidates {
        if candidate.estimate.total <= budget {
            picked = Some(candidate);
            break;
        }
        refused = Some((reference(&candidate.model), candidate.estimate));
    }
    let Some(candidate) = picked else {
        if candidates.is_empty() {
            bail!("no translation model in the catalog translates into {target}");
        }
        let smallest = candidates.last().expect("a non-empty list");
        bail!(
            "no translation model fits the {} budget: the smallest, {}, is estimated at {} (its weights alone at {}); raise --vram-budget or name a smaller --translator",
            gigabytes(budget),
            smallest.model.name,
            smallest.estimate.display(),
            gigabytes(smallest.estimate.weights),
        );
    };
    Ok(Choice {
        reference: reference(&candidate.model),
        estimate: candidate.estimate,
        budget,
        refused,
    })
}

/// The `vendor/model:QUANTIZATION` reference a model's default quantization is
/// named by.
#[must_use]
pub fn reference(model: &CatalogModel) -> String {
    format!("koharu/{}:{}", model.id, model.quantization)
}

/// The same reference, for the translator named on the command line.
#[must_use]
pub fn of_reference(reference: &str) -> Option<(CatalogModel, Estimate)> {
    let (vendor, rest) = reference.split_once('/')?;
    if vendor != koharu_llm::KOHARU {
        return None;
    }
    let (id, quantization) = match rest.split_once(':') {
        Some((id, quantization)) => (id, quantization),
        None => (rest, ""),
    };
    let model = catalog_models().find(|model| model.id == id)?;
    let quantization = match quantization.is_empty() {
        true => model.quantization,
        false => quantization,
    };
    let estimate = estimate_at(&model, quantization)?;
    Some((model, estimate))
}

/// What `model`'s default quantization takes.
#[must_use]
pub fn estimate(model: &CatalogModel) -> Option<Estimate> {
    estimate_at(model, model.quantization)
}

/// What `model` at `quantization` takes: the store's own size once it holds
/// the weights, and elsewhere the parameter count times the quantization's
/// bytes per parameter.
#[must_use]
pub fn estimate_at(model: &CatalogModel, quantization: &str) -> Option<Estimate> {
    let downloaded = weights_bytes(model.id, quantization);
    let weights = match downloaded {
        Some(bytes) => bytes,
        None => {
            (parameters(model.id)? * 1_000_000_000.0 * bytes_per_parameter(quantization)) as u64
        }
    };
    Some(Estimate {
        weights,
        total: weights + CONTEXT_OVERHEAD + PIPELINE_STAGES,
        downloaded: downloaded.is_some(),
    })
}

/// Writes the models that translate into the target, what each takes, and what
/// `auto` would pick on this machine.
pub async fn report(target: &str, budget: Option<u64>) -> Result<()> {
    let machine = Machine::probe().await?;
    let budget = budget.unwrap_or_else(|| machine.budget());
    println!("machine {}", machine.device.description);
    println!(
        "memory  {} total, {} free",
        gigabytes(machine.total),
        gigabytes(machine.free)
    );
    println!(
        "budget  {} ({:.0}% of the card)",
        gigabytes(budget),
        BUDGET_MARGIN * 100.0
    );
    println!();
    println!(
        "{:<44} {:<12} {:>10}  fits",
        "model", "quantization", "estimate"
    );
    let candidates = candidates(target);
    for candidate in &candidates {
        println!(
            "{:<44} {:<12} {:>10}  {}",
            reference(&candidate.model),
            candidate.model.quantization,
            candidate.estimate.display(),
            if candidate.estimate.total <= budget {
                "yes"
            } else {
                "no"
            }
        );
    }
    match fit(&candidates, budget) {
        Some(candidate) => println!("\nauto {}", reference(&candidate.model)),
        None => println!("\nauto picks nothing: no model fits the budget"),
    }
    Ok(())
}

/// Approximate GGUF bytes per parameter for each quantization family.
fn bytes_per_parameter(quantization: &str) -> f64 {
    let id = quantization.to_ascii_uppercase();
    if id.starts_with("BF16") || id.starts_with("F16") {
        2.0
    } else if id.starts_with("Q8") {
        0.95
    } else if id.starts_with("Q6") {
        0.75
    } else if id.starts_with("Q5") {
        0.68
    } else if id.starts_with("Q4") || id.starts_with("IQ4") {
        0.57
    } else if id.starts_with("Q3") || id.starts_with("IQ3") {
        0.42
    } else {
        0.32
    }
}

/// The largest `…b` parameter marker of a model id: `gemma4-e2b-it` → 2,
/// `qwen3.5-2b` → 2, `gemma4-26b-a4b-it` → 26.
fn parameters(id: &str) -> Option<f64> {
    id.split(['-', '_', '/'])
        .filter_map(|segment| {
            let marker: String = segment
                .chars()
                .skip_while(|character| !character.is_ascii_digit() && *character != '.')
                .collect();
            let digits = marker.strip_suffix(['b', 'B'])?;
            digits.parse::<f64>().ok()
        })
        .fold(None, |largest: Option<f64>, value| {
            Some(largest.map_or(value, |largest| largest.max(value)))
        })
}

/// `bytes` as a terminal shows a model's footprint, such as `6.3 GiB`.
#[must_use]
pub fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / GIB as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parameter_count_comes_from_the_largest_marker() {
        assert_eq!(parameters("hy-mt2-7b"), Some(7.0));
        assert_eq!(parameters("gemma4-26b-a4b-it"), Some(26.0));
        assert_eq!(parameters("qwen3.5-0.8b"), Some(0.8));
        assert_eq!(parameters("index-translate-9b"), Some(9.0));
        assert_eq!(parameters("manga-ocr"), None);
    }

    #[test]
    fn a_language_tag_covers_its_regions_and_scripts() {
        let languages = Some(&["fr", "zh-Hans"][..]);
        assert!(supports(languages, "fr-FR"));
        assert!(supports(languages, "fr"));
        assert!(supports(languages, "zh-Hans-CN"));
        assert!(!supports(languages, "de-DE"));
        assert!(supports(None, "de-DE"));
    }

    #[test]
    fn the_best_model_that_fits_is_the_one_picked() {
        let candidates = candidates("fr-FR");
        assert!(!candidates.is_empty());

        let eight = (8.0 * GIB as f64 * BUDGET_MARGIN) as u64;
        let picked = fit(&candidates, eight).expect("an 8 GiB card holds one");
        assert_eq!(picked.model.id, "hy-mt2-7b");

        let generous = fit(&candidates, 64 * GIB).expect("a large card holds one");
        assert_eq!(generous.model.id, "index-translate-35b-a3b-preview");

        let choice = choose("fr-FR", eight).expect("an 8 GiB card picks one");
        assert_eq!(choice.reference, "koharu/hy-mt2-7b:Q4_K_M");
        assert_eq!(
            choice.refused.expect("the 9B was refused").0,
            "koharu/index-translate-9b:Q4_K_M"
        );
        let generous = choose("fr-FR", 64 * GIB).expect("a large card picks one");
        assert!(generous.refused.is_none());

        assert!(fit(&candidates, GIB / 2).is_none());
    }

    #[test]
    fn a_language_hy_mt2_lacks_still_has_a_translator() {
        let candidates = candidates("hu-HU");
        assert!(!candidates.is_empty());
        assert!(
            candidates
                .iter()
                .all(|candidate| candidate.model.languages.is_none())
        );
    }

    #[test]
    fn a_budget_no_model_fits_says_what_the_smallest_takes() {
        let error = choose("fr-FR", GIB / 2).expect_err("half a GiB holds nothing");
        assert!(error.to_string().contains("Hy-MT2 1.8B"), "{error}");
    }
}
