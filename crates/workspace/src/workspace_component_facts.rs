// SPDX-License-Identifier: GPL-2.0-only
//! What the menu and the Properties window of a component show (#4433).

use crate::{
    TemplateMaterial, host, session::OpenDocument, types::WorkspaceError, workspace::Workspace,
};
use oblikovati_api::wire::MassPropertiesResult;
use oblikovati_assembly::{default_bom_structure, is_bom_structure_overridden};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;

impl<F: DocumentFiles> Workspace<F> {
    /// The default structure and the own structure of each component of the assembly in front, for
    /// the bill of materials. The second text is empty for a component without its own structure.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).component_structures().is_empty());
    /// ```
    pub fn component_structures(&self) -> Vec<[String; 2]> {
        let front = self.state.active_document();
        let assembly = front.and_then(OpenDocument::as_assembly);
        let placed = assembly.map(|assembly| assembly.document().occurrences());
        let rows = placed.unwrap_or_default().iter();
        rows.map(|row| {
            let own = is_bom_structure_overridden(row).then(|| row.bom_structure.trim());
            [
                default_bom_structure(row),
                own.unwrap_or_default().to_owned(),
            ]
        })
        .collect()
    }

    /// The active model state and the file of the document of each component of the assembly in
    /// front. The first state has its name in brackets. The state is empty for a component without
    /// a loaded document, and the file is empty for a document that has no file.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).component_documents().is_empty());
    /// ```
    pub fn component_documents(&self) -> Vec<[String; 2]> {
        let front = self.state.active_document();
        let assembly = front.and_then(OpenDocument::as_assembly);
        let placed = assembly.map(|assembly| assembly.document().occurrences());
        let rows = placed.unwrap_or_default().iter();
        rows.map(|row| {
            let document = self.document_of_component(row.session_id).ok().flatten();
            let document = document.and_then(|id| self.state.document(id));
            document.map(state_and_file).unwrap_or_default()
        })
        .collect()
    }

    /// What stops the correct picture of each component of the assembly in front: a file that is
    /// not loaded, or an appearance that no library has. The text is empty for a healthy one.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).component_problems().is_empty());
    /// ```
    pub fn component_problems(&self) -> Vec<String> {
        let front = self.state.active_document();
        let Some((id, assembly)) = front.and_then(|it| Some((it.id(), it.as_assembly()?))) else {
            return Vec::new();
        };
        let placed = assembly.document();
        let evaluated = self.state.dependencies().assembly_snapshot(id);
        let missing = evaluated.map_or(&[][..], |it| it.unresolved_components());
        placed
            .occurrences()
            .iter()
            .map(|row| self.component_problem(placed, missing, row.session_id))
            .collect()
    }

    fn component_problem(
        &self,
        placed: &oblikovati_assembly::AssemblyDocument,
        missing: &[(Vec<u64>, String)],
        component: u64,
    ) -> String {
        if let Some((_, text)) = missing.iter().find(|(path, _)| path[0] == component) {
            return format!("Unresolved: {text}");
        }
        let refused = placed
            .shown_appearance(component)
            .and_then(|id| self.state.appearance_for(placed, id).err());
        refused.map_or_else(String::new, |cause| format!("Default color: {cause}"))
    }

    /// The open document of a component of the assembly in front; `None` for a virtual component.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).document_of_component(1).is_err());
    /// ```
    pub fn document_of_component(
        &self,
        occurrence: u64,
    ) -> Result<Option<DocumentId>, WorkspaceError> {
        let assembly = self.front_assembly_id()?;
        let row = self.require_assembly_occurrence(assembly, occurrence)?;
        if row.virtual_ {
            return Ok(None);
        }
        self.state
            .dependencies
            .source_of(assembly, &row.component)
            .map(Some)
            .ok_or_else(|| {
                WorkspaceError::NotFound(format!(
                    "component {:?} of {:?}: expected a loaded document",
                    row.name, row.component
                ))
            })
    }

    fn require_assembly_occurrence(
        &self,
        assembly: DocumentId,
        occurrence: u64,
    ) -> Result<&oblikovati_assembly::AssemblyOccurrenceRecipe, WorkspaceError> {
        let placed = self.state.require_assembly(assembly)?.document();
        placed
            .occurrences()
            .iter()
            .find(|row| row.session_id == occurrence)
            .ok_or_else(|| {
                WorkspaceError::NotFound(format!(
                    "component {occurrence}: expected a component of assembly {}",
                    assembly.raw()
                ))
            })
    }

    fn front_assembly_id(&self) -> Result<DocumentId, WorkspaceError> {
        self.state
            .active_document()
            .filter(|doc| doc.as_assembly().is_some())
            .map(OpenDocument::id)
            .ok_or_else(|| {
                WorkspaceError::NotFound("component document: expected an assembly in front".into())
            })
    }

    /// The appearance that a component has in place of the one of its material.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// assert!(oblikovati_workspace::Workspace::new(files).component_appearance(1).is_none());
    /// ```
    pub fn component_appearance(&self, occurrence: u64) -> Option<String> {
        let assembly = self.state.active_document()?.as_assembly()?.document();
        let own = assembly.occurrence_asset_override(occurrence)?;
        own.appearance_id.clone()
    }

    /// Mass, area, and volume of an open part or assembly. A document without a body has zeros.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// let id = oblikovati_foundation::DocumentId::new(9).unwrap();
    /// assert!(oblikovati_workspace::Workspace::new(files).document_mass(id).is_err());
    /// ```
    pub fn document_mass(
        &mut self,
        id: DocumentId,
    ) -> Result<MassPropertiesResult, WorkspaceError> {
        let mass = host::document_mass(&mut self.state, id);
        mass.map_err(|cause| WorkspaceError::Domain(cause.0))
    }

    /// The material of an open part; `None` for a document that is not a part.
    ///
    /// # Example
    /// ```
    /// let files = oblikovati_workspace::MemoryDocumentFiles::default();
    /// let id = oblikovati_foundation::DocumentId::new(9).unwrap();
    /// assert!(oblikovati_workspace::Workspace::new(files).document_material(id).is_none());
    /// ```
    pub fn document_material(&self, id: DocumentId) -> Option<TemplateMaterial> {
        let part = self.state.document(id)?.as_part()?;
        Some(self.template_material(part.document().assets()))
    }
}

fn state_and_file(document: &OpenDocument) -> [String; 2] {
    let file = document.path().map(|path| path.to_string_lossy());
    [
        active_model_state(document),
        file.unwrap_or_default().into_owned(),
    ]
}

/// An assembly has only its first state.
fn active_model_state(document: &OpenDocument) -> String {
    let states = document
        .as_part()
        .map(|part| part.document().model_states());
    let first = states.and_then(|states| states.list().first());
    match states.and_then(|states| states.active()) {
        Some(active) if first.is_some_and(|first| first.id != active.id) => active.name.clone(),
        _ => "[Primary]".to_owned(),
    }
}
