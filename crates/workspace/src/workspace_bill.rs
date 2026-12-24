// SPDX-License-Identifier: GPL-2.0-only
//! The bill of materials of an open assembly with the properties of its components (#4433).

use crate::{
    session::OpenDocument, types::WorkspaceError, workspace::Workspace,
    workspace_state::WorkspaceState,
};
use oblikovati_assembly::{AssemblyCommandSlice, AssemblySources};
use oblikovati_command_core::{BillChange, BillComponent, BillTable, BillView};
use oblikovati_foundation::{DESIGN_TRACKING, DocumentId, USER_DEFINED};
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

/// The columns that come from a design tracking property, and the name of that property.
const TRACKED: [(&str, &str); 4] = [
    ("Part Number", "Part Number"),
    ("Stock Number", "Stock Number"),
    ("Description", "Description"),
    ("REV", "Revision Number"),
];

impl<F: DocumentFiles> Workspace<F> {
    /// One view of the bill of materials of an open assembly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::BillView;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.bill_table(id, BillView::ModelData).is_err(), "no assembly is open");
    /// ```
    pub fn bill_table(
        &self,
        assembly: DocumentId,
        view: BillView,
    ) -> Result<BillTable, WorkspaceError> {
        let document = self.state.require_assembly(assembly)?.document();
        Ok(document.bill_table(&self.state.bill_components(assembly), view))
    }

    /// Change the bill of materials as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.change_bill(id, "Sort", &[]).is_err(), "no assembly is open");
    /// ```
    pub fn change_bill(
        &mut self,
        assembly: DocumentId,
        label: &str,
        changes: &[BillChange],
    ) -> Result<(), WorkspaceError> {
        let components = self.state.bill_components(assembly);
        let edited = self.edit_assembly(assembly, label, |doc| {
            let mut changes = changes.iter();
            changes.try_for_each(|change| doc.change_bill(&components, change))
        });
        edited.map(drop)
    }

    /// Another value after each change of the assembly or of one of its components.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.bill_revision(id).is_empty(), "no assembly is open");
    /// ```
    pub fn bill_revision(&self, assembly: DocumentId) -> Vec<(u64, u64)> {
        self.state.generations_below(assembly)
    }
}

impl WorkspaceState {
    /// Answer a wire request that reads the bill of materials. It needs the properties and not the
    /// geometry, thus no component is evaluated.
    pub(crate) fn bill_reply(
        &self,
        assembly: DocumentId,
        method: &str,
        request: &str,
    ) -> Result<String, WorkspaceError> {
        let document = self.require_assembly(assembly)?.document();
        let sources = AssemblySources {
            bill: Some(self.bill_components(assembly)),
            ..AssemblySources::default()
        };
        let send = AssemblyCommandSlice::dispatch_query_with_sources;
        Ok(send(document, &sources, method, request)?)
    }

    /// The components of an assembly, and those of each subassembly below them.
    pub(crate) fn bill_components(&self, assembly: DocumentId) -> Vec<BillComponent> {
        self.bill_level(assembly, &mut Vec::new())
    }

    /// The list of owners ends a cycle that a file from another program can have.
    fn bill_level(&self, assembly: DocumentId, owners: &mut Vec<DocumentId>) -> Vec<BillComponent> {
        let document = self.document(assembly).and_then(OpenDocument::as_assembly);
        let Some(document) = document else {
            return Vec::new();
        };
        owners.push(assembly);
        let components = document.document().bill_components(|placed| {
            let source = self.dependencies.source_of(assembly, &placed.component);
            let source = source.and_then(|id| self.document(id));
            let Some(source) = source else {
                return Default::default();
            };
            let is_open = source.as_assembly().is_some() && !owners.contains(&source.id());
            let children = is_open.then(|| self.bill_level(source.id(), owners));
            (bill_texts(source), children)
        });
        let _ = owners.pop();
        components
    }
}

/// The text of each column, and of each property that the user made.
fn bill_texts(document: &OpenDocument) -> BTreeMap<String, String> {
    let properties = &document.metadata().properties;
    let own = properties.set(USER_DEFINED).into_iter();
    let own = own.flat_map(|set| set.properties());
    let mut texts: BTreeMap<_, _> = own.map(|it| (it.name.clone(), it.text())).collect();
    for (column, name) in TRACKED {
        let text = properties.get(DESIGN_TRACKING, name).map(|it| it.text());
        let _ = texts.insert(column.to_owned(), text.unwrap_or_default());
    }
    let number = texts.entry("Part Number".to_owned()).or_default();
    if number.is_empty() {
        *number = file_name(document);
    }
    texts
}

/// The usual part number is the name of the file.
fn file_name(document: &OpenDocument) -> String {
    let stem = document.path().and_then(|path| path.file_stem());
    let stem = stem.map(|stem| stem.to_string_lossy().into_owned());
    stem.unwrap_or_else(|| document.display_name().to_owned())
}
