// SPDX-License-Identifier: GPL-2.0-only
//! The component patterns of an assembly for their window and for the browser (#4433).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_api::types::Matrix;
use oblikovati_assembly::{AssemblyCommandSlice, PatternLayout, PatternRecord};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// The component patterns of the assembly in front.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.pattern_records().is_empty());
    /// ```
    pub fn pattern_records(&self) -> Vec<PatternRecord> {
        let session = self.active_document().and_then(|it| it.as_assembly());
        session.map_or_else(Vec::new, |it| it.document().pattern_records())
    }

    /// Where a pattern of the components `seeds` puts the copies of each one; nothing changes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, PatternLayout, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let layout = PatternLayout::Rectangular {
    ///     along: [None, None], reversed: [false; 2], counts: [2, 1], spacings: [1.0; 2],
    /// };
    /// assert!(ws.pattern_places(id, &[1], &layout).is_err(), "no assembly is open");
    /// ```
    pub fn pattern_places(
        &mut self,
        assembly: DocumentId,
        seeds: &[u64],
        layout: &PatternLayout,
    ) -> Result<Vec<Vec<Matrix>>, WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let session = self.state.require_assembly(assembly)?;
        let places =
            AssemblyCommandSlice::pattern_places(session.document(), &sources, seeds, layout);
        Ok(places?)
    }

    /// The pattern feature that made or repeats the face `entity` of a component: its number and
    /// its name (#4378).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.part_pattern_at(id, 1, "0a").is_err(), "no assembly is open");
    /// ```
    pub fn part_pattern_at(
        &mut self,
        assembly: DocumentId,
        component: u64,
        entity: &str,
    ) -> Result<(u64, String), WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let doc = self.state.require_assembly(assembly)?.document();
        let found = AssemblyCommandSlice::part_pattern_at(doc, &sources, component, entity);
        Ok(found?)
    }

    /// The name of a pattern feature (component, number of the feature).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.part_pattern_name(id, (1, 7)).is_err(), "no assembly is open");
    /// ```
    pub fn part_pattern_name(
        &mut self,
        assembly: DocumentId,
        followed: (u64, u64),
    ) -> Result<String, WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let doc = self.state.require_assembly(assembly)?.document();
        Ok(AssemblyCommandSlice::part_pattern_name(
            doc, &sources, followed,
        )?)
    }

    /// Make a pattern of the components `seeds` as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, PatternLayout, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let layout = PatternLayout::Rectangular {
    ///     along: [None, None], reversed: [false; 2], counts: [2, 1], spacings: [1.0; 2],
    /// };
    /// assert!(ws.add_pattern(id, &[1], &layout).is_err(), "no assembly is open");
    /// ```
    pub fn add_pattern(
        &mut self,
        assembly: DocumentId,
        seeds: &[u64],
        layout: &PatternLayout,
    ) -> Result<u64, WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let edited = self.edit_assembly(assembly, "Pattern Component", |doc| {
            AssemblyCommandSlice::add_pattern(doc, &sources, seeds, layout)
        });
        edited.map(|(id, _)| id)
    }

    /// Give a pattern another layout as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, PatternLayout, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let layout = PatternLayout::Rectangular {
    ///     along: [None, None], reversed: [false; 2], counts: [2, 1], spacings: [1.0; 2],
    /// };
    /// assert!(ws.edit_pattern(id, 1, &layout).is_err(), "no assembly is open");
    /// ```
    pub fn edit_pattern(
        &mut self,
        assembly: DocumentId,
        pattern: u64,
        layout: &PatternLayout,
    ) -> Result<(), WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let edited = self.edit_assembly(assembly, "Edit Component Pattern", |doc| {
            AssemblyCommandSlice::edit_pattern(doc, &sources, pattern, layout)
        });
        edited.map(drop)
    }

    /// Let the user move the component of an element, or give it back to its pattern.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.free_pattern_element(id, (1, 1), true).is_err(), "no assembly is open");
    /// ```
    pub fn free_pattern_element(
        &mut self,
        assembly: DocumentId,
        element: (u64, usize),
        independent: bool,
    ) -> Result<(), WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let edited = self.edit_assembly(assembly, "Independent", |doc| {
            AssemblyCommandSlice::free_element(doc, &sources, element, independent)
        });
        edited.map(drop)
    }
}
