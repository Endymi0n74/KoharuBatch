//! FLUX.3 Image Klein generation, which edits when it's given references,
//! following Black Forest Labs' reference implementation:
//! https://github.com/black-forest-labs/flux-3-image-klein/blob/62e90b9278b73ecc52927770c6965dc6b1966498/src/flux3/generate.py
//! https://github.com/black-forest-labs/flux-3-image-klein/blob/62e90b9278b73ecc52927770c6965dc6b1966498/src/flux3/pipeline.py

mod model;
mod processor;

use anyhow::{Context, Result, ensure};
use image::{DynamicImage, RgbImage, imageops};
use koharu_diffusion::{Canceller, ImageParams, SampleMethod, StatusError};
use koharu_runtime::Repository;

use self::model::{Model, ModelPaths};

pub(crate) const TRANSFORMER: Repository = Repository::model(
    "unsloth/flux-3-image-klein-GGUF",
    "12ef13ce920d53f45fe805093910c899668b9e76",
);
/// FLUX.3 encodes and decodes with the FLUX.2 autoencoder.
pub(crate) const DECODER: Repository = Repository::model(
    "black-forest-labs/FLUX.2-small-decoder",
    "a3efc24f613ef42d9428af62fdbd6f5fd8856c4a",
);
pub(crate) const TEXT_ENCODER: Repository = Repository::model(
    "Qwen/Qwen3-VL-4B-Instruct-GGUF",
    "1cd86afb9a95c410a6038ab3b40d8b578c892266",
);

/// The flow map's time shift, `alpha` in the reference's `Pipeline.generate`.
/// sd.cpp's default for this model, 6.93, is the reference's at release
/// (45e57c9fb06f9751cdced29a65c5d2171003be05); it has been 16 since 62e90b9.
const FLOW_SHIFT: f32 = 16.0;
/// `MAX_REFERENCES` upstream.
const MAX_REFERENCES: usize = 10;

