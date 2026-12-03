//! Pages from files: images, ZIP, CBZ, RAR, and CBR archives of them, and PDFs
//! rendered with hayro, in name order; and from the clipboard's image. Each
//! becomes a file of the project and a page made from it, except that a long
//! strip, a webtoon's episode in one image, is cut into pages at its gutters.

use std::{
    cell::RefCell,
    io::{self, Read as _, Write},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{Arc, LazyLock},
};

use anyhow::{Context as _, bail};
use fs_err::File;
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use hayro::{
    PixmapSettings, RenderCache, RenderSettings,
    hayro_interpret::InterpreterSettings,
    hayro_syntax::Pdf,
    render,
    vello_cpu::{Pixels, color::palette::css::WHITE, peniko::ImageAlphaType},
};
use image::{ExtendedColorType, ImageEncoder as _, ImageFormat, codecs::png::PngEncoder};
use koharu_scene::{Edit, Hash, Op, PageId};
use rars::ArchiveReader;
use rayon::prelude::*;
use serde::Deserialize;
use specta::Type;
use tauri::{State, Window};
use tauri_runtime_cef::CefRuntime;

use super::Result;
use crate::{app::App, strip};

#[derive(Clone, Debug, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum ImportSource {
    Files,
    /// Every page file directly in a folder.
    Folder,
    /// Files and folders dropped on the window.
    Paths(Vec<PathBuf>),
    /// The clipboard's image; nothing when it holds none.
    Clipboard,
}

/// The page files the file dialog offers.
const EXTENSIONS: [&str; 9] = [
    "png", "jpg", "jpeg", "webp", "zip", "cbz", "rar", "cbr", "pdf",
];

/// PDF points to pixels at 300 DPI, which keeps fine lettering and line art.
/// An A4 page is about 33 MiB of RGBA at this scale; each thread renders one
/// page at a time, so its buffer goes before the thread's next.
const PDF_SCALE: f32 = 300.0 / 72.0;

/// The files an OS leaves in a folder it archives, which aren't pages:
/// macOS's resource forks and Finder settings, and Windows's thumbnail cache
/// and folder settings.
static METADATA: LazyLock<GlobSet> = LazyLock::new(|| {
    let mut set = GlobSetBuilder::new();
    for pattern in [
        "**/__MACOSX/**",
        "**/._*",
        "**/.DS_Store",
        "**/Thumbs.db",
        "**/desktop.ini",
    ] {
        set.add(
            GlobBuilder::new(pattern)
                .case_insensitive(true)
                .literal_separator(true)
                .build()
                .expect("the patterns are globs"),
        );
    }
    set.build().expect("the patterns are globs")
});

/// Whether a file or an archive member's name is an image a page can be.
fn raster(name: &Path) -> bool {
    matches!(
        ImageFormat::from_path(name),
        Ok(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
    )
}

/// Reads a page file's pages: their images, encoded, in order.
type Reader = fn(&Path) -> anyhow::Result<Vec<Vec<u8>>>;

/// An archive's images by member name.
type Members = Vec<(String, Vec<u8>)>;

/// How a page file's pages are read, or `None` when it holds none.
fn reader(path: &Path) -> Option<Reader> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "zip" | "cbz" => Some(extract_zip),
        "rar" | "cbr" => Some(extract_rar),
        "pdf" => Some(render_pdf),
        _ if raster(path) => Some(|path| Ok(vec![fs_err::read(path)?])),
        _ => None,
    }
}

/// A file itself, or the page files directly in a folder.
fn page_files(path: PathBuf) -> io::Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path]);
    }
    Ok(fs_err::read_dir(path)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.is_file() && reader(path).is_some())
        .collect())
}

/// The page files `paths` name, each folder's direct pages included, sorted by
/// the whole path so two folders' pages don't interleave.
fn ordered_page_files(paths: Vec<PathBuf>) -> io::Result<Vec<PathBuf>> {
    let mut files = paths
        .into_iter()
        .map(page_files)
        .collect::<io::Result<Vec<_>>>()?
        .concat();
    alphanumeric_sort::sort_path_slice(&mut files);
    Ok(files)
}

/// The pages `paths` holds, an archive's or a PDF's own pages included, read
/// side by side.
fn read_pages(paths: &[PathBuf]) -> anyhow::Result<Vec<Vec<u8>>> {
    Ok(paths
        .par_iter()
        .map(|path| {
            let read = reader(path).with_context(|| {
                format!("{} isn't an image, an archive, or a PDF", path.display())
            })?;
            let mut pages = Vec::new();
            for image in read(path)? {
                pages.extend(strip::pages(image)?);
            }
            Ok(pages)
        })
        .collect::<anyhow::Result<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect())
}

