// SPDX-License-Identifier: GPL-2.0-only
//! Linked parameters: a table of a document that reads parameters of another open document (#4424).

use crate::{
    linked_documents::linkable_parameters, session::OpenDocument, types::WorkspaceError,
    workspace::Workspace, workspace_parameters::edit_sheet, workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DocumentId, Quantity};
use oblikovati_parameters::{DerivedTable, DerivedTableHealth, ParameterSheet};
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

/// An open document whose parameters the active document can link.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParameterLinkSource {
    pub document: u64,
    /// The name that a linked table stores: the path, or the title of a document without a file.
    pub reference: String,
    pub display_name: String,
    /// The identity and the name of each numeric user parameter.
    pub parameters: Vec<(u64, String)>,
}

impl ParameterLinkSource {
    /// The names of the parameters with these identities.
    ///
    /// # Example
    /// `source.names_of(&[7])?` is `["Width"]` when the parameter 7 has the name Width.
    pub fn names_of(&self, linked: &[u64]) -> Result<Vec<String>, String> {
        let name = |id: &u64| {
            let found = self.parameters.iter().find(|(known, _)| known == id);
            found.map(|(_, name)| name.clone()).ok_or_else(|| {
                format!(
                    "linked parameter {id}: expected a numeric user parameter of {}",
                    self.display_name
                )
            })
        };
        linked.iter().map(name).collect()
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The linked parameter tables of the active document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.linked_parameter_tables().unwrap().is_empty());
    /// ```
    pub fn linked_parameter_tables(&self) -> Result<Vec<DerivedParameterTableInfo>, String> {
        self.state.derived_table_infos().map_err(|cause| cause.0)
    }

    /// The other open documents that have numeric user parameters.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.parameter_link_sources().is_empty());
    /// ```
    pub fn parameter_link_sources(&self) -> Vec<ParameterLinkSource> {
        let active = self.state.active_document_id();
        let open = self.state.documents().iter();
        let others = open.filter(|(id, _)| Some(**id) != active);
        others
            .filter_map(|(id, document)| link_source(*id, document))
            .collect()
    }
}

fn link_source(id: DocumentId, document: &OpenDocument) -> Option<ParameterLinkSource> {
    let parameters = linkable_parameters(document.parameters()?);
    let parameters: Vec<_> = parameters
        .map(|(id, state)| (id, state.name.clone()))
        .collect();
    (!parameters.is_empty()).then(|| ParameterLinkSource {
        document: id.raw(),
        reference: link_name(document),
        display_name: document.display_name().to_owned(),
        parameters,
    })
}

pub(crate) fn link_name(document: &OpenDocument) -> String {
    let path = document
        .path()
        .map(|path| path.to_string_lossy().into_owned());
    path.unwrap_or_else(|| document.display_name().to_owned())
}

impl WorkspaceState {
    pub(crate) fn derived_table_infos(&self) -> Result<Vec<DerivedParameterTableInfo>, Error> {
        let Some((owner, sheet)) = self.active_sheet() else {
            return Ok(Vec::new());
        };
        let tables = sheet.derived_tables().iter();
        tables
            .map(|table| self.table_info(owner, sheet, table))
            .collect()
    }

    fn active_sheet(&self) -> Option<(DocumentId, &ParameterSheet)> {
        let owner = self.active_document_id()?;
        Some((owner, self.document(owner)?.parameters()?))
    }

    pub(crate) fn derived_table_info(&self, id: i64) -> Result<DerivedParameterTableInfo, Error> {
        let found = self.active_sheet().and_then(|(owner, sheet)| {
            let table = sheet.derived_table(id)?;
            Some(self.table_info(owner, sheet, table))
        });
        found.unwrap_or_else(|| Err(unknown_table(id)))
    }

    fn table_info(
        &self,
        owner: DocumentId,
        sheet: &ParameterSheet,
        table: &DerivedTable<u64>,
    ) -> Result<DerivedParameterTableInfo, Error> {
        let source = self.link_source(owner, &table.source_document);
        let references = sheet
            .derived_references(table.id)
            .map_err(|cause| Error(cause.to_string()))?;
        let available = source.map(|source| self.linkable_names(source));
        Ok(build_table_info(
            table,
            source.is_some(),
            available,
            references,
        ))
    }

    /// The names in the order of the source document.
    fn linkable_names(&self, source: DocumentId) -> Vec<String> {
        let sheet = self.document(source).and_then(OpenDocument::parameters);
        let states = sheet.into_iter().flat_map(linkable_parameters);
        states.map(|(_, state)| state.name.clone()).collect()
    }

    /// Link parameters of another open document into the active document, as one undo step.
    pub(crate) fn add_derived_table(
        &mut self,
        args: DerivedParameterTableAddArgs,
    ) -> Result<DerivedParameterTableInfo, Error> {
        let name = args.source_document;
        let linked = args.linked.unwrap_or_default();
        let (source, values) = self.source_values(&name)?;
        let table = self.edit_active_parameters("Derive Parameters", |sheet, last_id| {
            let used = sheet.derived_tables().iter().map(|table| table.id).max();
            let table = used.unwrap_or(0) + 1;
            let new_ids = new_link_ids(&linked, |_| false, last_id);
            let added = sheet.add_derived_table(table, &name, &linked, &values, &new_ids);
            added
                .map(|()| table)
                .map_err(|cause| Error(cause.to_string()))
        })?;
        self.export_linked(source, &linked)?;
        self.derived_table_info(table)
    }

