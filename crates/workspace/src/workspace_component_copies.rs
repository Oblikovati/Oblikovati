// SPDX-License-Identifier: GPL-2.0-only
//! The files and the places of the components that Copy Components and Mirror Components make
//! (#4433).

use crate::{
    host::opposite_hand::{derive_mirror, source_part},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_assembly_resolve::{open_component_path, resolve_open_component_id},
};
use oblikovati_api::types::NewFileMetadata;
use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
use oblikovati_foundation::{DocumentId, DocumentKind, DomainError, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::path::{Path, PathBuf};

const CONTEXT: &str = "component copy";

impl<F: DocumentFiles> Workspace<F> {
    /// Write a copy of an open document to a new file with this display name.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let mut guids = oblikovati_foundation::SystemGuidSource;
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let target = (std::path::Path::new("/a/Bolt_CPY.opd"), "Bolt_CPY");
    /// assert!(ws.copy_document_file(missing, target, "1.0", &mut guids).is_err());
    /// ```
    pub fn copy_document_file(
        &mut self,
        source: DocumentId,
        (path, name): (&Path, &str),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<(), WorkspaceError> {
        self.require_new_file(path)?;
        let metadata = NewFileMetadata {
            display_name: name.into(),
            ..NewFileMetadata::default()
        };
        let written = self.save_document_copy(source, (path, &metadata), version, guids);
        written.map(drop)
    }

    /// Write a new part file with the opposite hand of the part of `occurrence`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let mut guids = oblikovati_foundation::SystemGuidSource;
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let target = (std::path::Path::new("/a/Bolt_MIR.opd"), "Bolt_MIR");
    /// assert!(ws.mirror_component_file((missing, 1), target, "1.0", &mut guids).is_err());
    /// ```
    pub fn mirror_component_file(
        &mut self,
        (assembly, occurrence): (DocumentId, u64),
        (path, name): (&Path, &str),
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<(), WorkspaceError> {
        self.require_new_file(path)?;
        let (_, source) = source_part(self, assembly, occurrence).map_err(refused)?;
        let part = self.create_document(DocumentKind::Part, name.to_owned(), version, guids)?;
        let written = derive_mirror(self, &source).map_err(refused);
        let written =
            written.and_then(|()| self.save_document_as(part, path, version, guids).map(drop));
        if written.is_err() {
            let _ = self.close_document(part, true)?;
            self.set_active_document(assembly)?;
            return written;
        }
        self.state.send_to_background(part, assembly)
    }

    /// Copy components in one undo step. Each copy has its source, its new component file or
    /// `None` for the same component, and its name without a number.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let same = [(1, None, "Bolt".to_owned())];
    /// assert!(ws.place_component_copies(missing, &same, [0.0; 3], (true, false)).is_err());
    /// ```
    pub fn place_component_copies(
        &mut self,
        assembly: DocumentId,
        copies: &[(u64, Option<PathBuf>, String)],
        shift: [f64; 3],
        (with_relationships, grounded): (bool, bool),
    ) -> Result<Vec<u64>, WorkspaceError> {
        let copies = self.copy_references(assembly, copies)?;
        let edited = self.edit_assembly(assembly, "Copy Components", |doc| {
            let placed =
                AssemblyCommandSlice::place_copies(doc, &copies, shift, with_relationships)?;
            ground(doc, placed, grounded)
        });
        edited.map(|(placed, _)| placed)
    }

    /// Mirror components in one undo step; the copies are as in
    /// [`Self::place_component_copies`], and the plane has an origin and a normal.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let same = [(1, None, "Bolt".to_owned())];
    /// let plane = [[0.0; 3], [1.0, 0.0, 0.0]];
    /// assert!(ws.place_component_mirrors(missing, &same, plane, (true, false)).is_err());
    /// ```
    pub fn place_component_mirrors(
        &mut self,
        assembly: DocumentId,
        copies: &[(u64, Option<PathBuf>, String)],
        plane: [[f64; 3]; 2],
        (with_relationships, grounded): (bool, bool),
    ) -> Result<Vec<u64>, WorkspaceError> {
        let copies = self.copy_references(assembly, copies)?;
        let edited = self.edit_assembly(assembly, "Mirror Components", |doc| {
            let placed =
                AssemblyCommandSlice::place_mirror_images(doc, &copies, plane, with_relationships)?;
            ground(doc, placed, grounded)
        });
        edited.map(|(placed, _)| placed)
    }

    /// Remove the components of an assembly that are not in `kept`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.keep_only_components(missing, &[1]).is_err());
    /// ```
    pub fn keep_only_components(
        &mut self,
        assembly: DocumentId,
        kept: &[u64],
    ) -> Result<(), WorkspaceError> {
        let edited = self.edit_assembly(assembly, "Keep Copied Components", |doc| {
            AssemblyCommandSlice::keep_only(doc, kept)
        });
        edited.map(drop)
    }

    /// The names of the relationships that connect two of these components of an assembly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.relationships_between(missing, &[1, 2]).is_err());
    /// ```
    pub fn relationships_between(
        &self,
        assembly: DocumentId,
        components: &[u64],
    ) -> Result<Vec<String>, WorkspaceError> {
        let placed = self.placed_in(assembly)?;
        Ok(AssemblyCommandSlice::relationships_inside(
            placed, components,
        ))
    }

    /// The components of an open assembly, in the order of the browser.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// let missing = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.component_ids(missing).is_err());
    /// ```
    pub fn component_ids(&self, assembly: DocumentId) -> Result<Vec<u64>, WorkspaceError> {
        let rows = self.placed_in(assembly)?.occurrences().iter();
        Ok(rows.map(|row| row.session_id).collect())
    }

    fn placed_in(&self, assembly: DocumentId) -> Result<&AssemblyDocument, WorkspaceError> {
        let session = self.state.require_document(assembly)?.as_assembly();
        let session = session.ok_or_else(|| {
            let expected = "expected an assembly";
            WorkspaceError::Invalid(format!("{CONTEXT}: document {assembly}: {expected}"))
        })?;
        Ok(session.document())
    }

    fn require_new_file(&mut self, path: &Path) -> Result<(), WorkspaceError> {
        if !self.has_file(path)? {
            return Ok(());
        }
        let path = path.display();
        Err(WorkspaceError::Invalid(format!(
            "{CONTEXT}: {path}: expected a new file name, but this file exists"
        )))
    }

    fn copy_references(
        &mut self,
        assembly: DocumentId,
        copies: &[(u64, Option<PathBuf>, String)],
    ) -> Result<Vec<(u64, Option<String>, String)>, WorkspaceError> {
        let mut found = Vec::with_capacity(copies.len());
        for (source, file, name) in copies {
            let file = file.as_deref();
            let file = file
                .map(|file| self.file_reference(assembly, file))
                .transpose()?;
            found.push((*source, file, name.clone()));
        }
        Ok(found)
    }

    fn file_reference(
        &mut self,
        assembly: DocumentId,
        file: &Path,
    ) -> Result<String, WorkspaceError> {
        let id = open_component_path(self, assembly, &file.to_string_lossy(), CONTEXT)?;
        resolve_open_component_id(self, assembly, id.raw(), CONTEXT).map(|found| found.reference)
    }
}

fn ground(
    doc: &mut AssemblyDocument,
    placed: Vec<u64>,
    grounded: bool,
) -> Result<Vec<u64>, DomainError> {
    for id in &placed {
        doc.set_occurrence_grounded(*id, grounded)?;
    }
    Ok(placed)
}

fn refused(cause: oblikovati_api::Error) -> WorkspaceError {
    WorkspaceError::Invalid(cause.0)
}
