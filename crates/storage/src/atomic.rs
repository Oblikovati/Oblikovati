// SPDX-License-Identifier: GPL-2.0-only
//! Same-directory atomic file staging and replacement via `tempfile` (zero `unsafe`).

use std::{
    error::Error,
    fmt,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

/// Sibling staging file that cleans up its temporary artifact if dropped before commit.
pub trait StagedFile {
    fn write_contents(&mut self, contents: &[u8]) -> io::Result<()>;
    fn synchronize(&mut self) -> io::Result<()>;
    fn commit(self, destination: &Path) -> io::Result<()>;
    fn commit_new(self, destination: &Path) -> io::Result<()>
    where
        Self: Sized,
    {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("destination {destination:?}: expected atomic non-clobbering creation"),
        ))
    }
}

/// Filesystem boundary creating same-directory temporary staging files.
pub trait AtomicFiles {
    type Stage: StagedFile;
    fn stage(&mut self, destination: &Path) -> io::Result<Self::Stage>;
}

/// Native sibling-temp atomic replacement backed by `tempfile::NamedTempFile`.
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeAtomicFiles;

/// Staged file backed by a sibling `NamedTempFile`.
pub struct NativeStagedFile(NamedTempFile);

impl AtomicFiles for NativeAtomicFiles {
    type Stage = NativeStagedFile;

    fn stage(&mut self, destination: &Path) -> io::Result<Self::Stage> {
        if destination.file_name().is_none() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("destination {destination:?}: expected a file name"),
            ));
        }
        let parent = destination
            .parent()
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        tempfile::Builder::new()
            .prefix(".oblikovati-save-")
            .tempfile_in(parent)
            .map(NativeStagedFile)
    }
}

impl StagedFile for NativeStagedFile {
    fn write_contents(&mut self, contents: &[u8]) -> io::Result<()> {
        self.0.write_all(contents)
    }

    fn synchronize(&mut self) -> io::Result<()> {
        apply_document_permissions(self.0.as_file())?;
        self.0.as_file().sync_all()
    }

    fn commit(self, destination: &Path) -> io::Result<()> {
        self.0
            .persist(destination)
            .map(|_| ())
            .map_err(|failure| failure.error)
    }

    fn commit_new(self, destination: &Path) -> io::Result<()> {
        self.0
            .persist_noclobber(destination)
            .map(|_| ())
            .map_err(|failure| failure.error)
    }
}

fn apply_document_permissions(file: &std::fs::File) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o644))?;
    }
    #[cfg(not(unix))]
    let _ = file;
    Ok(())
}

/// Structured atomic write failure preserving destination, phase, and I/O cause.
#[derive(Debug)]
pub struct AtomicWriteError {
    pub destination: PathBuf,
    pub phase: &'static str,
    cause: io::Error,
}

impl fmt::Display for AtomicWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {:?}: expected complete atomic replacement: {}",
            self.phase, self.destination, self.cause
        )
    }
}

impl Error for AtomicWriteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

/// Atomically replace `destination` after writing and syncing staged bytes.
pub fn replace_file<F: AtomicFiles>(
    destination: &Path,
    contents: &[u8],
    files: &mut F,
) -> Result<(), AtomicWriteError> {
    let staged = prepare_staged(destination, contents, files)?;
    staged
        .commit(destination)
        .map_err(|cause| AtomicWriteError {
            destination: destination.to_owned(),
            phase: "commit",
            cause,
        })
}

/// Atomically create a new file without overwriting an existing destination.
pub fn create_file<F: AtomicFiles>(
    destination: &Path,
    contents: &[u8],
    files: &mut F,
) -> Result<(), AtomicWriteError> {
    let staged = prepare_staged(destination, contents, files)?;
    staged
        .commit_new(destination)
        .map_err(|cause| AtomicWriteError {
            destination: destination.to_owned(),
            phase: "commit_new",
            cause,
        })
}

fn prepare_staged<F: AtomicFiles>(
    destination: &Path,
    contents: &[u8],
    files: &mut F,
) -> Result<F::Stage, AtomicWriteError> {
    let wrap = |phase, cause| AtomicWriteError {
        destination: destination.to_owned(),
        phase,
        cause,
    };
    let mut staged = files.stage(destination).map_err(|e| wrap("stage", e))?;
    staged
        .write_contents(contents)
        .map_err(|e| wrap("write", e))?;
    staged.synchronize().map_err(|e| wrap("sync", e))?;
    Ok(staged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_atomic_replace_and_create_work_without_clobbering() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("part.opd");
        let mut files = NativeAtomicFiles;
        create_file(&target, b"v1", &mut files).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"v1");
        let dup = create_file(&target, b"v2", &mut files).unwrap_err();
        assert_eq!(dup.phase, "commit_new");
        assert!(dup.source().is_some());
        assert!(dup.to_string().contains("commit_new"));
        replace_file(&target, b"v2", &mut files).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"v2");
        assert!(replace_file(Path::new("/"), b"x", &mut files).is_err());
    }
}
