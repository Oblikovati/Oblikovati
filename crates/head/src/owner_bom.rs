// SPDX-License-Identifier: GPL-2.0-only
//! Project assembly occurrence trees and component iProperties into BOM source rows.
use oblikovati_api::types::VariantValue;
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
use oblikovati_model::assembly_bom::BomSourceComponent;
use oblikovati_model::property::{DESIGN_TRACKING, DocumentProperties};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

pub(super) fn components<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    document: u64,
) -> Vec<BomSourceComponent> {
    collect(files, document, 0)
}

fn collect<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    document: u64,
    depth: usize,
) -> Vec<BomSourceComponent> {
    if depth > 64 {
        return Vec::new();
    }
    let Ok(session) = files.workspace().session(document) else {
        return Vec::new();
    };
    let Some(occurrences) = &session.snapshot().assembly else {
        return Vec::new();
    };
    occurrences
        .iter()
        .map(|occurrence| project_occurrence(files, document, occurrence, depth))
        .collect()
}

fn project_occurrence<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: u64,
    occurrence: &AssemblyOccurrenceRecipe,
    depth: usize,
) -> BomSourceComponent {
    if occurrence.virtual_ {
        let part_number = if occurrence.virtual_part_number.is_empty() {
            occurrence.name.clone()
        } else {
            occurrence.virtual_part_number.clone()
        };
        let bom_structure = if occurrence.virtual_structure.is_empty() {
            default_structure(&occurrence.bom_structure)
        } else {
            occurrence.virtual_structure.clone()
        };
        return BomSourceComponent {
            occurrence_name: occurrence.name.clone(),
            component_path: String::new(),
            part_number,
            stock_number: String::new(),
            description: occurrence.virtual_description.clone(),
            revision: String::new(),
            bom_structure,
            unit_qty: "Each".into(),
            qty: 1,
            suppressed: occurrence.suppressed,
            virtual_: true,
            children: Vec::new(),
        };
    }

    let target = files.document_reference(owner, &occurrence.component);
    let props = target
        .and_then(|id| files.workspace().session(id).ok())
        .map(|session| &session.snapshot().properties);
    let fallback_part_number = Path::new(&occurrence.component)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or(&occurrence.name)
        .to_owned();
    let part_number = props
        .and_then(|p| tracking_text(p, "Part Number"))
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback_part_number);
    let stock_number = props
        .and_then(|p| tracking_text(p, "Stock Number"))
        .unwrap_or_default();
    let description = props
        .and_then(|p| tracking_text(p, "Description"))
        .unwrap_or_default();
    let revision = props
        .and_then(|p| tracking_text(p, "Revision Number"))
        .unwrap_or_default();
    let children = target
        .map(|id| collect(files, id, depth + 1))
        .unwrap_or_default();

    BomSourceComponent {
        occurrence_name: occurrence.name.clone(),
        component_path: occurrence.component.clone(),
        part_number,
        stock_number,
        description,
        revision,
        bom_structure: default_structure(&occurrence.bom_structure),
        unit_qty: "Each".into(),
        qty: 1,
        suppressed: occurrence.suppressed,
        virtual_: false,
        children,
    }
}

fn default_structure(raw: &str) -> String {
    if raw.trim().is_empty() {
        "Normal".into()
    } else {
        raw.trim().to_owned()
    }
}

fn tracking_text(properties: &DocumentProperties, name: &str) -> Option<String> {
    let property = properties.get(DESIGN_TRACKING, name)?;
    match &property.value {
        VariantValue::String(text) => Some(text.clone()),
        VariantValue::Integer(value) => Some(value.to_string()),
        VariantValue::Double(value) => Some(value.to_string()),
        VariantValue::Boolean(value) => Some(value.to_string()),
        _ => None,
    }
}
