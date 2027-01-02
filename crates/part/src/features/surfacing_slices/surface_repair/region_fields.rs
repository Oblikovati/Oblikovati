// SPDX-License-Identifier: GPL-2.0-only
//! The selection of triangles in the panels of Mesh Subset and Mesh Smooth (#4405).
use crate::{
    features::{
        field::{choice, note, picks, quantity, size},
        panel_input::{PanelInput, fixed_point_text},
        spec::{InitialPanelValues, prelude::*},
        surfacing_slices::source_args::SourceArgs,
        wire_helpers::wire_err,
    },
    surfacing::mesh::{MeshRegion, RegionReach, RegionStep},
};
use serde_json::{Value, json};

pub(super) const REGION: &str = "region";
pub(super) const MODE: &str = "selectionMode";
pub(super) const ANGLE: &str = "maxAngle";
pub(super) const BRUSH: &str = "brushRadius";
/// The changes of the selection after the clicks. It has no control.
const STEPS: &str = "regionSteps";
const NORMAL_ANGLE: &str = "Normal Angle";

const fn step_button(
    id: &'static str,
    label: &'static str,
    press: fn(&mut InitialPanelValues),
) -> FieldBlueprint {
    FieldBlueprint::Button { id, label, press }
}

pub(super) const ROWS: &[FieldBlueprint] = &[
    picks(REGION, "Region", SelectorKind::Face, 0, None),
    choice(
        MODE,
        "Selection Mode",
        &[NORMAL_ANGLE, "Brush", "Lasso"],
        NORMAL_ANGLE,
    ),
    quantity(ANGLE, "Max Angle", Dimension::Angle, "3 deg"),
    size(BRUSH, "Brush Radius", Dimension::Length, "10 mm"),
    note(STEPS, "Steps"),
];

pub(super) const STEP_BUTTONS: &[FieldBlueprint] = &[
    step_button("select", "Select", |values| {
        clear(values);
        values.remove("surfaces");
    }),
    step_button("growOnce", "Grow Once", |it| add_step(it, RegionStep::Grow)),
    step_button("growAll", "Grow All", |it| {
        add_step(it, RegionStep::GrowAll)
    }),
    step_button("invert", "Invert", |it| add_step(it, RegionStep::Invert)),
];

/// Remove the clicks and the changes of the selection.
pub(super) fn clear(values: &mut InitialPanelValues) {
    for field in [REGION, STEPS] {
        values.remove(field);
    }
}

/// Put a change after those that the user made before.
fn add_step(values: &mut InitialPanelValues, step: RegionStep) {
    let mut steps = steps_of(values);
    steps.push(step);
    let text = serde_json::to_string(&steps).unwrap_or_default();
    values.insert(STEPS.into(), PanelValue::Text(text));
}

fn steps_of(values: &InitialPanelValues) -> Vec<RegionStep> {
    match values.get(STEPS) {
        Some(PanelValue::Text(text)) => serde_json::from_str(text).unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// The size of the reach is only in the panel for the mode that uses it.
pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let mode = match values.get(MODE) {
        Some(PanelValue::Choice(mode)) => mode,
        _ => NORMAL_ANGLE,
    };
    match field {
        ANGLE => mode == NORMAL_ANGLE,
        BRUSH => mode == "Brush",
        _ => true,
    }
}

/// Write the selected region into the arguments; without a click there is no region.
pub(super) fn add_region(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let seeds = input.triangle_places(REGION)?;
    if seeds.is_empty() {
        return Ok(());
    }
    let reach = match input.choice(MODE)?.as_str() {
        NORMAL_ANGLE => RegionReach::Angle(input.angle_deg(ANGLE)?),
        "Brush" => RegionReach::Radius(input.length_cm(BRUSH)?),
        _ => RegionReach::Triangle,
    };
    let steps = steps_of(input.values());
    args[REGION] = json!(MeshRegion {
        seeds,
        reach,
        steps
    });
    Ok(())
}

pub(super) fn region_of(source: SourceArgs<'_>) -> Result<Option<MeshRegion>, DomainError> {
    let Some(given) = source.args.get(REGION).filter(|it| !it.is_null()) else {
        return Ok(None);
    };
    let region = serde_json::from_value(given.clone());
    region.map(Some).map_err(|cause| {
        let label = format!("{} {given}", source.label(REGION));
        wire_err(label, format!("seeds, a reach and steps: {cause}"))
    })
}

/// The region of a feature that exists. Its places stay where they are.
pub(super) fn shown(region: &MeshRegion) -> InitialPanelValues {
    let seeds = region.seeds.iter().map(|at| fixed_point_text(*at));
    let steps = serde_json::to_string(&region.steps).unwrap_or_default();
    let (mode, size) = match region.reach {
        RegionReach::Angle(most) => (NORMAL_ANGLE, Some((ANGLE, expr_val(most, "deg")))),
        RegionReach::Radius(most) => ("Brush", Some((BRUSH, expr_val(most, "cm")))),
        RegionReach::Triangle => ("Lasso", None),
    };
    let mut shown = panel_map([
        (REGION, PanelValue::Selection(seeds.collect())),
        (MODE, PanelValue::Choice(mode.into())),
        (STEPS, PanelValue::Text(steps)),
    ]);
    shown.extend(size.map(|(field, value)| (field.to_owned(), value)));
    shown
}

#[cfg(test)]
#[path = "region_fields_tests.rs"]
mod tests;
