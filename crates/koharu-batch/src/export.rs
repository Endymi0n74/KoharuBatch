//! Where the rendered pages go: one PNG per page in the output folder, under
//! the source's own name and folder, and never over a source image. The output
//! folder may be the input folder; a page whose rendered name would replace its
//! own scan takes a `-translated` name instead.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use crate::source::Page;

/// Each page's file in the output folder.
pub struct Export {
    paths: Vec<PathBuf>,
}

impl Export {
    /// Names `pages` for `folder`, keeping each source's folder and stem:
    /// `ch1/001.jpg` becomes `ch1/001.png`, so a chapter's pages keep their
    /// order and their mapping, and two folders' `001.png` never meet. A name
    /// already taken by a source image, or by an earlier page of the chapter,
    /// takes a suffix rather than another page's file.
    #[must_use]
    pub fn new(folder: &Path, pages: &[Page]) -> Self {
        let sources: HashSet<String> = pages
            .iter()
            .filter_map(|page| page.path.as_deref())
            .map(key)
            .collect();
        let mut paths = Vec::with_capacity(pages.len());
        let mut used = HashSet::new();
        for (index, page) in pages.iter().enumerate() {
            let relative = rendered(&page.relative, index);
            let mut path = folder.join(&relative);
            if sources.contains(&key(&path)) {
                path = translated(&folder.join(&relative), None);
            }
            let mut count = 1;
            while used.contains(&key(&path)) || sources.contains(&key(&path)) {
                count += 1;
                path = translated(&folder.join(&relative), Some(count));
            }
            used.insert(key(&path));
            paths.push(path);
        }
        Self { paths }
    }

    /// Where page `index` of the chapter goes.
    #[must_use]
    pub fn path(&self, index: usize) -> PathBuf {
        self.paths[index].clone()
    }
}

/// `relative` as a PNG under the output folder: `ch1/001.jpg` → `ch1/001.png`.
fn rendered(relative: &Path, index: usize) -> PathBuf {
    let named = relative
        .file_stem()
        .and_then(|stem| stem.to_str())
        .is_some_and(|stem| !stem.is_empty());
    if named {
        relative.with_extension("png")
    } else {
        PathBuf::from(format!("page-{}.png", index + 1))
    }
}

/// `path` with a `-translated` suffix before its extension, numbered when an
/// earlier page already took the first one.
fn translated(path: &Path, count: Option<usize>) -> PathBuf {
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("page");
    let name = match count {
        None => format!("{stem}-translated.png"),
        Some(count) => format!("{stem}-translated-{count}.png"),
    };
    path.with_file_name(name)
}

/// A path as a set compares one: absolute, and lower-cased on Windows, whose
/// file system doesn't tell `A.png` from `a.png`.
fn key(path: &Path) -> String {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
    let key = absolute.to_string_lossy();
    if cfg!(windows) {
        key.to_lowercase()
    } else {
        key.into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(name: &str, path: Option<&Path>) -> Page {
        Page {
            relative: PathBuf::from(name),
            path: path.map(Path::to_owned),
            bytes: Vec::new(),
        }
    }

    #[test]
    fn a_rendered_page_keeps_its_sources_name() {
        let folder = tempfile::tempdir().expect("a folder");
        let pages = [page("001.jpg", None), page("002.jpg", None)];
        let export = Export::new(folder.path(), &pages);
        assert_eq!(export.path(0), folder.path().join("001.png"));
        assert_eq!(export.path(1), folder.path().join("002.png"));
    }

    #[test]
    fn a_page_never_replaces_its_own_scan() {
        let folder = tempfile::tempdir().expect("a folder");
        let source = folder.path().join("001.png");
        fs_err::write(&source, b"scan").expect("the scan");
        let pages = [page("001.png", Some(&source))];
        let export = Export::new(folder.path(), &pages);
        assert_eq!(export.path(0), folder.path().join("001-translated.png"));
    }

    #[test]
    fn two_pages_with_one_stem_do_not_share_a_name() {
        let folder = tempfile::tempdir().expect("a folder");
        let pages = [page("001.jpg", None), page("001.png", None)];
        let export = Export::new(folder.path(), &pages);
        assert_ne!(export.path(0), export.path(1));
        assert_eq!(export.path(1), folder.path().join("001-translated-2.png"));
    }

    #[test]
    fn a_pages_folder_is_kept() {
        let folder = tempfile::tempdir().expect("a folder");
        let pages = [page("ch1/001.jpg", None), page("ch2/001.jpg", None)];
        let export = Export::new(folder.path(), &pages);
        assert_eq!(export.path(0), folder.path().join("ch1/001.png"));
        assert_eq!(export.path(1), folder.path().join("ch2/001.png"));
    }

    #[test]
    fn a_nested_scan_is_not_replaced_in_the_source_folder() {
        let folder = tempfile::tempdir().expect("a folder");
        let source = folder.path().join("ch1/001.png");
        fs_err::create_dir_all(source.parent().expect("a folder")).expect("the folder");
        fs_err::write(&source, b"scan").expect("the scan");
        let pages = [page("ch1/001.png", Some(&source))];
        let export = Export::new(folder.path(), &pages);
        assert_eq!(export.path(0), folder.path().join("ch1/001-translated.png"));
    }
}
