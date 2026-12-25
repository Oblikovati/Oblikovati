// SPDX-License-Identifier: GPL-2.0-only
//! The evaluated components that the relationships of an assembly need (#4380).

use crate::{session::OpenDocument, types::WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_assembly::{AssemblyCommandSlice, AssemblySources};
use oblikovati_foundation::DocumentId;
use std::collections::BTreeMap;

impl WorkspaceState {
    /// Collect what an assembly request can read from the other open documents.
    pub(crate) fn assembly_sources(&mut self, id: DocumentId) -> AssemblySources {
        self.evaluate_open_components(id);
        AssemblySources {
            document: id.raw(),
            revisions: self.assembly_revisions(),
            components: self.dependencies.build_component_registry(id),
            bill: None,
        }
    }

    fn assembly_revisions(&self) -> BTreeMap<u64, String> {
        let open = self.documents.iter().filter_map(|(id, document)| {
            let session = document.as_assembly()?;
            Some((id.raw(), format!("rev-{}", session.document().generation())))
        });
        open.collect()
    }

    /// Solve the relationships on the present components, for example after a part changed, and give
    /// the followers of part patterns their elements. This is a derived result, thus it makes no
    /// undo step.
    pub(crate) fn settle_assembly(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        let session = self.require_assembly(id)?;
        let document = session.document();
        if !document.has_live_relationships() && !document.follows_part_patterns() {
            return Ok(());
        }
        let sources = AssemblySources {
            document: id.raw(),
            revisions: BTreeMap::new(),
            components: self.dependencies.build_component_registry(id),
            bill: None,
        };
        let Some(OpenDocument::Assembly(session)) = self.documents.get_mut(&id) else {
            return Ok(());
        };
        let mut outcome = Ok(());
        session.sync_derived_in_place(|doc| {
            outcome = AssemblyCommandSlice::solve_relationships(doc, &sources);
        });
        outcome.map_err(Into::into)
    }
}
