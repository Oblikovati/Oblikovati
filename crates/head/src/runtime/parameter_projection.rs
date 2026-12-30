// SPDX-License-Identifier: GPL-2.0-only
//! Rows of the Parameters editor for the active document (#4308).

use super::DesktopRuntime;
use oblikovati_api::wire::ParameterDetail;
use oblikovati_foundation::{DatumFeatureId, Dimension, FeatureReadKey, UnitsOfMeasure};
use oblikovati_gui::{
    GuiModelUpdate, GuiParameterEngineering, GuiParameterGroup, GuiParameterLinkParameter,
    GuiParameterLinkSource, GuiParameterRow, GuiParameterSnapshot,
};
use oblikovati_workspace::{DocumentFiles, OpenDocument, ParameterSheet};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

type Consumers = BTreeMap<u64, Vec<(DatumFeatureId, String)>>;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Give the open editor its rows again when the active document changed.
    pub(super) fn refresh_parameter_editor(&mut self) {
        if !self.shell.parameter_metadata_requested() {
            self.frame.parameter_rows_key = None;
            return;
        }
        let key = self.parameter_rows_key();
        if key.is_some() && self.frame.parameter_rows_key == key {
            return;
        }
        let document = key.map(|(document, _, _)| document.raw());
        if let Err(issue) = self.show_parameter_rows(document) {
            self.status_message = issue;
        }
        self.frame.parameter_rows_key = key;
    }

    fn show_parameter_rows(&mut self, document: Option<u64>) -> Result<bool, String> {
        self.shell
            .set_parameter_document(document)
            .and_then(|()| self.parameter_snapshot())
            .and_then(|snapshot| self.shell.set_parameter_snapshot(snapshot))
            .or_else(|issue| self.shell.report_parameter_view_issue(issue))
    }

    fn parameter_rows_key(&self) -> Option<(oblikovati_foundation::DocumentId, u64, u64)> {
        self.workspace
            .active_document()
            .map(|doc| (doc.id(), doc.generation(), self.frame.wire_calls))
    }

    /// Read all rows and groups. A drawing has no parameters.
    pub(super) fn parameter_snapshot(&self) -> Result<Option<GuiParameterSnapshot>, String> {
        let Some(document) = self.workspace.active_document() else {
            return Ok(None);
        };
        let Some(sheet) = document.parameters() else {
            return Ok(None);
        };
        let rows = build_parameter_rows(document, sheet)?;
        Ok(Some(GuiParameterSnapshot {
            document: document.id().raw(),
            document_name: name_for_files(document),
            update: self.model_update(document.id()),
            rows: mark_reference_dimensions(document, rows),
            linked_tables: self.workspace.linked_parameter_tables()?,
            link_sources: self.link_sources(),
            groups: groups(sheet)?,
        }))
    }

    fn model_update(&self, document: oblikovati_foundation::DocumentId) -> GuiModelUpdate {
        if self.workspace.updates_immediately() {
            return GuiModelUpdate::Immediate;
        }
        match self.workspace.waits_for_update(document) {
            true => GuiModelUpdate::Waiting,
            false => GuiModelUpdate::Deferred,
        }
    }

    fn link_sources(&self) -> Vec<GuiParameterLinkSource> {
        let sources = self.workspace.parameter_link_sources().into_iter();
        let rows = sources.map(|source| {
            let parameters = source.parameters.into_iter();
            let parameters =
                parameters.map(|(parameter, name)| GuiParameterLinkParameter { parameter, name });
            GuiParameterLinkSource {
                document: source.document,
                source_document: source.reference,
                display_name: source.display_name,
                parameters: parameters.collect(),
            }
        });
        rows.collect()
    }
}

fn build_parameter_rows(
    document: &OpenDocument,
    sheet: &ParameterSheet,
) -> Result<Vec<GuiParameterRow>, String> {
    let consumers = feature_consumers(document);
    let units = Arc::new(sheet.units().clone());
    sheet
        .ids()
        .iter()
        .map(|id| parameter_row(sheet, *id, &units, &consumers))
        .collect()
}

