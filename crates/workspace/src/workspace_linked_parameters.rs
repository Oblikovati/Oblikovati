// SPDX-License-Identifier: GPL-2.0-only
//! Parameters that one document takes from another open document (`parameters.derivedTables.*`).
//!
//! A value is copied. Thus each change of a source must go to its readers, in the order of the
//! links, and without an undo step: the change belongs to the history of the source.

use crate::{
    DocumentFiles, OpenDocument, Workspace, WorkspaceError, propagation::DownstreamRefreshReport,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, types::USER_PARAM, wire::*};
use oblikovati_foundation::{DocumentId, Quantity};
use oblikovati_parameters::{DerivedTable, DerivedTableHealth, ParameterSheet};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

type SourceValues = BTreeMap<String, Quantity>;

impl<F: DocumentFiles> Workspace<F> {
    /// The tables of linked parameters of the active document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.linked_parameter_tables().is_err());
    /// ```
    pub fn linked_parameter_tables(&self) -> Result<Vec<DerivedParameterTableInfo>, String> {
        self.state.linked_tables().map_err(|cause| cause.0)
    }

    /// Make a table that links the parameters `linked` of the open document `source`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.link_parameters("Gear", &["width".into()]).is_err());
    /// ```
    pub fn link_parameters(&mut self, source: &str, linked: &[String]) -> Result<i64, String> {
        let made = self.state.link_parameters(None, source, linked);
        made.map_err(|cause| cause.0)
    }
}

impl WorkspaceState {
    pub(crate) fn linked_tables(&self) -> Result<Vec<DerivedParameterTableInfo>, Error> {
        let id = self.active_document_id();
        let id = id.ok_or_else(|| Error("linked parameters: no active document".into()))?;
        let sheet = self.document(id).and_then(OpenDocument::parameters);
        let sheet = sheet.ok_or_else(|| Error("a drawing does not own parameters".into()))?;
        let tables = sheet.derived_tables().iter();
        tables
            .map(|it| self.linked_table_info(id, sheet, it))
            .collect()
    }

    fn linked_table_info(
        &self,
        reader: DocumentId,
        sheet: &ParameterSheet,
        table: &DerivedTable<u64>,
    ) -> Result<DerivedParameterTableInfo, Error> {
        let source = self.parameter_source(reader, &table.source_document);
        let values = source.map(|id| self.offered_parameters(id));
        let owner = table
            .owned_by_feature
            .then(|| table.source_document.clone());
        let references = sheet.derived_references(table.id);
        Ok(DerivedParameterTableInfo {
            id: table.id,
            source_document: table.source_document.clone(),
            linked: Some(table.linked.clone()),
            available: values
                .as_ref()
                .map(|it| it.iter().map(|one| one.0.clone()).collect()),
            health: table_health(table, values.is_some()),
            references: Some(references.map_err(|cause| Error(cause.to_string()))?),
            has_reference_component: table.owned_by_feature,
            reference_component: owner.unwrap_or_default(),
        })
    }

    /// Link the parameters `linked` of `source` to the active document; `table` names the
    /// table to change, and `None` makes one. The reply is the identity of the table.
    pub(crate) fn link_parameters(
        &mut self,
        table: Option<i64>,
        source: &str,
        linked: &[String],
    ) -> Result<i64, Error> {
        let values = self.values_to_link(source)?;
        self.edit_active_parameters("Link Parameters", |sheet, last_id| {
            let mut next = || {
                *last_id += 1;
                *last_id
            };
            let id = match table {
                Some(id) => id,
                None => i64::try_from(next()).map_err(|cause| Error(cause.to_string()))?,
            };
            let known = |name: &String| sheet.derived_parameter_id(id, name).ok().flatten();
            let new = linked.iter().filter(|name| known(name).is_none());
            let new_ids = new.map(|name| (name.clone(), next())).collect();
            let done = match table {
                Some(_) => sheet.set_derived_table_linked(id, linked, &values, &new_ids),
                None => sheet.add_derived_table(id, source, linked, &values, &new_ids),
            };
            done.map(|()| id).map_err(|cause| Error(cause.to_string()))
        })
    }

    fn values_to_link(&self, source: &str) -> Result<SourceValues, Error> {
        let reader = self.active_document_id();
        let reader = reader.ok_or_else(|| Error("linked parameters: no active document".into()))?;
        let from = self.parameter_source(reader, source).ok_or_else(|| {
            Error(format!(
                "parameter source {source:?}: expected the full name of an open part or assembly"
            ))
        })?;
        if from == reader || self.all_parameter_sources(from).contains(&reader) {
            return Err(Error(format!(
                "parameter source {source:?}: expected a document that does not read parameters of this one"
            )));
        }
        Ok(self.offered_parameters(from).into_iter().collect())
    }

