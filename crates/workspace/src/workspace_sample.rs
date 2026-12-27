// SPDX-License-Identifier: GPL-2.0-only
//! Built-in Part document package builders and plain parameter rows on [`Workspace`].

use crate::{Workspace, WorkspaceError};
use oblikovati_foundation::{
    Dimension, Document, DocumentGuid, DocumentId, DocumentKind, GuidSource,
    IdentityTransitionError,
};
use oblikovati_part::PartDocument;
use oblikovati_storage::{DocumentPackageCodec, MemoryDocumentFiles};
use std::path::Path;

/// Plain parameter summary exposed to presentation shells (`crates/web`, `crates/head`).
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceParameterRow {
    pub id: u64,
    pub name: String,
    pub expression: String,
    pub value: Option<f64>,
    pub unit: String,
}

impl<F: oblikovati_storage::DocumentFiles> Workspace<F> {
    /// Return plain parameter rows for the active document, or empty when none is active.
    pub fn active_parameter_rows(&self) -> Vec<WorkspaceParameterRow> {
        let Some(sheet) = self.active_document().and_then(|doc| doc.parameters()) else {
            return Vec::new();
        };
        let unit = sheet.units().preferred_name(Dimension::Length).to_owned();
        sheet
            .ids()
            .iter()
            .filter_map(|&id| {
                let state = sheet.get(id)?;
                Some(WorkspaceParameterRow {
                    id,
                    name: state.name.clone(),
                    expression: state.source.clone(),
                    value: state.current_value().map(|q| q.value),
                    unit: unit.clone(),
                })
            })
            .collect()
    }

    /// Update one named parameter expression on the active Part document in an atomic undoable step.
    pub fn set_active_part_parameter(
        &mut self,
        name: &str,
        expression: &str,
    ) -> Result<(), WorkspaceError> {
        let id = self.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid("set parameter: expected an active document".into())
        })?;
        let label = format!("Set {name} = {expression}");
        let name_owned = name.to_owned();
        let expr_owned = expression.to_owned();
        self.edit_part(id, label, move |doc| {
            doc.set_parameter_expression(&name_owned, &expr_owned)?;
            Ok(())
        })?;
        Ok(())
    }
}

impl Workspace<MemoryDocumentFiles> {
    /// Encode a valid empty Part `.opd` package; example: `Workspace::empty_part_bytes("Part1", "0.1.0")?`.
    pub fn empty_part_bytes(name: &str, version: &str) -> Result<Vec<u8>, WorkspaceError> {
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = SampleGuidSource(0);
        let id = ws.create_document(DocumentKind::Part, name, version, &mut guids)?;
        let path = Path::new("/sample/empty.opd");
        ws.save_document_as(id, path, version, &mut guids)?;
        ws.files()
            .get(path)
            .ok_or_else(|| WorkspaceError::Io("empty part encode: missing persisted bytes".into()))
    }

    /// Encode the built-in 6×4×2.5 cm parametric rectangular prism Part `.opd` package;
    /// example: `Workspace::sample_prism_bytes("SampleBlock", "0.1.0")?`.
    pub fn sample_prism_bytes(name: &str, version: &str) -> Result<Vec<u8>, WorkspaceError> {
        let bytes = encode_raw_prism(name)?;
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let raw_path = Path::new("/sample/raw.opd");
        ws.files_mut()
            .insert(raw_path, bytes)
            .map_err(|e| WorkspaceError::Io(e.to_string()))?;
        let mut guids = SampleGuidSource(0);
        let id = ws.open_document(raw_path, version, &mut guids)?;
        let out_path = Path::new("/sample/out.opd");
        ws.save_document_as(id, out_path, version, &mut guids)?;
        ws.files()
            .get(out_path)
            .ok_or_else(|| WorkspaceError::Io("sample part encode: missing persisted bytes".into()))
    }
}

fn encode_raw_prism(name: &str) -> Result<Vec<u8>, WorkspaceError> {
    let mut doc = PartDocument::sample_prism(DocumentId::new(1)?, name)?;
    let _ = doc.on_parameters_changed(&[]);
    let pkg = doc
        .encode_package()
        .map_err(|e| WorkspaceError::Codec(e.to_string()))?;
    pkg.encode()
        .map_err(|e| WorkspaceError::Codec(e.to_string()))
}

struct SampleGuidSource(u64);
impl GuidSource for SampleGuidSource {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        format!("53414d50-4c45-4000-8000-{:012x}", self.0)
            .parse()
            .map_err(|e: oblikovati_foundation::DocumentGuidError| {
                IdentityTransitionError::Randomness(e.to_string())
            })
    }
}