/// Adds a page of each image after the project's last, as one undo step, and
/// gives back the first; nothing when there are none.
fn add(app: &App, pages: Vec<Vec<u8>>) -> anyhow::Result<Option<PageId>> {
    if pages.is_empty() {
        return Ok(None);
    }
    let session = app.session()?;
    let start = session.lock().project().pages().count();
    let mut ops = Vec::with_capacity(pages.len() * 2);
    for (index, bytes) in pages.into_iter().enumerate() {
        let background = Some(Hash::of(&bytes));
        ops.push(Op::AddFile { bytes });
        ops.push(Op::AddPage {
            id: None,
            index: start + index,
            size: None,
            background,
        });
    }
    app.edit(Edit {
        label: "import".to_owned(),
        ops,
    })?;
    let project = session.lock().project();
    Ok(project.pages().nth(start).map(|page| page.id))
}

/// Adds pages after the project's last: from picked or dropped files and
/// folders, in name order, numbers by value, and an archive's or a PDF's own
/// pages in theirs; or from the clipboard's image. Gives back the first page
/// added, if any.
#[tauri::command]
#[specta::specta]
pub async fn import(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
    source: ImportSource,
) -> Result<Option<PageId>> {
    let dialog = rfd::AsyncFileDialog::new().set_parent(&window);
    let picked: Vec<PathBuf> = match source {
        ImportSource::Files => match dialog.add_filter("Pages", &EXTENSIONS).pick_files().await {
            Some(files) => files.iter().map(|file| file.path().to_owned()).collect(),
            None => return Ok(None),
        },
        ImportSource::Folder => match dialog.pick_folder().await {
            Some(folder) => vec![folder.path().to_owned()],
            None => return Ok(None),
        },
        ImportSource::Paths(paths) => paths,
        ImportSource::Clipboard => {
            let app = Arc::clone(&app);
            return Ok(tokio::task::spawn_blocking(move || add(&app, pasted()?)).await??);
        }
    };
    let app = Arc::clone(&app);
    Ok(tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
        let paths = ordered_page_files(picked)?;
        let pages = read_pages(&paths)?;
        add(&app, pages)
    })
    .await??)
}

/// A folder of pages as a project of its own: named after the folder, created,
/// then filled with the folder's pages. A dismissed dialog creates nothing.
#[tauri::command]
#[specta::specta]
pub(crate) async fn open_folder(
    app: State<'_, Arc<App>>,
    window: Window<CefRuntime>,
) -> Result<Option<String>> {
    let dialog = rfd::AsyncFileDialog::new().set_parent(&window);
    let Some(folder) = dialog.pick_folder().await else {
        return Ok(None);
    };
    let folder = folder.path().to_owned();
    let app = Arc::clone(&app);
    Ok(Some(
        tokio::task::spawn_blocking(move || -> anyhow::Result<String> {
            let name = app.library.folder_name(&folder);
            let session = app.library.create(&name)?;
            app.open(name.clone(), session)?;
            let paths = ordered_page_files(vec![folder.clone()])?;
            if paths.is_empty() {
                app.library.delete(&name)?;
                bail!("{} holds no pages", folder.display());
            }
            let pages = read_pages(&paths)?;
            let _ = add(&app, pages)?;
            Ok(name)
        })
        .await??,
    ))
}

/// The pages the clipboard's image makes, as PNG; none when it holds no image.
fn pasted() -> anyhow::Result<Vec<Vec<u8>>> {
    let image = match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.get_image()) {
        Ok(image) => image,
        Err(arboard::Error::ContentNotAvailable) => return Ok(Vec::new()),
        Err(error) => return Err(error).context("failed to read the clipboard"),
    };
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(
            &image.bytes,
            u32::try_from(image.width)?,
            u32::try_from(image.height)?,
            ExtendedColorType::Rgba8,
        )
        .context("failed to encode the clipboard's image")?;
    strip::pages(png)
}

/// An archive's images in name order, numbers by value.
fn in_name_order(path: &Path, mut images: Members) -> anyhow::Result<Vec<Vec<u8>>> {
    if images.is_empty() {
        bail!("{} holds no images", path.display());
    }
    alphanumeric_sort::sort_slice_by_str_key(&mut images, |(name, _)| name);
    Ok(images.into_iter().map(|(_, bytes)| bytes).collect())
}

