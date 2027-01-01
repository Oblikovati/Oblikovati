// SPDX-License-Identifier: GPL-2.0-only
//! Owning `oblikovati-sketch` panel spec transitions for `Sketch3D.HelicalCurve` (#4453).

use crate::document_sketch::DocumentSketches;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::Dimension;

/// The definition where each row of the table has its place from its height.
const BY_HEIGHT: &str = "Pitch and Height";

impl DocumentSketches {
    /// Apply a `Sketch3D.HelicalCurve` panel field change (definition mode, end condition,
    /// constant/variable type switch, or adding a variable-pitch table row) to `spec`.
    ///
    /// # Examples
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_sketch::DocumentSketches;
    ///
    /// let sketches = DocumentSketches::default();
    /// let mut spec = PropertyPanelSpec::new("Sketch3D.HelicalCurve", "Helical Curve");
    /// assert!(!sketches.apply_helix_panel_field_change(&mut spec, "unknown", ""));
    /// ```
    pub fn apply_helix_panel_field_change(
        &self,
        spec: &mut PropertyPanelSpec,
        field_id: &str,
        value: &str,
    ) -> bool {
        let is_changed = match field_id {
            "mode" => apply_helix_definition_mode(spec, value),
            "startCondition" => apply_helix_end_condition(spec, "start", value),
            "endCondition" => apply_helix_end_condition(spec, "end", value),
            "helixType" => apply_helix_type_mode(spec, value),
            "helixAddRow" => append_helix_table_row(spec),
            _ => false,
        };
        if is_changed {
            disable_unused_cells(spec, (field_id == "mode").then_some(value));
        }
        is_changed
    }
}

fn apply_helix_definition_mode(spec: &mut PropertyPanelSpec, mode: &str) -> bool {
    let (flags, pitch) = match mode {
        "Pitch and Revolution" => ([true, false, false, false], None),
        "Pitch and Height" => ([false, false, true, false], None),
        "Revolution and Height" => ([false, true, false, false], Some("10000 mm")),
        "Spiral" => ([true, false, false, true], Some("10000 mm")),
        _ => return false,
    };
    for (id, dis) in ["height", "pitch", "revolutions", "taper"]
        .into_iter()
        .zip(flags)
    {
        set_field_disabled(spec, id, dis);
    }
    if let Some(expr) = pitch {
        set_qty_expr(spec, "pitch", expr);
    }
    true
}

fn apply_helix_end_condition(spec: &mut PropertyPanelSpec, prefix: &str, value: &str) -> bool {
    let disabled = value != "Flat";
    set_field_disabled(spec, &format!("{prefix}TransitionAngle"), disabled);
    set_field_disabled(spec, &format!("{prefix}FlatAngle"), disabled);
    true
}

fn apply_helix_type_mode(spec: &mut PropertyPanelSpec, mode: &str) -> bool {
    const SCALARS: &[&str] = &["diameter", "height", "pitch", "revolutions", "taper"];
    let Some(section) = spec.sections.first_mut() else {
        return false;
    };
    section
        .controls
        .retain(|c| !matches!(c.id(), "helixTable" | "helixAddRow"));
    if mode == "Variable" {
        section.controls.retain(|c| !SCALARS.contains(&c.id()));
        section.controls.push(helix_variable_table());
        section.controls.push(helix_add_row_button());
    } else {
        restore_helix_scalars(&mut section.controls);
    }
    true
}

fn helix_add_row_button() -> PanelControlSpec {
    PanelControlSpec::Button {
        id: "helixAddRow".into(),
        label: "Click to add".into(),
        enabled: true,
    }
}

fn restore_helix_scalars(controls: &mut Vec<PanelControlSpec>) {
    if controls.iter().any(|c| c.id() == "diameter") {
        return;
    }
    let idx = controls
        .iter()
        .position(|c| c.id() == "clockwise")
        .unwrap_or(controls.len());
    controls.splice(idx..idx, helical_scalar_controls());
}

