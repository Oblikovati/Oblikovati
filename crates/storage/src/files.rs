// SPDX-License-Identifier: GPL-2.0-only
//! Document filesystem abstraction (`DocumentFiles`), native implementation,
//! and named in-memory test double (`MemoryDocumentFiles`).

use crate::atomic::{AtomicFiles, NativeAtomicFiles, StagedFile};
use std::{
    collections::BTreeMap,
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Filesystem boundary for reads, regular-file probes, canonical paths, and atomic replacement.
pub trait DocumentFiles: AtomicFiles {
    fn read_bytes(&mut self, path: &Path) -> io::Result<Vec<u8>>;
    fn is_regular_file(&mut self, path: &Path) -> io::Result<bool>;
    fn save_path(&mut self, requested: &Path) -> io::Result<PathBuf>;
    fn canonical_path(&mut self, requested: &Path) -> io::Result<PathBuf>;
}

/// Native filesystem implementation using `std::fs` and `NativeAtomicFiles`.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeDocumentFiles;

impl AtomicFiles for NativeDocumentFiles {
    type Stage = <NativeAtomicFiles as AtomicFiles>::Stage;

    fn stage(&mut self, destination: &Path) -> io::Result<Self::Stage> {
        NativeAtomicFiles.stage(destination)
    }
}

impl DocumentFiles for NativeDocumentFiles {
    fn read_bytes(&mut self, path: &Path) -> io::Result<Vec<u8>> {
        std::fs::read(path)
    }

    fn is_regular_file(&mut self, path: &Path) -> io::Result<bool> {
        match std::fs::metadata(path) {
            Ok(meta) => Ok(meta.is_file()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(err) => Err(err),
        }
    }

    fn save_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        match std::fs::symlink_metadata(requested) {
            Ok(_) => {
                if !std::fs::metadata(requested)?.is_file() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!("destination {requested:?}: expected a regular file"),
                    ));
                }
                std::fs::canonicalize(requested)
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                let name = requested.file_name().ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!("destination {requested:?}: expected a file name"),
                    )
                })?;
                let parent = requested
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                Ok(std::fs::canonicalize(parent)?.join(name))
            }
            Err(err) => Err(err),
        }
    }

    fn canonical_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        std::fs::canonicalize(requested)
    }
}

/// Named in-memory filesystem fake for deterministic headless tests.
#[derive(Clone, Debug, Default)]
pub struct MemoryDocumentFiles {
    entries: Arc<Mutex<BTreeMap<PathBuf, Vec<u8>>>>,
    fail_commit: bool,
}

impl MemoryDocumentFiles {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, path: impl Into<PathBuf>, bytes: impl Into<Vec<u8>>) {
        if let Ok(mut guard) = self.entries.lock() {
            guard.insert(path.into(), bytes.into());
        }
    }

    pub fn with_commit_failure(mut self, fail: bool) -> Self {
        self.fail_commit = fail;
        self
    }

    pub fn snapshot(&self, path: &Path) -> Option<Vec<u8>> {
        self.entries
            .lock()
            .ok()
            .and_then(|guard| guard.get(path).cloned())
    }
}

/// In-memory staged buffer that commits atomically into `MemoryDocumentFiles`.
pub struct MemoryStagedFile {
    entries: Arc<Mutex<BTreeMap<PathBuf, Vec<u8>>>>,
    buffer: Vec<u8>,
    synced: bool,
    fail_commit: bool,
}

impl AtomicFiles for MemoryDocumentFiles {
    type Stage = MemoryStagedFile;

    fn stage(&mut self, _destination: &Path) -> io::Result<Self::Stage> {
        Ok(MemoryStagedFile {
            entries: Arc::clone(&self.entries),
            buffer: Vec::new(),
            synced: false,
            fail_commit: self.fail_commit,
        })
    }
}

impl StagedFile for MemoryStagedFile {
    fn write_contents(&mut self, contents: &[u8]) -> io::Result<()> {
        self.buffer.extend_from_slice(contents);
        Ok(())
    }

    fn synchronize(&mut self) -> io::Result<()> {
        self.synced = true;
        Ok(())
    }

    fn commit(self, destination: &Path) -> io::Result<()> {
        if self.fail_commit || !self.synced {
            return Err(io::Error::other(format!(
                "memory commit {destination:?}: simulated failure or unsynced stage"
            )));
        }
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| io::Error::other("memory filesystem lock poisoned"))?;
        guard.insert(destination.to_owned(), self.buffer);
        Ok(())
    }

    fn commit_new(self, destination: &Path) -> io::Result<()> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| io::Error::other("memory filesystem lock poisoned"))?;
        if guard.contains_key(destination) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("destination {destination:?}: file already exists"),
            ));
        }
        guard.insert(destination.to_owned(), self.buffer);
        Ok(())
    }
}

impl DocumentFiles for MemoryDocumentFiles {
    fn read_bytes(&mut self, path: &Path) -> io::Result<Vec<u8>> {
        let guard = self
            .entries
            .lock()
            .map_err(|_| io::Error::other("memory filesystem lock poisoned"))?;
        guard.get(path).cloned().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("path {path:?}: expected an existing in-memory file"),
            )
        })
    }

    fn is_regular_file(&mut self, path: &Path) -> io::Result<bool> {
        let guard = self
            .entries
            .lock()
            .map_err(|_| io::Error::other("memory filesystem lock poisoned"))?;
        Ok(guard.contains_key(path))
    }

    fn save_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        Ok(requested.to_owned())
    }

    fn canonical_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        if !self.is_regular_file(requested)? {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("path {requested:?}: expected an existing file"),
            ));
        }
        Ok(requested.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atomic::{create_file, replace_file};

    #[test]
    fn memory_document_files_preserves_old_data_on_failed_commit() {
        let mut mem = MemoryDocumentFiles::new();
        let p = Path::new("/mem/part.opd");
        assert!(!mem.is_regular_file(p).unwrap());
        assert!(mem.canonical_path(p).is_err());
        create_file(p, b"original", &mut mem).unwrap();
        assert_eq!(mem.read_bytes(p).unwrap(), b"original");
        assert_eq!(mem.canonical_path(p).unwrap(), p);
        assert!(create_file(p, b"dup", &mut mem).is_err());

        let mut failing = mem.clone().with_commit_failure(true);
        assert!(replace_file(p, b"corrupt", &mut failing).is_err());
        assert_eq!(mem.snapshot(p).as_deref(), Some(&b"original"[..]));
    }

    #[test]
    fn native_document_files_resolves_new_and_existing_paths() {
        let dir = tempfile::tempdir().unwrap();
        let mut native = NativeDocumentFiles;
        let new_file = dir.path().join("fresh.opd");
        assert!(!native.is_regular_file(&new_file).unwrap());
        let resolved = native.save_path(&new_file).unwrap();
        assert!(resolved.ends_with("fresh.opd"));
        replace_file(&new_file, b"payload", &mut native).unwrap();
        assert!(native.is_regular_file(&new_file).unwrap());
        assert_eq!(native.read_bytes(&new_file).unwrap(), b"payload");
        assert_eq!(
            native.save_path(&new_file).unwrap(),
            native.canonical_path(&new_file).unwrap()
        );
        assert!(native.save_path(dir.path()).is_err());
    }
}
