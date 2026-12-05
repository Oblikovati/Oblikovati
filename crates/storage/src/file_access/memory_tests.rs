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