    /// The numeric user parameters of a document, in their own order.
    pub(crate) fn offered_parameters(&self, id: DocumentId) -> Vec<(String, Quantity)> {
        let Some(sheet) = self.document(id).and_then(OpenDocument::parameters) else {
            return Vec::new();
        };
        let all = sheet.ids().iter().filter_map(|one| sheet.get(*one));
        let offered = all.filter(|one| one.kind == USER_PARAM);
        offered
            .filter_map(|one| Some((one.name.clone(), one.current_value()?)))
            .collect()
    }

    fn parameter_source(&self, reader: DocumentId, name: &str) -> Option<DocumentId> {
        let path = self.document(reader).and_then(OpenDocument::path);
        self.find_open_by_reference(name, path.and_then(Path::parent))
    }

    pub(crate) fn parameter_sources(&self, reader: DocumentId) -> BTreeSet<DocumentId> {
        let sheet = self.document(reader).and_then(OpenDocument::parameters);
        let tables = sheet.map_or(&[][..], ParameterSheet::derived_tables).iter();
        tables
            .filter_map(|table| self.parameter_source(reader, &table.source_document))
            .collect()
    }

    fn all_parameter_sources(&self, reader: DocumentId) -> BTreeSet<DocumentId> {
        let mut found = BTreeSet::new();
        let mut waiting = vec![reader];
        while let Some(id) = waiting.pop() {
            let new = self.parameter_sources(id);
            waiting.extend(new.iter().filter(|id| !found.contains(*id)));
            found.extend(new);
        }
        found
    }

    /// Bring the linked values of `changed` and of all its readers up to date.
    pub(crate) fn refresh_linked_parameters(
        &mut self,
        changed: DocumentId,
    ) -> Result<(), WorkspaceError> {
        let ids = self.documents.keys().copied();
        let linked = ids.map(|id| (id, self.all_parameter_sources(id)));
        let mut waiting: BTreeMap<_, _> = linked
            .filter(|(id, from)| !from.is_empty() && (*id == changed || from.contains(&changed)))
            .collect();
        // A document waits until its own sources are ready. Files can hold a circle of links;
        // no member of it is ever ready, thus its last good values stay.
        while let Some(ready) = next_reader(&waiting) {
            waiting.remove(&ready);
            if self.pull_linked_parameters(ready)? && ready != changed {
                self.refresh_downstream(ready)?;
            }
        }
        Ok(())
    }

    pub(crate) fn refresh_downstream(
        &mut self,
        id: DocumentId,
    ) -> Result<DownstreamRefreshReport, WorkspaceError> {
        let auto = self.preferences.options.auto_recompute_downstream;
        if auto && !self.dependencies.transitive_consumers(id).is_empty() {
            return self.sync_downstream(id);
        }
        Ok(DownstreamRefreshReport::default())
    }

    fn pull_linked_parameters(&mut self, reader: DocumentId) -> Result<bool, WorkspaceError> {
        let Some(sheet) = self.document(reader).and_then(OpenDocument::parameters) else {
            return Ok(false);
        };
        let mut fresh = sheet.clone();
        for table in sheet.derived_tables() {
            // A closed source leaves the last good values; the table tells that it is not there.
            let Some(source) = self.parameter_source(reader, &table.source_document) else {
                continue;
            };
            let values = self.offered_parameters(source).into_iter().collect();
            fresh
                .sync_derived_table(table.id, Some(&values))
                .map_err(|cause| WorkspaceError::Invalid(cause.to_string()))?;
        }
        if fresh.same_evaluated_state(sheet) {
            return Ok(false);
        }
        self.require_document_mut(reader)?
            .adopt_linked_parameters(fresh)?;
        Ok(true)
    }
}

fn next_reader(waiting: &BTreeMap<DocumentId, BTreeSet<DocumentId>>) -> Option<DocumentId> {
    let ready = |from: &BTreeSet<DocumentId>| !from.iter().any(|id| waiting.contains_key(id));
    waiting.iter().find(|(_, from)| ready(from)).map(|it| *it.0)
}

fn table_health(table: &DerivedTable<u64>, source_is_open: bool) -> String {
    let source = &table.source_document;
    match &table.health {
        _ if !source_is_open => format!("source document {source} is not open"),
        DerivedTableHealth::Unavailable => format!("source document {source} is not available"),
        DerivedTableHealth::Missing(names) => {
            format!("source document {source} has no numeric user parameter {names:?}")
        }
        DerivedTableHealth::Unresolved => format!("source document {source} was not read yet"),
        DerivedTableHealth::Healthy => String::new(),
    }
}
