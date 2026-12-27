// SPDX-License-Identifier: GPL-2.0-only
//! In-memory `DocumentFiles` store for browser WebAssembly sessions and isolated tests.

use super::DocumentFiles;
use super::old_versions::{existing_versions, version_path};
use crate::{
    atomic::{AtomicFiles, StagedFile},
    probe::ProjectFileProbe,
    reader::PackageFileReader,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    io,
    path::{Component, Path, PathBuf},
    rc::Rc,
};

/// In-memory document store implementing [`DocumentFiles`] with atomic staging semantics.
///
/// ```
/// use oblikovati_storage::MemoryDocumentFiles;
/// let mut files = MemoryDocumentFiles::default();
/// files.insert("/web/Part1.opd", b"demo".to_vec()).unwrap();
/// assert!(files.contains("/web/Part1.opd"));
/// ```
#[derive(Clone, Default)]
pub struct MemoryDocumentFiles {
    entries: Rc<RefCell<Entries>>,
}

/// The files, and the paths that a host with permanent storage did not store yet.
#[derive(Default)]
struct Entries {
    files: BTreeMap<PathBuf, Vec<u8>>,
    changed: BTreeSet<PathBuf>,
}

impl Entries {
    fn insert(&mut self, path: PathBuf, bytes: Vec<u8>) {
        self.changed.insert(path.clone());
        self.files.insert(path, bytes);
    }

    fn remove(&mut self, path: &Path) -> Option<Vec<u8>> {
        let bytes = self.files.remove(path)?;
        self.changed.insert(path.to_path_buf());
        Some(bytes)
    }
}

/// Staged in-memory write that replaces the target only when committed.
pub struct MemoryStagedFile {
    entries: Rc<RefCell<Entries>>,
    buffer: Vec<u8>,
    synchronized: bool,
}

impl MemoryDocumentFiles {
    /// Insert or replace raw bytes at a normalized path.
    /// Example: `files.insert("/web/Part1.opd", bytes)?`.
    pub fn insert(&mut self, path: impl AsRef<Path>, bytes: Vec<u8>) -> io::Result<PathBuf> {
        let normalized = normalize_virtual_path(path.as_ref())?;
        self.entries.borrow_mut().insert(normalized.clone(), bytes);
        Ok(normalized)
    }

    /// Borrow a copy of stored bytes for a normalized path, if present.
    /// Example: `let bytes = files.get("/web/Part1.opd");`.
    pub fn get(&self, path: impl AsRef<Path>) -> Option<Vec<u8>> {
        let normalized = normalize_virtual_path(path.as_ref()).ok()?;
        self.entries.borrow().files.get(&normalized).cloned()
    }

    /// Report whether a normalized path exists in the store.
    /// Example: `assert!(files.contains("/web/Part1.opd"));`.
    pub fn contains(&self, path: impl AsRef<Path>) -> bool {
        normalize_virtual_path(path.as_ref())
            .ok()
            .is_some_and(|key| self.entries.borrow().files.contains_key(&key))
    }

    /// Remove a stored entry and return its previous bytes, if present.
    /// Example: `files.remove("/web/Part1.opd");`.
    pub fn remove(&mut self, path: impl AsRef<Path>) -> Option<Vec<u8>> {
        let normalized = normalize_virtual_path(path.as_ref()).ok()?;
        self.entries.borrow_mut().remove(&normalized)
    }

    /// List all stored paths in sorted deterministic order.
    /// Example: `let paths = files.paths();`.
    pub fn paths(&self) -> Vec<PathBuf> {
        self.entries.borrow().files.keys().cloned().collect()
    }

    /// Use the contents of a file without a copy of them, because a file can be large.
    /// Example: `let size = files.read_with("/web/Part1.opd", <[u8]>::len);`.
    pub fn read_with<R>(&self, path: impl AsRef<Path>, read: impl FnOnce(&[u8]) -> R) -> Option<R> {
        let normalized = normalize_virtual_path(path.as_ref()).ok()?;
        let entries = self.entries.borrow();
        entries.files.get(&normalized).map(|bytes| read(bytes))
    }

    /// Put back a file that the host has in permanent storage; it does not count as a change.
    /// Example: `files.restore("/web/Part1.opd", stored_bytes)?;`.
    pub fn restore(&mut self, path: impl AsRef<Path>, bytes: Vec<u8>) -> io::Result<PathBuf> {
        let normalized = normalize_virtual_path(path.as_ref())?;
        let mut entries = self.entries.borrow_mut();
        entries.files.insert(normalized.clone(), bytes);
        Ok(normalized)
    }

