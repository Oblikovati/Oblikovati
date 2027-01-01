// SPDX-License-Identifier: GPL-2.0-only
//! Save a document under the next version name: `hood_v01` gives `hood_v02` (#4405).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_api::types::NewFileMetadata;
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::{
    ffi::OsStr,
    io,
    path::{Path, PathBuf},
};

/// Add one to the last group of digits, and keep its leading zeros. A name without digits gets
/// `_001`. The digits can be more than an integer type holds, thus they stay text.
fn next_version_name(name: &str) -> String {
    let Some(end) = name.rfind(|c: char| c.is_ascii_digit()).map(|at| at + 1) else {
        return format!("{name}_001");
    };
    let is_other = |c: char| !c.is_ascii_digit();
    let start = name[..end].rfind(is_other).map_or(0, |at| {
        at + name[at..].chars().next().map_or(1, char::len_utf8)
    });
    format!(
        "{}{}{}",
        &name[..start],
        plus_one(&name[start..end]),
        &name[end..]
    )
}

fn plus_one(digits: &str) -> String {
    let kept = digits.trim_end_matches('9');
    let zeros = "0".repeat(digits.len() - kept.len());
    let Some(last) = kept.bytes().last() else {
        return format!("1{zeros}");
    };
    let head = &kept[..kept.len() - 1];
    format!("{head}{}{zeros}", char::from(last + 1))
}

pub(crate) fn file_error(path: &Path) -> impl FnOnce(io::Error) -> WorkspaceError + '_ {
    move |cause| WorkspaceError::Io(format!("{}: {cause}", path.display()))
}

impl<F: DocumentFiles> Workspace<F> {
    /// Write a copy of the document under the next free version name, and return its path. The
    /// open document stays on its own file, thus that file does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentId, SystemGuidSource};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let closed = DocumentId::new(7).unwrap();
    /// assert!(ws.save_next_version(closed, "0.171.0", &mut SystemGuidSource).is_err());
    /// ```
    pub fn save_next_version(
        &mut self,
        id: DocumentId,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<PathBuf, WorkspaceError> {
        let path = self.state.require_document(id)?.path().map(Path::to_owned);
        let no_path = || WorkspaceError::Invalid("save version: document has no path yet".into());
        let target = self.next_free_version(&path.ok_or_else(no_path)?)?;
        let metadata = NewFileMetadata::default();
        self.save_document_copy(id, (&target, &metadata), version, guids)?;
        Ok(target)
    }

    fn next_free_version(&mut self, path: &Path) -> Result<PathBuf, WorkspaceError> {
        let folder = path.parent().unwrap_or(Path::new(""));
        let taken = self.files.files_in(folder).map_err(file_error(folder))?;
        let ending = path.extension().and_then(OsStr::to_str).unwrap_or_default();
        let mut name = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        loop {
            name = next_version_name(&name);
            let next = folder.join(format!("{name}.{ending}"));
            if !taken.contains(&next) {
                return Ok(next);
            }
        }
    }
}

#[cfg(test)]
#[path = "numbered_saves_tests.rs"]
mod tests;
