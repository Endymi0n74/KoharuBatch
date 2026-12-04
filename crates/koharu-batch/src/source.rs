//! The chapter's pages, in reading order: a folder of images, a `.cbz` or
//! `.zip` of them, or one image.

use std::{
    io::Read as _,
    path::{Path, PathBuf},
};

use alphanumeric_sort::compare_path;
use anyhow::{Context as _, Result, ensure};
use koharu_image::to_srgb;

/// What a page image ends with.
const EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// One page: its path below the input folder, which the export mirrors, the
/// file it was read from when it was one, and its bytes.
pub struct Page {
    pub relative: PathBuf,
    /// `None` for a page inside an archive.
    pub path: Option<PathBuf>,
    pub bytes: Vec<u8>,
}

/// Every page `input` holds, in reading order.
pub fn pages(input: &Path) -> Result<Vec<Page>> {
    ensure!(input.exists(), "{} does not exist", input.display());
    let pages = if input.is_dir() {
        folder(input)?
    } else if matches!(extension(input).as_str(), "cbz" | "zip") {
        archive(input)?
    } else {
        vec![Page {
            relative: PathBuf::from(name_of(input)),
            path: Some(input.to_owned()),
            bytes: to_srgb(fs_err::read(input)?)?,
        }]
    };
    ensure!(!pages.is_empty(), "{} holds no page image", input.display());
    Ok(pages)
}

/// The page images `folder` holds, at every depth, in reading order.
fn folder(folder: &Path) -> Result<Vec<Page>> {
    let mut files = Vec::new();
    collect(folder, folder, &mut files)?;
    files.sort_by(|(left, _), (right, _)| compare_path(left, right));
    files
        .into_iter()
        .map(|(relative, path)| {
            Ok(Page {
                relative,
                bytes: to_srgb(fs_err::read(&path)?)?,
                path: Some(path),
            })
        })
        .collect()
}

/// Adds the page images below `directory` to `files`, as their path relative
/// to `root`, so the export keeps a chapter's folders.
fn collect(root: &Path, directory: &Path, files: &mut Vec<(PathBuf, PathBuf)>) -> Result<()> {
    for entry in fs_err::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(root, &path, files)?;
        } else if EXTENSIONS.contains(&extension(&path).as_str()) {
            files.push((path.strip_prefix(root).unwrap_or(&path).to_owned(), path));
        }
    }
    Ok(())
}

/// The page images a `.cbz` holds, in reading order, flattened to their file
/// names.
fn archive(input: &Path) -> Result<Vec<Page>> {
    let file = fs_err::File::open(input)?;
    let mut archive = zip::ZipArchive::new(file)
        .with_context(|| format!("{} isn't a readable archive", input.display()))?;
    let mut entries = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name()?.to_string();
        let path = Path::new(&name);
        if !EXTENSIONS.contains(&extension(path).as_str()) {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        entries.push((name, bytes));
    }
    entries.sort_by(|(left, _), (right, _)| compare_path(Path::new(left), Path::new(right)));
    Ok(entries
        .into_iter()
        .map(|(name, bytes)| {
            Ok(Page {
                relative: PathBuf::from(name_of(Path::new(&name))),
                path: None,
                bytes: to_srgb(bytes)?,
            })
        })
        .collect::<Result<Vec<_>>>()?)
}

/// The file name `path` ends with, or the whole path when it names none.
fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into(),
    )
}

fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png() -> Vec<u8> {
        let mut bytes = Vec::new();
        image::DynamicImage::new_rgb8(1, 1)
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .expect("a PNG");
        bytes
    }

    #[test]
    fn a_folder_is_read_in_name_order() {
        let directory = tempfile::tempdir().expect("a folder");
        let png = png();
        for name in ["10.png", "2.png"] {
            fs_err::write(directory.path().join(name), &png).expect("a page");
        }
        fs_err::write(directory.path().join("notes.txt"), b"notes").expect("a note");

        let pages = pages(directory.path()).expect("the pages");

        let names: Vec<&str> = pages
            .iter()
            .map(|page| page.relative.to_str().expect("a name"))
            .collect();
        assert_eq!(names, ["2.png", "10.png"]);
        assert!(pages[0].path.is_some());
    }

    #[test]
    fn a_folder_tree_is_read_below_its_folders() {
        let directory = tempfile::tempdir().expect("a folder");
        let png = png();
        for name in ["cover.png", "ch1/001.png", "ch2/001.png"] {
            let path = directory.path().join(name);
            fs_err::create_dir_all(path.parent().expect("a folder")).expect("the folder");
            fs_err::write(path, &png).expect("a page");
        }

        let pages = pages(directory.path()).expect("the pages");

        let names: Vec<&Path> = pages.iter().map(|page| page.relative.as_path()).collect();
        assert_eq!(
            names,
            [
                Path::new("ch1").join("001.png").as_path(),
                Path::new("ch2").join("001.png").as_path(),
                Path::new("cover.png"),
            ]
        );
    }

    #[test]
    fn an_empty_folder_fails() {
        let directory = tempfile::tempdir().expect("a folder");
        assert!(pages(directory.path()).is_err());
    }
}
