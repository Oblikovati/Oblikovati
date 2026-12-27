// SPDX-License-Identifier: GPL-2.0-only
//! A save keeps the files that it replaces, up to the chosen count (#4394).

use super::{DocumentFiles, MemoryDocumentFiles, NativeDocumentFiles};
use crate::replace_file;
use std::path::{Path, PathBuf};

/// Save the numbers 1 to `saves` into one file, and return what the old versions hold.
fn old_versions<F: DocumentFiles>(
    files: &mut F,
    folder: &Path,
    saves: u8,
    count: usize,
) -> Vec<u8> {
    let file = folder.join("bracket.opd");
    for number in 1..=saves {
        files.keep_old_version(&file, count).unwrap();
        replace_file(&file, &[number], files).unwrap();
    }
    let place = |number: u8| folder.join(format!("OldVersions/bracket.{number}.opd"));
    let read = (1..=9).map_while(|number| files.read(&place(number)).ok());
    read.map(|bytes| bytes[0]).collect()
}

fn check<F: DocumentFiles>(files: &mut F, folder: &Path) {
    assert!(old_versions(files, &folder.join("a"), 3, 0).is_empty());
    assert_eq!(old_versions(files, &folder.join("b"), 5, 3), [4, 3, 2]);
    assert_eq!(
        old_versions(files, &folder.join("b"), 1, 1),
        [5],
        "a smaller count"
    );
}

#[test]
fn the_native_files_keep_old_versions() {
    let folder = tempfile::tempdir().unwrap();
    for name in ["a", "b"] {
        std::fs::create_dir(folder.path().join(name)).unwrap();
    }
    check(&mut NativeDocumentFiles, folder.path());
}

#[test]
fn the_memory_files_keep_old_versions() {
    check(&mut MemoryDocumentFiles::default(), &PathBuf::from("/work"));
}
