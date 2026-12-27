// SPDX-License-Identifier: GPL-2.0-only
//! The Save options: the changed documents that a document uses, and the old versions (#4394).

use crate::{Workspace, WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::{collections::BTreeSet, path::Path};

impl WorkspaceState {
    /// All documents that `user` uses; each one comes after the documents that it uses itself.
    fn used_documents(&self, user: DocumentId) -> Vec<DocumentId> {
        let mut ordered = Vec::new();
        self.collect_used(user, &mut BTreeSet::from([user]), &mut ordered);
        ordered
    }

    fn collect_used(
        &self,
        user: DocumentId,
        visited: &mut BTreeSet<DocumentId>,
        ordered: &mut Vec<DocumentId>,
    ) {
        let edges = self.dependencies.edges().into_iter();
        let linked = edges.filter(|edge| edge.consumer == user);
        let mut direct = self.linked_sources(user);
        direct.extend(linked.map(|edge| edge.source));
        for source in direct {
            if visited.insert(source) {
                self.collect_used(source, visited, ordered);
                ordered.push(source);
            }
        }
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// Save the changed documents that `id` uses, before `id` itself. A document without a file
    /// stays as it is, because it has no name yet.
    pub(crate) fn save_changed_sources(
        &mut self,
        id: DocumentId,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<(), WorkspaceError> {
        if !self.state.shell.save_options.save_dependents {
            return Ok(());
        }
        for source in self.state.used_documents(id) {
            let Some(path) = self.dirty_source_path(source) else {
                continue;
            };
            self.save_document_as(source, &path, version, guids)
                .map_err(|cause| {
                    WorkspaceError::Io(format!("save the used document {path:?}: {cause}"))
                })?;
        }
        Ok(())
    }

    fn dirty_source_path(&self, source: DocumentId) -> Option<std::path::PathBuf> {
        let doc = self.state.document(source).filter(|d| d.is_dirty())?;
        doc.path().map(Path::to_path_buf)
    }

    /// The save must not start when the old file cannot be kept.
    pub(crate) fn keep_old_version(&mut self, destination: &Path) -> Result<(), WorkspaceError> {
        let count = self.state.shell.save_options.old_versions_to_keep;
        let count = usize::try_from(count).unwrap_or_default();
        self.files
            .keep_old_version(destination, count)
            .map_err(|cause| {
                WorkspaceError::Io(format!("keep the old version of {destination:?}: {cause}"))
            })
    }
}