/// A ZIP or CBZ archive's images.
fn extract_zip(path: &Path) -> anyhow::Result<Vec<Vec<u8>>> {
    let mut archive = zip::ZipArchive::new(File::open(path)?)
        .with_context(|| format!("failed to read the archive {}", path.display()))?;
    let mut images = Vec::new();
    for index in 0..archive.len() {
        let mut member = archive
            .by_index(index)
            .with_context(|| format!("failed to read member {index} of {}", path.display()))?;
        if member.is_dir() {
            continue;
        }
        let name = member
            .name()
            .with_context(|| format!("failed to read member {index}'s name in {}", path.display()))?
            .into_owned();
        if !raster(Path::new(&name)) || METADATA.is_match(&name) {
            continue;
        }
        let mut bytes = Vec::new();
        member
            .read_to_end(&mut bytes)
            .with_context(|| format!("failed to read {name:?} in {}", path.display()))?;
        images.push((name, bytes));
    }
    in_name_order(path, images)
}

/// Writes into the RAR member opened last, which is the one being extracted:
/// `extract_to` writes each member whole before it opens the next.
struct LastMember(Rc<RefCell<Members>>);

impl Write for LastMember {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0
            .borrow_mut()
            .last_mut()
            .expect("a member is opened before it's written")
            .1
            .extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A RAR or CBR archive's images.
fn extract_rar(path: &Path) -> anyhow::Result<Vec<Vec<u8>>> {
    let archive = ArchiveReader::read_path(path)
        .with_context(|| format!("failed to open the archive {}", path.display()))?;
    let images = Rc::new(RefCell::new(Vec::new()));
    archive
        .extract_to(None, |entry| {
            let name = entry.name_lossy();
            let member = Path::new(&name);
            if entry.is_directory || !raster(member) || METADATA.is_match(member) {
                return Ok(Box::new(io::sink()));
            }
            images.borrow_mut().push((name, Vec::new()));
            Ok(Box::new(LastMember(Rc::clone(&images))))
        })
        .with_context(|| format!("failed to extract {}", path.display()))?;
    in_name_order(path, images.take())
}

/// A PDF's pages, each rendered with hayro, in parallel. hayro's cache isn't
/// thread-safe, so each thread keeps its own.
fn render_pdf(path: &Path) -> anyhow::Result<Vec<Vec<u8>>> {
    let pdf = Pdf::new(fs_err::read(path)?)
        .map_err(|error| anyhow::anyhow!("failed to parse {}: {error:?}", path.display()))?;
    let pages = pdf.pages();
    if pages.is_empty() {
        bail!("{} has no pages", path.display());
    }
    let pixmap = PixmapSettings {
        x_scale: PDF_SCALE,
        y_scale: PDF_SCALE,
        bg_color: WHITE,
    };
    pages
        .par_iter()
        .enumerate()
        .map_init(RenderCache::new, |cache, (index, page)| {
            let rendered = render(
                page,
                cache,
                &InterpreterSettings::default(),
                &RenderSettings::default(),
                &pixmap,
            );
            let (width, height) = (rendered.width().into(), rendered.height().into());
            let (pixels, color) = match rendered.try_take_rgb8(ImageAlphaType::Alpha) {
                Pixels::Rgb8(pixels) => (pixels, ExtendedColorType::Rgb8),
                Pixels::Rgba8(pixels) => (pixels, ExtendedColorType::Rgba8),
            };
            let mut png = Vec::new();
            PngEncoder::new(&mut png)
                .write_image(&pixels, width, height, color)
                .with_context(|| {
                    format!("failed to encode page {} of {}", index + 1, path.display())
                })?;
            Ok(png)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn two_folders_pages_do_not_interleave() {
        let root = std::env::temp_dir().join(format!("koharu-import-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let first = root.join("first");
        let second = root.join("second");
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();
        for name in ["page10.png", "page2.png"] {
            fs::write(first.join(name), b"png").unwrap();
        }
        fs::write(second.join("page1.png"), b"png").unwrap();

        let files = ordered_page_files(vec![second.clone(), first.clone()]).unwrap();
        let names: Vec<_> = files
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["page2.png", "page10.png", "page1.png"]);
        assert_eq!(files[0].parent(), Some(first.as_path()));
        assert_eq!(files[2].parent(), Some(second.as_path()));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn import_source_wire_shape() {
        let paths: ImportSource = serde_json::from_str(r#"{"paths":["a.png","b.png"]}"#).unwrap();
        match paths {
            ImportSource::Paths(paths) => {
                assert_eq!(paths, vec![PathBuf::from("a.png"), PathBuf::from("b.png")]);
            }
            other => panic!("expected paths, got {other:?}"),
        }

        let clipboard: ImportSource = serde_json::from_str(r#""clipboard""#).unwrap();
        assert!(matches!(clipboard, ImportSource::Clipboard));
    }
}
