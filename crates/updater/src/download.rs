// SPDX-License-Identifier: GPL-2.0-only
//! Resumable staged artifact downloader with exact byte-size and SHA-256 verification.

use crate::{
    error::UpdaterError,
    manifest::UpdateArtifact,
    ports::{FileSystem, HttpTransport},
};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Progress summary emitted after a download attempt.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DownloadOutcome {
    pub staged_path: PathBuf,
    pub bytes_written: u64,
    pub resumed_from_offset: u64,
}

/// Download `artifact` into `dest_path` using a `.part` staging file with HTTP Range resume.
pub fn download_verified_artifact(
    artifact: &UpdateArtifact,
    dest_path: &Path,
    fs: &dyn FileSystem,
    http: &dyn HttpTransport,
) -> Result<DownloadOutcome, UpdaterError> {
    let part_path = part_file_path(dest_path);
    let offset = existing_resume_offset(&part_path, artifact.size_bytes, fs)?;
    let chunk = http.get_range(&artifact.url, offset)?;
    write_received_chunk(&part_path, offset, &chunk.bytes, chunk.resumed, fs)?;
    let resumed_from = if chunk.resumed { offset } else { 0 };
    verify_staged_file(&part_path, artifact, fs)?;
    fs.rename(&part_path, dest_path)?;
    Ok(DownloadOutcome {
        staged_path: dest_path.to_path_buf(),
        bytes_written: artifact.size_bytes,
        resumed_from_offset: resumed_from,
    })
}

fn part_file_path(dest: &Path) -> PathBuf {
    let mut os = dest.as_os_str().to_os_string();
    os.push(".part");
    PathBuf::from(os)
}

fn existing_resume_offset(
    part_path: &Path,
    expected_size: u64,
    fs: &dyn FileSystem,
) -> Result<u64, UpdaterError> {
    if !fs.exists(part_path) {
        return Ok(0);
    }
    let len = fs.file_len(part_path)?;
    if len < expected_size {
        return Ok(len);
    }
    fs.remove_path(part_path)?;
    Ok(0)
}

fn write_received_chunk(
    part_path: &Path,
    offset: u64,
    bytes: &[u8],
    resumed: bool,
    fs: &dyn FileSystem,
) -> Result<(), UpdaterError> {
    if offset > 0 && resumed {
        return fs.append(part_path, bytes);
    }
    fs.write(part_path, bytes)
}

fn verify_staged_file(
    part_path: &Path,
    artifact: &UpdateArtifact,
    fs: &dyn FileSystem,
) -> Result<(), UpdaterError> {
    let data = fs.read(part_path)?;
    let actual_len = data.len() as u64;
    if actual_len != artifact.size_bytes {
        let _ = fs.remove_path(part_path);
        return Err(UpdaterError::Integrity(format!(
            "artifact size {actual_len}: expected {} bytes",
            artifact.size_bytes
        )));
    }
    let digest = format!("{:x}", Sha256::digest(&data));
    if digest != artifact.sha256 {
        let _ = fs.remove_path(part_path);
        return Err(UpdaterError::Integrity(format!(
            "artifact sha256 {digest}: expected {}",
            artifact.sha256
        )));
    }
    Ok(())
}
