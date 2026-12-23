// SPDX-License-Identifier: GPL-2.0-only
//! Keep the files that a save replaces: `OldVersions/<name>.<n>.<ending>`, with 1 as the newest
//! (#4394).

use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};

const FOLDER: &str = "OldVersions";

/// The path of one old version of `file`. Example: `OldVersions/bracket.1.opd`.
pub(super) fn version_path(file: &Path, number: usize) -> Option<PathBuf> {
    let mut name = OsString::from(file.file_stem()?);
    name.push(format!(".{number}"));
    if let Some(ending) = file.extension() {
        name.push(".");
        name.push(ending);
    }
    Some(file.parent()?.join(FOLDER).join(name))
}

/// Copy the file before a save replaces it, and keep at most `count` old versions. The file
/// itself stays, thus a save that fails does not lose it.
pub(super) fn keep_native(file: &Path, count: usize) -> io::Result<()> {
    let Some(newest) = version_path(file, 1).filter(|_| count > 0) else {
        return Ok(());
    };
    if !fs::exists(file)? {
        return Ok(());
    }
    if let Some(folder) = newest.parent() {
        fs::create_dir_all(folder)?;
    }
    let versions = existing_versions(file, |path| path.is_file());
    for (number, path) in versions.iter().enumerate().rev() {
        match version_path(file, number + 2).filter(|_| number + 1 < count) {
            Some(older) => fs::rename(path, older)?,
            None => fs::remove_file(path)?,
        }
    }
    fs::copy(file, newest).map(|_| ())
}

/// The old versions without a gap, from the newest one.
pub(super) fn existing_versions(file: &Path, exists: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let versions = (1..).map_while(|number| version_path(file, number));
    versions.take_while(|path| exists(path)).collect()
}