fn parameter_row(
    sheet: &ParameterSheet,
    id: u64,
    units: &Arc<UnitsOfMeasure>,
    consumers: &Consumers,
) -> Result<GuiParameterRow, String> {
    let value = sheet.inspection_value(id).map_err(|e| e.to_string())?;
    let groups = sheet.groups_of(id).map_err(|e| e.to_string())?;
    Ok(GuiParameterRow {
        parameter: id,
        detail: shown_detail(sheet, id)?,
        tolerance_text: sheet.tolerance_text(id)?,
        model_value_text: sheet.model_value_text(id)?,
        has_groups: !groups.is_empty(),
        is_length: value.is_some_and(|value| value.dimension == Dimension::Length),
        feature_consumers: consumers.get(&id).cloned().unwrap_or_default(),
        engineering: engineering(sheet, id, units),
    })
}

/// The API view of a parameter, with its value written for the table.
fn shown_detail(sheet: &ParameterSheet, id: u64) -> Result<ParameterDetail, String> {
    let mut detail = sheet.detail(id).map_err(|cause| cause.0)?;
    if let Some(nominal) = sheet.nominal_value_text(id)? {
        detail.parameter_info.value = nominal;
    }
    if let Ok(text) = sheet.text_value(id) {
        // The user writes a text without the quotes of its stored equation.
        detail.parameter_info.expression = text.to_owned();
    }
    Ok(detail)
}

/// The nominal value and the precision that the tolerance editor starts with.
fn engineering(
    sheet: &ParameterSheet,
    id: u64,
    units: &Arc<UnitsOfMeasure>,
) -> Option<GuiParameterEngineering> {
    let nominal = sheet.get(id)?.current_value()?;
    let settings = sheet.settings();
    let precision = match nominal.dimension {
        Dimension::Angle => settings.angular_dimension_precision,
        _ => settings.linear_dimension_precision,
    };
    Some(GuiParameterEngineering {
        nominal,
        units: Arc::clone(units),
        default_precision: u8::try_from(precision.clamp(0, 8)).unwrap_or(0),
    })
}

fn groups(sheet: &ParameterSheet) -> Result<Vec<GuiParameterGroup>, String> {
    let row = |key: &str, display_name: &str, client_id: &str| {
        Ok(GuiParameterGroup {
            key: key.to_owned(),
            display_name: display_name.to_owned(),
            client_id: client_id.to_owned(),
            members: sheet.group_members(key).map_err(|e| e.to_string())?,
        })
    };
    let groups = sheet.groups().iter();
    groups
        .map(|group| row(&group.key.0, &group.display_name, &group.client_id))
        .collect()
}

/// Features of a part that read each parameter.
fn feature_consumers(document: &OpenDocument) -> Consumers {
    let mut consumers = Consumers::new();
    let Some(part) = document.as_part() else {
        return consumers;
    };
    for feature in part.document().features().features() {
        for key in &feature.reads().keys {
            if let FeatureReadKey::Parameter(parameter) = key {
                let reader = (feature.id(), feature.name().to_owned());
                consumers.entry(*parameter).or_default().push(reader);
            }
        }
    }
    consumers
}

/// A driven sketch dimension measures the sketch. The editor must show it as a reference.
fn mark_reference_dimensions(
    document: &OpenDocument,
    mut rows: Vec<GuiParameterRow>,
) -> Vec<GuiParameterRow> {
    let driven = driven_dimension_parameters(document);
    for row in &mut rows {
        if driven.contains(&row.parameter) {
            row.detail.parameter_info.kind = "reference".into();
        }
    }
    rows
}

fn driven_dimension_parameters(document: &OpenDocument) -> BTreeSet<u64> {
    let Some(part) = document.as_part() else {
        return BTreeSet::new();
    };
    let mut driven = BTreeSet::new();
    for sketch in part.document().sketches().sketches() {
        let geometry = sketch.geometry();
        for (constraint, parameter) in geometry.dimensional_constraints() {
            if geometry
                .dimension_is_reference(constraint.id)
                .unwrap_or(false)
            {
                driven.insert(parameter);
            }
        }
    }
    driven
}

/// The name of the file without its ending; a document without a file has only its display name.
fn name_for_files(document: &OpenDocument) -> String {
    let shown = std::path::Path::new(document.display_name());
    let stem = document.path().unwrap_or(shown).file_stem();
    stem.map_or_else(String::new, |stem| stem.to_string_lossy().into_owned())
}
