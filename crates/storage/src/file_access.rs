// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    atomic::{AtomicFiles, NativeAtomicFiles},
    probe::{NativeProjectFileProbe, ProjectFileProbe},
    reader::{NativePackageReader, PackageFileReader},
};
use std::{
    io,
    path::{Path, PathBuf},
};

mod memory;
#[cfg(test)]
mod memory_tests;
mod old_versions;
#[cfg(test)]
mod old_versions_tests;
pub use memory::MemoryDocumentFiles;

/// Filesystem boundary for canonical-path lookup, reads, and atomic replacement.
pub trait DocumentFiles: AtomicFiles + PackageFileReader {
    /// Resolve a save destination, permitting a new file under an existing parent.
    /// Example: `let path = files.save_path(requested)?;` before checking workspace ownership.
    fn save_path(&mut self, requested: &Path) -> io::Result<PathBuf>;
    /// Resolve an existing file without application-specific case folding.
    /// Example: `let path = files.canonical_path(requested)?;`.
    fn canonical_path(&mut self, requested: &Path) -> io::Result<PathBuf>;
    /// Copy an existing file into its `OldVersions` folder before a save replaces it, and keep at
    /// most `count` old versions there. A new file and a count of zero change nothing.
    /// Example: `files.keep_old_version(&path, 3)?;`.
    fn keep_old_version(&mut self, file: &Path, count: usize) -> io::Result<()>;
    /// The files in `folder` by name. A folder that does not exist has no files.
    /// Example: `let checkpoints = files.files_in(&folder)?;`.
    fn files_in(&mut self, folder: &Path) -> io::Result<Vec<PathBuf>>;
    /// Make `folder` and the folders above it, when they do not exist.
    /// Example: `files.make_folder(&folder)?;` before a save into a new folder.
    fn make_folder(&mut self, folder: &Path) -> io::Result<()>;
    /// Delete one file that the application made.
    /// Example: `files.delete_file(&oldest)?;`.
    fn delete_file(&mut self, file: &Path) -> io::Result<()>;
}

/// Native access through the existing package reader and atomic writer.
pub struct NativeDocumentFiles;
impl ProjectFileProbe for NativeDocumentFiles {
    fn is_regular_file(&mut self, path: &Path) -> io::Result<bool> {
        NativeProjectFileProbe.is_regular_file(path)
    }
}
impl PackageFileReader for NativeDocumentFiles {
    fn read(&mut self, path: &Path) -> io::Result<Vec<u8>> {
        NativePackageReader.read(path)
    }
}
impl AtomicFiles for NativeDocumentFiles {
    type Stage = <NativeAtomicFiles as AtomicFiles>::Stage;
    fn stage(&mut self, path: &Path) -> io::Result<Self::Stage> {
        NativeAtomicFiles.stage(path)
    }
}
impl DocumentFiles for NativeDocumentFiles {
    fn save_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        match std::fs::symlink_metadata(requested) {
            Ok(_) => existing_destination(requested),
            Err(error) if error.kind() == io::ErrorKind::NotFound => new_destination(requested),
            Err(error) => Err(error),
        }
    }
    fn canonical_path(&mut self, requested: &Path) -> io::Result<PathBuf> {
        std::fs::canonicalize(requested)
    }
    fn keep_old_version(&mut self, file: &Path, count: usize) -> io::Result<()> {
        old_versions::keep_native(file, count)
    }
    fn files_in(&mut self, folder: &Path) -> io::Result<Vec<PathBuf>> {
        if !std::fs::exists(folder)? {
            return Ok(Vec::new());
        }
        let entries = std::fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.path()));
        let mut files = entries.collect::<io::Result<Vec<_>>>()?;
        files.retain(|path| path.is_file());
        files.sort();
        Ok(files)
    }
    fn make_folder(&mut self, folder: &Path) -> io::Result<()> {
        std::fs::create_dir_all(folder)
    }
    fn delete_file(&mut self, file: &Path) -> io::Result<()> {
        std::fs::remove_file(file)
    }
}

fn existing_destination(requested: &Path) -> io::Result<PathBuf> {
    if !std::fs::metadata(requested)?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("destination {requested:?}: expected a regular file"),
        ));
    }
    std::fs::canonicalize(requested)
}

fn new_destination(requested: &Path) -> io::Result<PathBuf> {
    let name = requested.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("destination {requested:?}: expected a file name"),
        )
    })?;
    let parent = requested
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    Ok(std::fs::canonicalize(parent)?.join(name))
}