/// Adds what to free when stable-diffusion.cpp reports too little GPU memory;
/// any other failure is returned unchanged. The pinned release reports both
/// loading and drawing a capacity failure with `OUT_OF_MEMORY`.
fn memory_advice(error: anyhow::Error) -> anyhow::Error {
    let short = error.chain().any(|cause| {
        matches!(
            cause.downcast_ref::<StatusError>(),
            Some(StatusError::OutOfMemory(_))
        )
    });
    if !short {
        return error;
    }
    error.context(
        "Not enough GPU memory. Close GPU-heavy apps (a hardware-accelerated browser, a game, another diffusion job), unload models, or use LaMa.",
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateOptions {
    /// The output's size, or the reference's, or 1024.
    pub height: Option<u32>,
    pub width: Option<u32>,
    pub num_inference_steps: i32,
    /// sd.cpp's seed; -1 picks one at random.
    pub seed: i64,
    pub num_images_per_prompt: i32,
}

impl Default for GenerateOptions {
    fn default() -> Self {
        Self {
            height: None,
            width: None,
            // The distilled checkpoint's steps, `MODELS["distilled"]` upstream.
            num_inference_steps: 16,
            seed: -1,
            num_images_per_prompt: 1,
        }
    }
}

#[derive(Debug)]
pub struct Flux3Klein {
    model: Model,
}

impl Flux3Klein {
    /// What stops a generation under way, from another thread.
    pub fn canceller(&self) -> Canceller {
        self.model.canceller.clone()
    }

    /// Loads the model once for generation and editing, its weights
    /// placed by stable-diffusion.cpp's own fit to the device's free memory.
    pub async fn load(device: &crate::Device) -> Result<Self> {
        let paths = async {
            // The model card's recommended file.
            let [transformer] = TRANSFORMER
                .resolve(["flux-3-image-klein-UD-Q4_K_XL.gguf"])
                .await?;
            let [text_encoder] = TEXT_ENCODER
                .resolve(["Qwen3VL-4B-Instruct-Q4_K_M.gguf"])
                .await?;
            let [vae] = DECODER
                .resolve(["full_encoder_small_decoder.safetensors"])
                .await?;
            anyhow::Ok(ModelPaths {
                transformer,
                text_encoder,
                vae,
            })
        }
        .await
        .context("failed to resolve FLUX.3 Image Klein's files")?;
        let model = Model::new(device, &paths).map_err(memory_advice)?;
        Ok(Self { model })
    }

    /// Images of `prompt`, conditioned on `references`.
    pub fn generate(
        &self,
        references: &[DynamicImage],
        prompt: &str,
        options: &GenerateOptions,
    ) -> Result<Vec<RgbImage>> {
        ensure!(
            !prompt.contains('\0'),
            "prompt contains an interior NUL byte"
        );
        ensure!(
            options.num_inference_steps > 0,
            "num_inference_steps must be greater than zero"
        );
        ensure!(
            options.num_images_per_prompt > 0,
            "num_images_per_prompt must be greater than zero"
        );
        ensure!(
            references.len() <= MAX_REFERENCES,
            "FLUX.3 Image Klein takes at most {MAX_REFERENCES} reference images"
        );

        let (references, region) = processor::references(references)?;
        let height = options
            .height
            .or_else(|| references.first().map(RgbImage::height))
            .unwrap_or(1024);
        let width = options
            .width
            .or_else(|| references.first().map(RgbImage::width))
            .unwrap_or(1024);
        let height = (height / 16) * 16;
        let width = (width / 16) * 16;
        ensure!(width > 0 && height > 0);

        let images = self
            .model
            .forward(&ImageParams {
                prompt,
                width: Some(width),
                height: Some(height),
                references: &references,
                // sd.cpp 1175 sizes each reference to the output's area, at most
                // a megapixel; its former `ref_image_args` override is gone.
                cfg: Some(1.0),
                flow_shift: Some(FLOW_SHIFT),
                sample_method: Some(SampleMethod::Euler),
                steps: Some(u32::try_from(options.num_inference_steps)?),
                seed: Some(options.seed),
                count: Some(u32::try_from(options.num_images_per_prompt)?),
                ..ImageParams::default()
            })
            .map_err(memory_advice)?;
        // Upstream crops back only when the size is the padded reference's.
        Ok(match region {
            Some((left, top, right, bottom))
                if options.width.is_none() && options.height.is_none() =>
            {
                images
                    .iter()
                    .map(|image| {
                        imageops::crop_imm(image, left, top, right - left, bottom - top).to_image()
                    })
                    .collect()
            }
            _ => images,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use koharu_diffusion::{GenerateError, LoadError};

    const SHORTAGE: &str =
        "need 2405.19 MB device / 1381.19 MB budget, available 1003.07 MB device";

    fn load_shortage() -> anyhow::Error {
        anyhow::Error::from(LoadError::Status(StatusError::OutOfMemory(
            SHORTAGE.to_owned(),
        )))
        .context("failed to load FLUX.3 Image Klein components")
    }

    fn generation_shortage() -> anyhow::Error {
        anyhow::Error::from(GenerateError::Status(StatusError::OutOfMemory(
            SHORTAGE.to_owned(),
        )))
        .context("FLUX.3 Image Klein inference failed")
    }

    #[test]
    fn load_shortage_says_what_to_close_or_free() {
        let message = format!("{:#}", memory_advice(load_shortage()));
        assert!(message.contains("Not enough GPU memory"), "{message}");
        assert!(message.contains("Close GPU-heavy apps"), "{message}");
        assert!(message.contains("unload models"), "{message}");
        assert!(message.contains("use LaMa"), "{message}");
        assert!(message.contains("1003.07 MB"), "{message}");
    }

    #[test]
    fn generation_shortage_keeps_the_failure_and_reason() {
        let message = format!("{:#}", memory_advice(generation_shortage()));
        assert!(message.contains("Not enough GPU memory"), "{message}");
        assert!(
            message.contains("FLUX.3 Image Klein inference failed"),
            "{message}"
        );
        assert!(message.contains("1003.07 MB"), "{message}");
    }

    #[test]
    fn other_failures_are_unchanged() {
        let error = anyhow::anyhow!("failed to load FLUX.3 Image Klein components");
        assert_eq!(
            format!("{:#}", memory_advice(error)),
            "failed to load FLUX.3 Image Klein components"
        );
    }
}