    /// The next path that was written or removed; one without a file was removed.
    /// Example: `while let Some(path) = files.next_change() { store(&path); files.clear_change(&path); }`.
    pub fn next_change(&self) -> Option<PathBuf> {
        self.entries.borrow().changed.first().cloned()
    }

    /// The host has the change of this path.
    /// Example: `files.clear_change(&path);`.
    pub fn clear_change(&self, path: &Path) {
        self.entries.borrow_mut().changed.remove(path);
    }
}

impl ProjectFileProbe for MemoryDocumentFiles {
    fn is_regular_file(&mut self, path: &Path) -> io::Result<bool> {
        let normalized = normalize_virtual_path(path)?;
        Ok(self.entries.borrow().files.contains_key(&normalized))
    }
}

impl PackageFileReader for MemoryDocumentFiles {
    fn read(&mut self, path: &Path) -> io::Result<Vec<u8>> {
        let normalized = normalize_virtual_path(path)?;
        self.entries
            .borrow()
            .files
            .get(&normalized)
            .cloned()
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("memory file {normalized:?}: expected an existing entry"),
                )
            })
    }
}

impl AtomicFiles for MemoryDocumentFiles {
    type Stage = MemoryStagedFile;

    fn stage(&mut self, destination: &Path) -> io::Result<Self::Stage> {
        let _ = normalize_virtual_path(destination)?;
        Ok(MemoryStagedFile {
            entries: Rc::clone(&self.entries),
            buffer: Vec::new(),
            synchronized: false,
        })
    }
}

impl StagedFile for MemoryStagedFile {
    fn write_contents(&mut self, contents: &[u8]) -> io::Result<()> {
        self.buffer.extend_from_slice(contents);
        Ok(())
    }

    fn synchronize(&mut self) -> io::Result<()> {
        self.synchronized = true;
        Ok(())
    }

    fn commit(self, destination: &Path) -> io::Result<()> {
        let normalized = normalize_virtual_path(destination)?;
        self.entries.borrow_mut().insert(normalized, self.buffer);
        Ok(())
    }

    fn commit_new(self, destination: &Path) -> io::Result<()> {
        let normalized = normalize_virtual_path(destination)?;
        let mut entries = self.entries.borrow_mut();
        if entries.files.contains_key(&normalized) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("memory file {normalized:?}: expected an unused destination"),
            ));
        }
        entries.insert(normalized, self.buffer);
        Ok(())
    }
}

impl DocumentFiles for MemoryDocumentFiles {
    fn save_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        normalize_virtual_path(requested)
    }

    fn canonical_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        let normalized = normalize_virtual_path(requested)?;
        if !self.entries.borrow().files.contains_key(&normalized) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("memory file {normalized:?}: expected an existing entry"),
            ));
        }
        Ok(normalized)
    }

    fn keep_old_version(&mut self, file: &Path, count: usize) -> io::Result<()> {
        let file = normalize_virtual_path(file)?;
        let mut entries = self.entries.borrow_mut();
        let (Some(bytes), true) = (entries.files.get(&file).cloned(), count > 0) else {
            return Ok(());
        };
        let versions = existing_versions(&file, |path| entries.files.contains_key(path));
        let older: Vec<_> = versions
            .iter()
            .filter_map(|path| entries.remove(path))
            .collect();
        let kept = std::iter::once(bytes).chain(older).take(count);
        let places = (1..).map_while(|number| version_path(&file, number));
        for (place, bytes) in places.zip(kept) {
            entries.insert(place, bytes);
        }
        Ok(())
    }
}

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

fn normalize_virtual_path(path: &Path) -> io::Result<PathBuf> {
    if path.file_name().is_none() {
        return Err(invalid_virtual_path(
            path,
            "expected a path with a file name",
        ));
    }
    let root = virtual_root();
    let mut normalized = root.to_path_buf();
    for component in path.components() {
        apply_virtual_component(root, &mut normalized, component);
    }
    if normalized.file_name().is_none() {
        return Err(invalid_virtual_path(path, "expected a non-root file path"));
    }
    Ok(normalized)
}

fn apply_virtual_component(root: &Path, normalized: &mut PathBuf, component: Component<'_>) {
    match component {
        Component::RootDir | Component::CurDir | Component::Prefix(_) => {}
        Component::ParentDir if normalized != root => {
            normalized.pop();
        }
        Component::ParentDir => {}
        Component::Normal(segment) => normalized.push(segment),
    }
}

fn invalid_virtual_path(path: &Path, expected: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("memory path {path:?}: {expected}"),
    )
}
