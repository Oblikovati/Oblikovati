// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation of the open components before an assembly reads their geometry.

use crate::{
    session::{DocumentSession, OpenDocument},
    types::WorkspaceError,
    workspace_state::WorkspaceState,
};
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_part::PartDocument;
use std::collections::BTreeSet;

impl WorkspaceState {
    /// Evaluate each open component. One without a result stays out of the registry, and a
    /// relationship on it is then refused or sick by name.
    pub(crate) fn evaluate_open_components(&mut self, consumer: DocumentId) {
        let mut visited = BTreeSet::from([consumer]);
        for source in self.direct_sources(consumer) {
            let _ = self.ensure_component_evaluated_rec(source, &mut visited);
        }
    }

    pub(crate) fn ensure_linked_parts_evaluated(
        &mut self,
        consumer: DocumentId,
    ) -> Result<(), WorkspaceError> {
        let mut visited = BTreeSet::from([consumer]);
        for src in self.direct_sources(consumer) {
            self.ensure_component_evaluated_rec(src, &mut visited)?;
        }
        Ok(())
    }

    pub(crate) fn ensure_component_evaluated(
        &mut self,
        id: DocumentId,
    ) -> Result<(), WorkspaceError> {
        let mut visited = BTreeSet::new();
        self.ensure_component_evaluated_rec(id, &mut visited)
    }

    fn ensure_component_evaluated_rec(
        &mut self,
        id: DocumentId,
        visited: &mut BTreeSet<DocumentId>,
    ) -> Result<(), WorkspaceError> {
        if !visited.insert(id) {
            return Ok(());
        }
        match self.documents.get(&id).map(OpenDocument::kind) {
            Some(DocumentKind::Part) => self.eval_part_if_old(id),
            Some(DocumentKind::Assembly) => self.eval_sub_assembly_if_missing(id, visited),
            _ => Ok(()),
        }
    }

    fn eval_part_if_old(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        if self.is_part_snapshot_current(id) {
            return Ok(());
        }
        self.evaluate_part(id).map(drop)
    }

    fn eval_sub_assembly_if_missing(
        &mut self,
        id: DocumentId,
        visited: &mut BTreeSet<DocumentId>,
    ) -> Result<(), WorkspaceError> {
        for src in self.direct_sources(id) {
            self.ensure_component_evaluated_rec(src, visited)?;
        }
        if self.dependencies.assembly_snapshot(id).is_none() {
            let _ = self.evaluate_assembly(id)?;
        }
        Ok(())
    }

    pub(crate) fn direct_sources(&self, consumer: DocumentId) -> Vec<DocumentId> {
        self.dependencies
            .edges()
            .into_iter()
            .filter(|e| e.consumer == consumer)
            .map(|e| e.source)
            .collect()
    }

    /// With the automatic update off, the assembly keeps the old shape of an edited part.
    fn is_part_snapshot_current(&self, id: DocumentId) -> bool {
        let Some(snapshot) = self.dependencies.part_snapshot(id) else {
            return false;
        };
        let session = self.documents.get(&id).and_then(OpenDocument::as_part);
        let is_same = |session: &DocumentSession<PartDocument>| {
            session.document().generation() == snapshot.generation()
        };
        !self.preferences.options.auto_recompute_downstream || session.is_none_or(is_same)
    }
}
