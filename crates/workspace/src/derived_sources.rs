// SPDX-License-Identifier: GPL-2.0-only
//! Load the Parts that a Derived Part feature reads (#4308).
//!
//! A Part knows only the path of its source. The workspace has the files and the open documents.

use crate::{
    workspace::{Workspace, WorkspaceError},
    workspace_io::{codec_err, resolve_referenced_model_path},
};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{PartCodec, PartDocument};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

/// Give `part` the source of each of its Derived Part features.
///
/// A source that does not load is not an error of the document: the feature reports it, and the
/// other features stay available.
pub(crate) fn attach_derived_sources<F: DocumentFiles>(
    part: &mut PartDocument,
    part_path: &Path,
    files: &mut F,
) {
    for source in part.derived_source_paths() {
        let path = resolve_referenced_model_path(&source, Some(part_path), part_path);
        if let Ok(loaded) = read_part(&path, files) {
            part.register_derived_source(source, &loaded);
        }
    }
}

fn read_part<F: DocumentFiles>(path: &Path, files: &mut F) -> Result<PartDocument, WorkspaceError> {
    let refusal = |cause| WorkspaceError::Io(format!("derive source {path:?}: {cause}"));
    let bytes = files.read(path).map_err(refusal)?;
    PartCodec::load_opd(&bytes).map_err(codec_err)
}

impl<F: DocumentFiles> Workspace<F> {
    /// The Part at `source`, as the document `owner` names it.
    ///
    /// An open document comes before its file, because the file does not have the last changes.
    pub(crate) fn derive_source(
        &mut self,
        owner: DocumentId,
        source: &str,
    ) -> Result<PartDocument, WorkspaceError> {
        let owner_path = self
            .state
            .require_document(owner)?
            .path()
            .map(Path::to_path_buf);
        let from = owner_path.unwrap_or_default();
        let named = resolve_referenced_model_path(source, Some(&from), &from);
        let path = self.files.canonical_path(&named);
        let path = path.map_err(|cause| {
            WorkspaceError::Io(format!(
                "derive source {source:?}: {cause}; expected a Part file"
            ))
        })?;
        match self.open_part_at(&path) {
            Some((id, _)) if id == owner => Err(WorkspaceError::Invalid(format!(
                "derive source {source:?}: expected a Part other than the active document"
            ))),
            Some((_, part)) => Ok(part),
            None => read_part(&path, &mut self.files),
        }
    }

    fn open_part_at(&self, path: &Path) -> Option<(DocumentId, PartDocument)> {
        let mut open = self.state.documents().iter();
        let (id, document) = open.find(|(_, document)| document.path() == Some(path))?;
        Some((*id, document.as_part()?.document().clone()))
    }
}
