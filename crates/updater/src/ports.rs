// SPDX-License-Identifier: GPL-2.0-only
//! Dependency-injection traits isolating filesystem, HTTP, clock, and command I/O.

use crate::error::UpdaterError;
pub use crate::http_transport::SystemHttpTransport;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

/// Chunk returned by an HTTP range or full download request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RangeChunk {
    pub bytes: Vec<u8>,
    pub total_size: Option<u64>,
    pub resumed: bool,
}

/// Captured exit status and streams from an external command execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandOutput {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Injectable filesystem operations enabling hermetic updater tests.
pub trait FileSystem: Send + Sync {
    fn exists(&self, path: &Path) -> bool;
    fn read(&self, path: &Path) -> Result<Vec<u8>, UpdaterError>;
    fn write(&self, path: &Path, data: &[u8]) -> Result<(), UpdaterError>;
    fn append(&self, path: &Path, data: &[u8]) -> Result<(), UpdaterError>;
    fn file_len(&self, path: &Path) -> Result<u64, UpdaterError>;
    fn rename(&self, from: &Path, to: &Path) -> Result<(), UpdaterError>;
    fn copy(&self, from: &Path, to: &Path) -> Result<(), UpdaterError>;
    fn remove_path(&self, path: &Path) -> Result<(), UpdaterError>;
    fn create_dir_all(&self, path: &Path) -> Result<(), UpdaterError>;
    fn list_dir(&self, path: &Path) -> Result<Vec<PathBuf>, UpdaterError>;
    fn set_executable(&self, _path: &Path) -> Result<(), UpdaterError> {
        Ok(())
    }
    fn env_var(&self, key: &str) -> Option<String>;
}

/// Injectable HTTP transport supporting full fetches and Range resume.
pub trait HttpTransport: Send + Sync {
    fn get_bytes(&self, url: &str) -> Result<Vec<u8>, UpdaterError>;
    fn get_range(&self, url: &str, offset: u64) -> Result<RangeChunk, UpdaterError>;
}

/// Injectable wall clock for anti-replay checks.
pub trait Clock: Send + Sync {
    fn now_unix(&self) -> u64;
}

/// Injectable process runner for package-manager probes, signatures, and smoke checks.
pub trait CommandExecutor: Send + Sync {
    fn run(&self, program: &str, args: &[&str]) -> Result<CommandOutput, UpdaterError>;
}

/// Default OS-backed filesystem implementation.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsFileSystem;

impl FileSystem for OsFileSystem {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, UpdaterError> {
        fs::read(path).map_err(|e| UpdaterError::Io(format!("read {}: {e}", path.display())))
    }

    fn write(&self, path: &Path, data: &[u8]) -> Result<(), UpdaterError> {
        if let Some(parent) = path.parent() {
            self.create_dir_all(parent)?;
        }
        fs::write(path, data)
            .map_err(|e| UpdaterError::Io(format!("write {}: {e}", path.display())))
    }

    fn append(&self, path: &Path, data: &[u8]) -> Result<(), UpdaterError> {
        if let Some(parent) = path.parent() {
            self.create_dir_all(parent)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| UpdaterError::Io(format!("open {}: {e}", path.display())))?;
        file.write_all(data)
            .map_err(|e| UpdaterError::Io(format!("append {}: {e}", path.display())))
    }

    fn file_len(&self, path: &Path) -> Result<u64, UpdaterError> {
        fs::metadata(path)
            .map(|m| m.len())
            .map_err(|e| UpdaterError::Io(format!("metadata {}: {e}", path.display())))
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<(), UpdaterError> {
        fs::rename(from, to).map_err(|e| {
            UpdaterError::Io(format!(
                "rename {} -> {}: {e}",
                from.display(),
                to.display()
            ))
        })
    }

    fn copy(&self, from: &Path, to: &Path) -> Result<(), UpdaterError> {
        if let Some(parent) = to.parent() {
            self.create_dir_all(parent)?;
        }
        fs::copy(from, to).map(|_| ()).map_err(|e| {
            UpdaterError::Io(format!("copy {} -> {}: {e}", from.display(), to.display()))
        })
    }

    fn remove_path(&self, path: &Path) -> Result<(), UpdaterError> {
        if !path.exists() {
            return Ok(());
        }
        let res = if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };
        res.map_err(|e| UpdaterError::Io(format!("remove {}: {e}", path.display())))
    }

    fn create_dir_all(&self, path: &Path) -> Result<(), UpdaterError> {
        fs::create_dir_all(path)
            .map_err(|e| UpdaterError::Io(format!("create_dir_all {}: {e}", path.display())))
    }

    fn list_dir(&self, path: &Path) -> Result<Vec<PathBuf>, UpdaterError> {
        let entries = fs::read_dir(path)
            .map_err(|e| UpdaterError::Io(format!("read_dir {}: {e}", path.display())))?;
        let mut out = Vec::new();
        for entry in entries {
            let entry = entry
                .map_err(|e| UpdaterError::Io(format!("dir entry {}: {e}", path.display())))?;
            out.push(entry.path());
        }
        out.sort();
        Ok(out)
    }

    fn env_var(&self, key: &str) -> Option<String> {
        std::env::var(key).ok().filter(|v| !v.is_empty())
    }

    fn set_executable(&self, path: &Path) -> Result<(), UpdaterError> {
        set_unix_executable(path)
    }
}

#[cfg(unix)]
fn set_unix_executable(path: &Path) -> Result<(), UpdaterError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .map_err(|e| UpdaterError::Io(format!("chmod +x {}: {e}", path.display())))
}

#[cfg(not(unix))]
fn set_unix_executable(_path: &Path) -> Result<(), UpdaterError> {
    Ok(())
}

/// Default OS wall clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_unix(&self) -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
}

/// Default OS subprocess executor.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsCommandExecutor;

impl CommandExecutor for OsCommandExecutor {
    fn run(&self, program: &str, args: &[&str]) -> Result<CommandOutput, UpdaterError> {
        let out = Command::new(program)
            .args(args)
            .output()
            .map_err(|e| UpdaterError::Io(format!("spawn {program}: {e}")))?;
        Ok(CommandOutput {
            status: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
}
