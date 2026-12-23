// SPDX-License-Identifier: GPL-2.0-only
//! Rows of the Parameters editor for the active document (#4308).

use super::DesktopRuntime;
use oblikovati_api::types::USER_PARAM;
use oblikovati_foundation::{
    DatumFeatureId, Dimension, DocumentId, FeatureReadKey, UnitsOfMeasure,
};
use oblikovati_gui::{
    GuiParameterEngineering, GuiParameterGroup, GuiParameterLinkParameter, GuiParameterLinkSource,
    GuiParameterRow, GuiParameterSnapshot,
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
        let key = self
            .workspace
            .active_document()
            .map(|document| (document.id(), document.generation(), self.frame.wire_calls));
        if key.is_some() && self.frame.parameter_rows_key == key {
            return;
        }
        let shown = self
            .parameter_snapshot()
            .and_then(|snapshot| self.shell.set_parameter_snapshot(snapshot));
        let shown = shown.or_else(|issue| self.shell.report_parameter_view_issue(issue));
        if let Err(issue) = shown {
            self.status_message = issue;
        }
        self.frame.parameter_rows_key = key;
    }

    /// Read all rows and groups. A drawing has no parameters.
    pub(super) fn parameter_snapshot(&self) -> Result<Option<GuiParameterSnapshot>, String> {
        let Some(document) = self.workspace.active_document() else {
            return Ok(None);
        };
        let Some(sheet) = document.parameters() else {
            return Ok(None);
        };
        let consumers = feature_consumers(document);
        let units = Arc::new(sheet.units().clone());
        let rows = sheet
            .ids()
            .iter()
            .map(|id| parameter_row(sheet, *id, &units, &consumers))
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Some(GuiParameterSnapshot {
            document: document.id().raw(),
            rows: mark_reference_dimensions(document, rows),
            linked_tables: self.workspace.linked_parameter_tables()?,
            link_sources: self.link_sources(document.id()),
            groups: groups(sheet)?,
        }))
    }

    /// The other open documents with numeric user parameters.
    fn link_sources(&self, active: DocumentId) -> Vec<GuiParameterLinkSource> {
        let others = self
            .workspace
            .documents()
            .iter()
            .filter(|(id, _)| **id != active);
        others
            .filter_map(|(id, document)| {
                Some(GuiParameterLinkSource {
                    document: id.raw(),
                    source_document: full_name(document),
                    display_name: document.display_name().to_owned(),
                    parameters: link_parameters(document.parameters()?),
                })
            })
            .collect()
    }
}

fn full_name(document: &OpenDocument) -> String {
    let path = document.path().map(|path| path.display().to_string());
    path.unwrap_or_else(|| document.display_name().to_owned())
}

fn link_parameters(sheet: &ParameterSheet) -> Vec<GuiParameterLinkParameter> {
    let all = sheet
        .ids()
        .iter()
        .filter_map(|id| Some((*id, sheet.get(*id)?)));
    let numeric = all.filter(|(_, it)| it.kind == USER_PARAM && it.current_value().is_some());
    numeric
        .map(|(parameter, it)| GuiParameterLinkParameter {
            parameter,
            name: it.name.clone(),
        })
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
        detail: sheet.detail(id).map_err(|cause| cause.0)?,
        tolerance_text: sheet.tolerance_text(id)?,
        model_value_text: sheet.model_value_text(id)?,
        has_groups: !groups.is_empty(),
        is_length: value.is_some_and(|value| value.dimension == Dimension::Length),
        feature_consumers: consumers.get(&id).cloned().unwrap_or_default(),
        engineering: engineering(sheet, id, units),
    })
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
