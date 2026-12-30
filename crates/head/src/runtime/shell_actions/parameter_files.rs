// SPDX-License-Identifier: GPL-2.0-only
//! Parameters from a different document and from an XML file, and the export to an XML file.

use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    DerivedParameterTableAddArgs, METHOD_PARAMETERS_DERIVED_TABLES_ADD, ParameterImportResult,
};
use oblikovati_gui::GuiParameterLinkEdit;
use oblikovati_workspace::{DocumentFiles, ParameterLinkSource, ParameterSheet};
use std::path::PathBuf;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The picker has identities of the source; a table stores the names.
    pub(super) fn link_parameters(&mut self, edit: &GuiParameterLinkEdit) -> Result<(), String> {
        edit.validate()?;
        let sources = self.workspace.parameter_link_sources();
        let source = sources
            .into_iter()
            .find(|source| source.document == edit.source_document);
        let source = source.ok_or_else(|| {
            format!(
                "link parameters of document {}: expected an open document with user parameters",
                edit.source_document
            )
        })?;
        let args = DerivedParameterTableAddArgs {
            linked: Some(linked_names(&source, &edit.linked)?),
            source_document: source.reference,
        };
        self.run_wire_change(METHOD_PARAMETERS_DERIVED_TABLES_ADD, &args)
    }

    /// The file dialog of Link Parameters; it needs a document that takes the parameters.
    pub(super) fn browse_link_source(&mut self) -> Result<(), String> {
        self.frame.chooses_link_source = true;
        Ok(())
    }

    /// The file of the dialog is a source for Link Parameters; `false` when no link waits for it.
    pub(in crate::runtime) fn give_link_source_file(&mut self, file: &str) -> bool {
        if !std::mem::take(&mut self.frame.chooses_link_source) {
            return false;
        }
        let file = std::path::Path::new(file);
        let opened = self
            .workspace
            .open_link_source(file, &self.version, &mut self.guids);
        self.frame.parameter_rows_key = None;
        let shown = self.sync_display_from_workspace();
        if let Err(cause) = opened.map_err(|cause| cause.to_string()).and(shown) {
            self.status_message = cause;
        }
        true
    }

    /// Write the parameters as XML. A relative name is in the folder of the document.
    pub(super) fn export_parameters(&self, filename: &str, key_only: bool) -> Result<(), String> {
        let document = self.workspace.active_document();
        let sheet = document.and_then(|document| document.parameters());
        let sheet = sheet.ok_or("parameter export: expected a document that owns parameters")?;
        let xml = sheet.to_xml(key_only).map_err(|cause| cause.0)?;
        let target = self.beside_document(filename);
        std::fs::write(&target, xml)
            .map_err(|cause| format!("export parameters to {target:?}: {cause}"))
    }

    /// Add and change the parameters of an XML file in one undo step.
    pub(super) fn import_parameters(&mut self, filename: &str) -> Result<(), String> {
        let source = self.beside_document(filename);
        let xml = std::fs::read_to_string(&source)
            .map_err(|cause| format!("import parameters from {source:?}: {cause}"))?;
        let mut result = ParameterImportResult::default();
        self.workspace
            .edit_parameters("Import Parameters", |sheet, last_id| {
                let read = |sheet: &mut ParameterSheet| sheet.read_xml(last_id, xml);
                result = sheet.edit_healthy(|sheet| read(sheet).map_err(|cause| cause.0))?;
                Ok(())
            })?;
        self.sync_display_from_workspace()?;
        let (added, updated) = (result.added, result.updated);
        self.status_message = format!("Parameters imported: {added} added, {updated} changed");
        Ok(())
    }

    fn beside_document(&self, filename: &str) -> PathBuf {
        let document = self.workspace.active_document();
        let path = document.and_then(|document| document.path());
        let folder = path.and_then(|path| path.parent());
        folder.map_or_else(|| filename.into(), |folder| folder.join(filename))
    }
}

fn linked_names(source: &ParameterLinkSource, linked: &[u64]) -> Result<Vec<String>, String> {
    let name = |id: &u64| {
        let found = source.parameters.iter().find(|(known, _)| known == id);
        found.map(|(_, name)| name.clone()).ok_or_else(|| {
            format!(
                "linked parameter {id}: expected a numeric user parameter of {}",
                source.display_name
            )
        })
    };
    linked.iter().map(name).collect()
}
