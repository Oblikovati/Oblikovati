// SPDX-License-Identifier: GPL-2.0-only
//! Documents of a host without a file system, for example a browser, for the document dialogs.
use super::{FileFacts, FolderEntry, sort_entries};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    path::{Path, PathBuf},
    rc::Rc,
};

type Listing = Rc<dyn Fn() -> Vec<(PathBuf, u64)>>;

thread_local! {
    static STORED: RefCell<Option<(String, Listing)>> = const { RefCell::new(None) };
}

/// Make the document dialogs of this thread show the paths and sizes that `files` gives, not the
/// disk. A new dialog starts in the folder `home`.
///
/// # Example
/// ```no_run
/// let files = || vec![(std::path::PathBuf::from("/web/Part1.opd"), 512)];
/// oblikovati_gui::show_stored_files("/web", files);
/// ```
pub fn show_stored_files(home: &str, files: impl Fn() -> Vec<(PathBuf, u64)> + 'static) {
    STORED.with(|stored| *stored.borrow_mut() = Some((home.to_owned(), Rc::new(files))));
}

pub(super) fn home() -> Option<String> {
    STORED.with(|stored| stored.borrow().as_ref().map(|(home, _)| home.clone()))
}

fn files() -> Option<Vec<(PathBuf, u64)>> {
    let listing = STORED.with(|stored| stored.borrow().as_ref().map(|(_, it)| Rc::clone(it)))?;
    Some(listing())
}

/// A folder exists only through its files, thus an unknown folder is an empty one.
pub(super) fn entries(folder: &str) -> Option<Vec<FolderEntry>> {
    let mut rows = BTreeMap::new();
    for (path, size) in files()? {
        let Ok(inside) = path.strip_prefix(folder) else {
            continue;
        };
        let mut parts = inside.components();
        let Some(name) = parts.next() else { continue };
        let name = name.as_os_str().to_string_lossy().into_owned();
        let is_folder = parts.next().is_some();
        rows.insert((name, is_folder), size);
    }
    let mut rows: Vec<_> = rows.into_iter().map(folder_entry).collect();
    sort_entries(&mut rows);
    Some(rows)
}

fn folder_entry(((name, is_folder), size): ((String, bool), u64)) -> FolderEntry {
    FolderEntry {
        name,
        is_folder,
        size: if is_folder { 0 } else { size },
        modified: None,
    }
}

pub(super) fn facts(path: &str) -> Option<Result<FileFacts, String>> {
    let size = files()?
        .into_iter()
        .find_map(|(file, size)| (file == Path::new(path)).then_some(size));
    let facts = size.map(|size| FileFacts {
        size,
        ..FileFacts::default()
    });
    Some(facts.ok_or_else(|| format!("file {path:?}: expected a stored file")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::file_system::{GuiFolders, NativeFolders};

    #[test]
    fn the_dialogs_show_the_files_of_the_host_and_not_the_disk() {
        // Each test has its own thread, thus the other tests keep the disk.
        show_stored_files("/web", || {
            let file = |path: &str, size| (PathBuf::from(path), size);
            vec![
                file("/web/rig/parts/a.opd", 7),
                file("/web/rig/b.opd", 8),
                file("/web/top.oad", 9),
                file("/webcam/other.opd", 1),
            ]
        });
        let names = |folder| -> Vec<(String, bool, u64)> {
            let rows = NativeFolders.entries(folder).unwrap();
            rows.into_iter()
                .map(|row| (row.name, row.is_folder, row.size))
                .collect()
        };
        assert_eq!(NativeFolders.default_folder(), "/web");
        assert_eq!(
            names("/web"),
            [("rig".into(), true, 0), ("top.oad".into(), false, 9)]
        );
        assert_eq!(
            names("/web/rig"),
            [("parts".into(), true, 0), ("b.opd".into(), false, 8)]
        );
        assert!(names("/web/empty").is_empty());
        assert_eq!(NativeFolders.file_facts("/web/rig/b.opd").unwrap().size, 8);
        let refusal = NativeFolders.file_facts("/web/none.opd").unwrap_err();
        assert!(refusal.contains("/web/none.opd"));
        assert_eq!(NativeFolders.system_locations()[0].1, "/web");
    }
}
