// SPDX-License-Identifier: GPL-2.0-only

use super::{DocumentFiles, MemoryDocumentFiles};
use crate::{
    atomic::{AtomicFiles, create_file, replace_file},
    probe::ProjectFileProbe,
    reader::PackageFileReader,
};
use std::{io, path::Path};

fn virtual_root() -> &'static Path {
    #[cfg(windows)]
    {
        Path::new(r"C:\")
    }
    #[cfg(not(windows))]
    {
        Path::new("/")
    }
}

#[test]
fn memory_files_round_trip_atomic_replace_and_noclobber() {
    let mut files = MemoryDocumentFiles::default();
    let path = Path::new("/web/sub/../Part1.opd");
    let saved = files.save_path(path).unwrap();
    assert_eq!(saved, virtual_root().join("web").join("Part1.opd"));
    #[cfg(not(target_arch = "wasm32"))]
    assert!(saved.is_absolute(), "expected absolute path, got {saved:?}");
    assert!(files.canonical_path(&saved).is_err());

    create_file(path, b"first", &mut files).unwrap();
    assert!(files.is_regular_file(&saved).unwrap());
    assert_eq!(files.canonical_path(path).unwrap(), saved);
    assert_eq!(files.read(&saved).unwrap(), b"first");
    assert_eq!(files.get(&saved).unwrap(), b"first");
    assert_eq!(files.paths(), vec![saved.clone()]);

    let err = create_file(&saved, b"second", &mut files).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);

    replace_file(&saved, b"updated", &mut files).unwrap();
    assert_eq!(files.read(&saved).unwrap(), b"updated");
    assert_eq!(files.remove(&saved).unwrap(), b"updated");
    assert!(!files.contains(&saved));
    assert!(files.read(&saved).is_err());
}

#[test]
fn memory_files_reject_empty_and_root_paths() {
    let mut files = MemoryDocumentFiles::default();
    assert!(files.insert("", vec![]).is_err());
    assert!(files.insert("/", vec![]).is_err());
    assert!(files.stage(Path::new("/")).is_err());
}

/// Two files and a folder in a new folder, which the caller lists and empties.
fn list_and_delete(files: &mut impl DocumentFiles, root: &Path) {
    let folder = root.join("made").join("deep");
    assert!(files.files_in(&folder).unwrap().is_empty());
    files.make_folder(&folder).unwrap();
    for name in ["b.opd", "a.opd"] {
        create_file(&folder.join(name), b"part", files).unwrap();
    }
    files.make_folder(&folder.join("inner")).unwrap();
    let listed = files.files_in(&folder).unwrap();
    assert_eq!(listed, ["a.opd", "b.opd"].map(|name| folder.join(name)));
    files.delete_file(&listed[0]).unwrap();
    assert_eq!(files.files_in(&folder).unwrap(), [folder.join("b.opd")]);
    assert!(files.delete_file(&listed[0]).is_err());
}

#[test]
fn a_new_folder_lists_its_files_by_name() {
    let folder = tempfile::tempdir().unwrap();
    list_and_delete(&mut super::super::NativeDocumentFiles, folder.path());
    list_and_delete(
        &mut MemoryDocumentFiles::default(),
        &virtual_root().join("web"),
    );
}