    /// Replace the set of linked parameters of one table, as one undo step.
    pub(crate) fn set_derived_table_linked(
        &mut self,
        args: DerivedParameterTableSetLinkedArgs,
    ) -> Result<DerivedParameterTableInfo, Error> {
        let linked = args.linked.unwrap_or_default();
        let name = self.derived_table_info(args.id)?.source_document;
        let (source, values) = self.source_values(&name)?;
        self.edit_active_parameters("Edit Derived Parameters", |sheet, last_id| {
            let is_made =
                |name: &str| matches!(sheet.derived_parameter_id(args.id, name), Ok(Some(_)));
            let new_ids = new_link_ids(&linked, is_made, last_id);
            let changed = sheet.set_derived_table_linked(args.id, &linked, &values, &new_ids);
            changed.map_err(|cause| Error(cause.to_string()))
        })?;
        self.export_linked(source, &linked)?;
        self.derived_table_info(args.id)
    }

    fn source_values(&self, name: &str) -> Result<(DocumentId, BTreeMap<String, Quantity>), Error> {
        let owner = self.active_document_id();
        let source = owner.and_then(|owner| self.link_source(owner, name));
        let source = source.filter(|id| {
            let document = self.document(*id);
            document.is_some_and(|document| document.parameters().is_some())
        });
        let source = source.ok_or_else(|| {
            Error(format!(
                "derived parameter table source {name:?}: expected another open document that owns parameters"
            ))
        })?;
        if owner.is_some_and(|owner| self.all_linked_sources(source).contains(&owner)) {
            return Err(Error(format!(
                "derived parameter table source {name:?}: expected a document that does not read this one"
            )));
        }
        Ok((source, self.linkable_values(source)))
    }

    /// A linked parameter is an exported parameter of its source, as in Inventor.
    fn export_linked(&mut self, source: DocumentId, linked: &[String]) -> Result<(), Error> {
        let Some(document) = self.document_mut(source) else {
            return Ok(());
        };
        let Some(mut sheet) = document.parameters().cloned() else {
            return Ok(());
        };
        for id in linked
            .iter()
            .filter_map(|name| sheet.find(name))
            .collect::<Vec<_>>()
        {
            let exported = sheet.edit_annotations(id, |notes| notes.exposed_as_property = true);
            exported.map_err(|cause| Error(cause.to_string()))?;
        }
        let stored = document.sync_parameters_in_place(sheet);
        stored.map_err(|cause| Error(cause.to_string()))
    }

    /// A link to a document without a file has its title. The first save gives the document a
    /// path, and a changed path breaks a link; each link gets the new name as an undo step.
    pub(crate) fn follow_saved_source(
        &mut self,
        saved: DocumentId,
        old_name: &str,
    ) -> Result<(), WorkspaceError> {
        let name = link_name(self.require_document(saved)?);
        if name == old_name {
            return Ok(());
        }
        for (&id, document) in &mut self.documents {
            if id != saved {
                rename_source_in_document(document, old_name, &name)?;
            }
        }
        Ok(())
    }
}

fn rename_source_in_document(
    document: &mut OpenDocument,
    old_name: &str,
    new_name: &str,
) -> Result<(), WorkspaceError> {
    let tables = document
        .parameters()
        .map(ParameterSheet::derived_tables)
        .unwrap_or_default();
    if tables.iter().any(|table| table.source_document == old_name) {
        let renamed = edit_sheet(document, "Rename Parameter Source", |sheet, _| {
            sheet.rename_derived_source(old_name, new_name);
            Ok(())
        });
        renamed.map_err(|cause| WorkspaceError::Invalid(cause.0))?;
    }
    Ok(())
}

fn build_table_info(
    table: &DerivedTable<u64>,
    has_source: bool,
    available: Option<Vec<String>>,
    references: Vec<oblikovati_api::wire::DerivedParameterReference>,
) -> DerivedParameterTableInfo {
    let component = table
        .owned_by_feature
        .then(|| table.source_document.clone());
    DerivedParameterTableInfo {
        id: table.id,
        source_document: table.source_document.clone(),
        linked: Some(table.linked.clone()),
        available,
        health: health_text(table, has_source),
        references: Some(references),
        has_reference_component: table.owned_by_feature,
        reference_component: component.unwrap_or_default(),
    }
}

fn unknown_table(id: i64) -> Error {
    Error(format!(
        "derived parameter table {id}: expected a table of the active document"
    ))
}

/// A new identity for each link that has no parameter in the document.
fn new_link_ids(
    linked: &[String],
    is_made: impl Fn(&str) -> bool,
    last_id: &mut u64,
) -> BTreeMap<String, u64> {
    let new = linked.iter().filter(|name| !is_made(name));
    let ids = new.map(|name| {
        *last_id += 1;
        (name.clone(), *last_id)
    });
    ids.collect()
}

fn health_text(table: &DerivedTable<u64>, source_is_open: bool) -> String {
    let source = &table.source_document;
    match &table.health {
        DerivedTableHealth::Missing(names) => {
            format!(
                "source document {source} has no parameter {}",
                names.join(", ")
            )
        }
        DerivedTableHealth::Unavailable => format!("source document {source} is not open"),
        _ if !source_is_open => format!("source document {source} is not open"),
        DerivedTableHealth::Healthy | DerivedTableHealth::Unresolved => String::new(),
    }
}
