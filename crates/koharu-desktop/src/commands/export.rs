//! Export: every page as PNG or PSD files in a folder, or as a CBZ of PNGs.

use std::{
    io::{Cursor, Write as _},
    path::Path,
    sync::Arc,
};

use anyhow::Context as _;
use fs_err::File;
use image::ImageFormat;
use koharu_psd::Labels;
use koharu_renderer::Raster;
use koharu_scene::PageId;
use rayon::prelude::*;
use serde::Deserialize;
use specta::Type;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::Result;
use crate::app::App;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Png,
    Psd,
    Cbz,
}

/// Picks where the open project's pages go, and writes them there. `labels`
/// names a PSD's layers the scene names nothing, in the interface's language.
#[tauri::command]
#[specta::specta]
pub async fn export(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    format: ExportFormat,
    labels: Labels,
) -> Result<()> {
    let name = app
        .project
        .lock()
        .as_ref()
        .map(|project| project.name.clone())
        .context("no project is open")?;
    let dialog = rfd::AsyncFileDialog::new().set_parent(&window);
    let destination = match format {
        ExportFormat::Png | ExportFormat::Psd => dialog.pick_folder().await,
        ExportFormat::Cbz => {
            // Both cases on Linux, as import's Pages filter.
            let pattern = match cfg!(target_os = "linux") {
                true => "[cC][bB][zZ]",
                false => "cbz",
            };
            dialog
                .set_file_name(format!("{name}.cbz"))
                .add_filter("CBZ", &[pattern])
                .save_file()
                .await
        }
    };
    let Some(destination) = destination.map(|picked| picked.path().to_owned()) else {
        return Ok(());
    };
    // What's being typed is exported too.
    app.screen.finish_typing(Arc::clone(&app)).await;
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || write(&app, format, &labels, &destination)).await??)
}

fn write(
    app: &App,
    format: ExportFormat,
    labels: &Labels,
    destination: &Path,
) -> anyhow::Result<()> {
    let session = app.session()?;
    let pages: Vec<PageId> = session
        .lock()
        .project()
        .pages()
        .map(|page| page.id)
        .collect();
    let digits = pages.len().to_string().len().max(3);
    let renderer = app.renderer.passing();
    if let ExportFormat::Psd = format {
        for (index, &page) in pages.iter().enumerate() {
            let number = format!("{:0digits$}", index + 1);
            let psd = koharu_psd::export(&session.lock(), &renderer, page, labels)?;
            fs_err::write(destination.join(format!("{number}.psd")), psd)?;
        }
        return Ok(());
    }
    let mut archive = match format {
        ExportFormat::Cbz => Some(::zip::ZipWriter::new(File::create(destination)?)),
        ExportFormat::Png | ExportFormat::Psd => None,
    };
    // Drawing takes the session, so pages are drawn in order, a batch at a
    // time, and each batch is encoded across rayon, as PDF import renders its
    // pages.
    let width = rayon::current_num_threads();
    for (batch, pages) in pages.chunks(width).enumerate() {
        let drawn = pages
            .iter()
            .map(|&page| {
                renderer
                    .render(&session.lock(), page)
                    .and_then(|frame| frame.rasterize())
            })
            .collect::<Vec<_>>();
        let encoded = drawn
            .into_par_iter()
            .map(|raster| png(&raster?))
            .collect::<Vec<_>>();
        for (offset, bytes) in encoded.into_iter().enumerate() {
            let number = format!("{:0digits$}", batch * width + offset + 1);
            match &mut archive {
                Some(archive) => {
                    // Already-compressed PNGs gain nothing from deflate.
                    let options = ::zip::write::SimpleFileOptions::default()
                        .compression_method(::zip::CompressionMethod::Stored);
                    archive.start_file(format!("{number}.png"), options)?;
                    archive.write_all(&bytes?)?;
                }
                None => {
                    fs_err::write(destination.join(format!("{number}.png")), bytes?)?;
                }
            }
        }
    }
    if let Some(archive) = archive {
        archive.finish()?;
    }
    Ok(())
}

fn png(raster: &Raster) -> anyhow::Result<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    raster.image.write_to(&mut png, ImageFormat::Png)?;
    Ok(png.into_inner())
}
