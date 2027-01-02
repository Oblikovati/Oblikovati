// SPDX-License-Identifier: GPL-2.0-only
//! Load the Parts that a Derived Part feature reads (#4308).
//!
//! A Part knows only the path of its source. The workspace has the files and the open documents.

use crate::{
    workspace::{Workspace, WorkspaceError},
    workspace_io::{codec_err, resolve_referenced_model_path},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use oblikovati_part::{PartCodec, PartDocument, PartFeatureSlice};
use oblikovati_storage::DocumentFiles;
use std::{collections::BTreeMap, path::Path};

/// Give `part` the source of each of its Derived Part features.
///
/// A source that does not load is not an error of the document: the feature reports it, and the
/// other features stay available.
pub(crate) fn attach_derived_sources<F: DocumentFiles>(
    part: &mut PartDocument,
    part_path: &Path,
    files: &mut F,
) {
    attach_chain(part, &[part_path], files);
}

/// `chain` has the files from the first part to `part`. A source in the chain derives from itself;
/// it stays without a source, and the feature reports that.
fn attach_chain<F: DocumentFiles>(part: &mut PartDocument, chain: &[&Path], files: &mut F) {
    let part_path = chain[chain.len() - 1];
    for source in part.derived_source_paths() {
        let path = resolve_referenced_model_path(&source, Some(part_path), part_path);
        if chain.contains(&path.as_path()) {
            continue;
        }
        if let Ok(loaded) = read_in_chain(&path, chain, files) {
            part.register_derived_source(source, &loaded);
        }
    }
}

fn read_in_chain<F: DocumentFiles>(
    path: &Path,
    chain: &[&Path],
    files: &mut F,
) -> Result<PartDocument, WorkspaceError> {
    let refusal = |cause| WorkspaceError::Io(format!("derive source {path:?}: {cause}"));
    let bytes = files.read(path).map_err(refusal)?;
    let mut part = PartCodec::load_opd(&bytes).map_err(codec_err)?;
    attach_chain(&mut part, &[chain, &[path]].concat(), files);
    Ok(part)
}

/// The path of a source as its feature names it, and the Part at that path.
pub(crate) type LoadedSource = (String, PartDocument);

impl<F: DocumentFiles> Workspace<F> {
    /// The Part that the panel of `command` derives from; other panels have no source.
    pub(crate) fn panel_source(
        &mut self,
        owner: DocumentId,
        command: &str,
        values: &BTreeMap<String, PanelValue>,
    ) -> Result<Option<LoadedSource>, WorkspaceError> {
        let Some(source) = PartFeatureSlice::derived_source_in_panel(command, values) else {
            return Ok(None);
        };
        let part = self.derive_source(owner, source)?;
        Ok(Some((source.to_owned(), part)))
    }

    /// The Part at `source`, as the document `owner` names it.
    ///
    /// An open document comes before its file, because the file does not have the last changes.
    pub(crate) fn derive_source(
        &mut self,
        owner: DocumentId,
        source: &str,
    ) -> Result<PartDocument, WorkspaceError> {
        let (from, path) = self.resolve_derive_path(owner, source)?;
        match self.open_part_at(&path) {
            Some((id, _)) if id == owner => Err(WorkspaceError::Invalid(format!(
                "derive source {source:?}: expected a Part other than the active document"
            ))),
            Some((_, part)) => Ok(part),
            None => read_in_chain(&path, &[&from], &mut self.files),
        }
    }

    fn resolve_derive_path(
        &mut self,
        owner: DocumentId,
        source: &str,
    ) -> Result<(std::path::PathBuf, std::path::PathBuf), WorkspaceError> {
        let from = self
            .state
            .require_document(owner)?
            .path()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let named = resolve_referenced_model_path(source, Some(&from), &from);
        let path = self.files.canonical_path(&named).map_err(|cause| {
            WorkspaceError::Io(format!(
                "derive source {source:?}: {cause}; expected a Part file"
            ))
        })?;
        Ok((from, path))
    }

    fn open_part_at(&self, path: &Path) -> Option<(DocumentId, PartDocument)> {
        let mut open = self.state.documents().iter();
        let (id, document) = open.find(|(_, document)| document.path() == Some(path))?;
        Some((*id, document.as_part()?.document().clone()))
    }
}
