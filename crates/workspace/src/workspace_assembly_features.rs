// SPDX-License-Identifier: GPL-2.0-only
//! The features of an assembly that a panel adds (#4428).

use crate::{Workspace, WorkspaceError};
use oblikovati_api::wire::AddAssemblyExtrudeArgs;
use oblikovati_assembly::AssemblyCommandSlice;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// Extrude a profile of the assembly in front through its components, as one undo step. The
    /// request of the API has no direction; `reversed` goes against the normal of the sketch.
    /// Returns the identity of the feature.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.add_assembly_extrude(&Default::default(), true).is_err());
    /// ```
    pub fn add_assembly_extrude(
        &mut self,
        args: &AddAssemblyExtrudeArgs,
        reversed: bool,
    ) -> Result<u64, WorkspaceError> {
        let assembly = self.active_assembly().ok_or_else(|| {
            WorkspaceError::Invalid("extrude: expected an active assembly, got none".into())
        })?;
        let added = self.state.edit_assembly(assembly, "Extrude", |doc| {
            AssemblyCommandSlice::add_extrude(doc, args, reversed)
        });
        added.map(|(feature, _)| feature)
    }
}