fn helical_scalar_controls() -> Vec<PanelControlSpec> {
    vec![
        qty("diameter", "Diameter", Dimension::Length, "10 mm"),
        qty("height", "Height", Dimension::Length, "10 mm"),
        qty("pitch", "Pitch", Dimension::Length, "10 mm"),
        PanelControlSpec::TextInput {
            id: "revolutions".into(),
            label: "Revolutions".into(),
            value: "1.000".into(),
            required: true,
        },
        qty("taper", "Taper", Dimension::Angle, "0 deg"),
    ]
}

fn qty(id: &str, label: &str, dimension: Dimension, expr: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expr.into(),
        parameter_menu: true,
    }
}

fn helix_table_row(index: usize) -> (String, Vec<PanelControlSpec>) {
    let row_id = format!("helixRow{index}");
    let cell = |col: &str, val: String| PanelControlSpec::TextInput {
        id: format!("{row_id}_{col}"),
        label: col.into(),
        value: val,
        required: false,
    };
    let cells = vec![
        PanelControlSpec::Note {
            id: format!("{row_id}_label"),
            text: format!("Row {index}"),
        },
        cell("Pitch", "10 mm".into()),
        cell("Revolutions", format!("{index}.000")),
        cell("Diameter", "10 mm".into()),
        cell("Height", format!("{} mm", index * 10)),
    ];
    (row_id, cells)
}

fn helix_variable_table() -> PanelControlSpec {
    const COLS: &[&str] = &["Row", "Pitch", "Revolutions", "Diameter", "Height"];
    PanelControlSpec::Table {
        id: "helixTable".into(),
        columns: COLS.iter().map(|s| (*s).into()).collect(),
        rows: vec![helix_table_row(1), helix_table_row(2)],
        row_actions: Vec::new(),
    }
}

fn append_helix_table_row(spec: &mut PropertyPanelSpec) -> bool {
    for control in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
        if let PanelControlSpec::Table { id, rows, .. } = control
            && id == "helixTable"
        {
            rows.push(helix_table_row(rows.len() + 1));
            return true;
        }
    }
    false
}

fn has_rows_by_height(spec: &PropertyPanelSpec) -> bool {
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    controls.any(|control| {
        matches!(control, PanelControlSpec::EnumChoice { id, selected, .. }
            if id == "mode" && selected == BY_HEIGHT)
    })
}

/// A row has its place from its turns or from its height, and Definition tells which one. The cell of
/// the other one has no effect, thus the user cannot change it.
fn disable_unused_cells(spec: &mut PropertyPanelSpec, new_mode: Option<&str>) {
    let by_height = new_mode.map_or_else(|| has_rows_by_height(spec), |mode| mode == BY_HEIGHT);
    let controls = spec.sections.iter().flat_map(|section| &section.controls);
    let rows = controls.filter_map(|control| match control {
        PanelControlSpec::Table { id, rows, .. } if id == "helixTable" => Some(rows.len()),
        _ => None,
    });
    for row in 1..=rows.sum::<usize>() {
        set_field_disabled(spec, &format!("helixRow{row}_Height"), !by_height);
        set_field_disabled(spec, &format!("helixRow{row}_Revolutions"), by_height);
    }
}

fn set_field_disabled(spec: &mut PropertyPanelSpec, id: &str, disabled: bool) {
    if disabled {
        spec.disabled_fields.insert(id.into());
    } else {
        spec.disabled_fields.remove(id);
    }
}

fn set_qty_expr(spec: &mut PropertyPanelSpec, field_id: &str, expr: &str) {
    for control in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
        if let PanelControlSpec::QuantityInput { id, expression, .. } = control
            && id == field_id
        {
            *expression = expr.into();
        }
    }
}

#[cfg(test)]
#[path = "spatial_sketch_helix_panel_tests.rs"]
mod tests;
