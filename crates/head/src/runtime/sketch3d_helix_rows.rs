// SPDX-License-Identifier: GPL-2.0-only
//! The table of the type Variable and the page Helix Ends in the request of Helical Curve (#4405).

use super::{
    assembly_panels_helpers::{spec_choice, spec_qty_expr},
    sketch3d_helix_request::chosen_mode,
};
use oblikovati_api::wire::{AddSketch3DEntityArgs, HelixEndCondition, HelixShapeRow};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};

const TABLE: &str = "helixTable";

/// The mode and the rows of the table, or `None` for the type Constant.
pub(super) fn helix_rows(
    spec: &PropertyPanelSpec,
) -> Result<Option<AddSketch3DEntityArgs>, String> {
    let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
    let table = controls.find_map(|control| match control {
        PanelControlSpec::Table { id, rows, .. } if id == TABLE => Some(rows),
        _ => None,
    });
    let Some(table) = table else {
        return Ok(None);
    };
    let mode = chosen_mode(spec)?;
    let rows = table.iter().map(|(_, cells)| helix_row(mode, cells));
    Ok(Some(AddSketch3DEntityArgs {
        mode: mode.into(),
        rows: Some(rows.collect::<Result<_, _>>()?),
        ..Default::default()
    }))
}

/// The definition tells if a row has its place from its height or from its turns.
fn helix_row(mode: &str, cells: &[PanelControlSpec]) -> Result<HelixShapeRow, String> {
    let is_by_height = mode == "pitchHeight";
    let revolution = match is_by_height {
        true => 0.0,
        false => row_revolution(&cell(cells, "Revolutions"))?,
    };
    Ok(HelixShapeRow {
        diameter: cell(cells, "Diameter"),
        pitch: cell(cells, "Pitch"),
        height: if is_by_height {
            cell(cells, "Height")
        } else {
            String::new()
        },
        revolution,
    })
}

fn cell(cells: &[PanelControlSpec], column: &str) -> String {
    let text = cells.iter().find_map(|cell| match cell {
        PanelControlSpec::TextInput { label, value, .. } if label == column => Some(value.trim()),
        _ => None,
    });
    text.unwrap_or_default().to_owned()
}

fn row_revolution(text: &str) -> Result<f64, String> {
    let turns = text.parse::<f64>().ok().filter(|turns| *turns >= 0.0);
    let turns = turns.filter(|turns| turns.is_finite());
    turns.ok_or_else(|| {
        format!("Helical Curve row revolutions: invalid value {text:?} (expected a number >= 0)")
    })
}

/// The flat end that the page Helix Ends has for `side`. A natural end is not in the request.
pub(super) fn helix_end(spec: &PropertyPanelSpec, side: &str) -> Option<Box<HelixEndCondition>> {
    let angle = |name: &str| spec_qty_expr(spec, &format!("{side}{name}"), "0 deg");
    let is_flat = spec_choice(spec, &format!("{side}Condition"), "Natural") == "Flat";
    is_flat.then(|| {
        Box::new(HelixEndCondition {
            kind: "flat".into(),
            transition_angle: angle("TransitionAngle"),
            flat_angle: angle("FlatAngle"),
        })
    })
}
