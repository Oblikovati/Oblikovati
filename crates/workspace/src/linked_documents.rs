// SPDX-License-Identifier: GPL-2.0-only
//! Keep the documents that read values or bodies of other open documents up to date (#4424, #4425).
//!
//! A linked parameter table and a Derived Part feature hold a copy of their source. The copy is a
//! result of the change of the source, thus its update makes no undo step in the reader.

use crate::{
    propagation::DownstreamRefreshReport, session::OpenDocument, types::WorkspaceError,
    workspace_io::resolve_referenced_model_path, workspace_state::WorkspaceState,
};
use oblikovati_api::types::USER_PARAM;
use oblikovati_foundation::{DocumentId, DomainError, Quantity};
use oblikovati_parameters::{ParameterSheet, ParameterState};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// The numeric user parameters of a document: the values that another document can link.
pub(crate) fn linkable_parameters(
    sheet: &ParameterSheet,
) -> impl Iterator<Item = (u64, &ParameterState<u64>)> {
    let ids = sheet.ids().iter();
    let all = ids.filter_map(|id| Some((*id, sheet.get(*id)?)));
    all.filter(|(_, state)| state.kind == USER_PARAM && state.current_value().is_some())
}

impl WorkspaceState {
    /// Bring `changed` up to date with its own sources, and then all documents that read it.
    pub(crate) fn refresh_links(&mut self, changed: DocumentId) -> Result<(), WorkspaceError> {
        self.refresh_from_sources(changed)?;
        self.refresh_readers(changed)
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

    /// Update the readers of `changed`, and the readers of these, each after all its sources.
    fn refresh_readers(&mut self, changed: DocumentId) -> Result<(), WorkspaceError> {
        let mut last_first = Vec::new();
        self.collect_readers(changed, &mut BTreeSet::from([changed]), &mut last_first);
        for reader in last_first.into_iter().rev() {
            self.refresh_from_sources(reader)?;
            self.refresh_downstream(reader)?;
        }
        Ok(())
    }

    /// Depth first, thus a reader comes before each document that it reads. `seen` ends a loop.
    fn collect_readers(
        &self,
        source: DocumentId,
        seen: &mut BTreeSet<DocumentId>,
        last_first: &mut Vec<DocumentId>,
    ) {
        for reader in self.documents.keys() {
            if self.linked_sources(*reader).contains(&source) && seen.insert(*reader) {
                self.collect_readers(*reader, seen, last_first);
                last_first.push(*reader);
            }
        }
    }

    /// The documents that `reader` reads, also through other documents.
    pub(crate) fn all_linked_sources(&self, reader: DocumentId) -> BTreeSet<DocumentId> {
        let mut found = BTreeSet::new();
        let mut waiting = vec![reader];
        while let Some(id) = waiting.pop() {
            let new = self.linked_sources(id);
            waiting.extend(new.iter().filter(|id| !found.contains(*id)));
            found.extend(new);
        }
        found
    }

    pub(crate) fn linked_sources(&self, reader: DocumentId) -> BTreeSet<DocumentId> {
        let sheet = self
            .documents
            .get(&reader)
            .and_then(OpenDocument::parameters);
        let tables = sheet
            .map(ParameterSheet::derived_tables)
            .unwrap_or_default();
        let tables = tables.iter();
        let values = tables.filter_map(|table| self.link_source(reader, &table.source_document));
        let bodies = self.open_derived_sources(reader);
        values.chain(bodies.into_iter().map(|(_, id)| id)).collect()
    }

    /// The open document that a link of `reader` names. A document is not a source of itself.
    pub(crate) fn link_source(&self, reader: DocumentId, name: &str) -> Option<DocumentId> {
        let folder = self.documents.get(&reader)?.path().and_then(Path::parent);
        let source = self.find_open_by_reference(name, folder)?;
        (source != reader).then_some(source)
    }

    /// The source paths of the Derived Part features, and the open document at each path.
    fn open_derived_sources(&self, reader: DocumentId) -> Vec<(String, DocumentId)> {
        let document = self.documents.get(&reader);
        let Some(part) = document.and_then(OpenDocument::as_part) else {
            return Vec::new();
        };
        let from = part.path().unwrap_or(Path::new(""));
        let paths = part.document().derived_source_paths().into_iter();
        let open = paths.filter_map(|name| {
            let path = resolve_referenced_model_path(&name, Some(from), from);
            Some((name, self.find_open_by_path(&path)?))
        });
        open.filter(|(_, source)| *source != reader).collect()
    }

    /// Read the open sources of one document again. A closed source leaves the last copy.
    fn refresh_from_sources(&mut self, reader: DocumentId) -> Result<(), WorkspaceError> {
        self.refresh_derived_bodies(reader);
        let Some(sheet) = self.require_document(reader)?.parameters() else {
            return Ok(());
        };
        let Some(updated) = self.synced_derived_sheet(reader, sheet)? else {
            return Ok(());
        };
        Ok(self
            .require_document_mut(reader)?
            .sync_parameters_in_place(updated)?)
    }

    fn synced_derived_sheet(
        &self,
        reader: DocumentId,
        sheet: &oblikovati_parameters::ParameterSheet,
    ) -> Result<Option<oblikovati_parameters::ParameterSheet>, WorkspaceError> {
        let mut updated = sheet.clone();
        for table in sheet.derived_tables() {
            if let Some(source) = self.link_source(reader, &table.source_document) {
                let values = self.linkable_values(source);
                updated
                    .sync_derived_table(table.id, Some(&values))
                    .map_err(|cause| WorkspaceError::Invalid(cause.to_string()))?;
            }
        }
        // An equal sheet must not start a new evaluation of the reader.
        Ok((!updated.same_evaluated_state(sheet)).then_some(updated))
    }

    fn refresh_derived_bodies(&mut self, reader: DocumentId) {
        for (name, source) in self.open_derived_sources(reader) {
            let loaded = self.documents.get(&source).and_then(OpenDocument::as_part);
            let Some(loaded) = loaded.map(|part| part.document().clone()) else {
                continue;
            };
            if let Some(OpenDocument::Part(part)) = self.documents.get_mut(&reader) {
                part.sync_from_source(|part| part.register_derived_source(name, &loaded));
            }
        }
    }

    pub(crate) fn linkable_values(&self, source: DocumentId) -> BTreeMap<String, Quantity> {
        let sheet = self
            .documents
            .get(&source)
            .and_then(OpenDocument::parameters);
        let values = sheet.into_iter().flat_map(linkable_parameters);
        let named =
            values.filter_map(|(_, state)| Some((state.name.clone(), state.current_value()?)));
        named.collect()
    }
}

impl OpenDocument {
    /// Replace the parameters without an undo step, because another document caused the change.
    pub(crate) fn sync_parameters_in_place(
        &mut self,
        sheet: ParameterSheet,
    ) -> Result<(), DomainError> {
        let mut done = Ok(());
        match self {
            Self::Part(session) => {
                session.sync_from_source(|part| done = part.replace_parameters(sheet));
            }
            Self::Assembly(session) => {
                session.sync_from_source(|assembly| *assembly.parameters_mut() = sheet);
            }
            Self::Presentation(session) => {
                session.sync_from_source(|document| *document.parameters_mut() = sheet);
            }
            Self::Drawing(_) => {}
        }
        done
    }
}
