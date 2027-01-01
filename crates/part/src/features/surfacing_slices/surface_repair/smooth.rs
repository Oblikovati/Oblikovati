// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Smooth in the Edit Mesh panel: what stays, how far a vertex moves, and where (#4405).
use super::{region_fields as region, result_map, wire_add::above_zero};
use crate::{
    features::{
        field::{note, quantity, size, toggle},
        panel_input::PanelInput,
        spec::{InitialPanelValues, prelude::*},
        surfacing_slices::source_args::SourceArgs,
    },
    surfacing::mesh::{SmoothLimits, TriangleMesh, greatest_travel},
};
use serde_json::{Value, json};

const FEATURES: &str = "preserveFeatures";
const RADIUS: &str = "radius";
const BORDERS: &str = "fixBoundaries";
pub(super) const GREATEST: &str = "greatestMovement";
const RESTRICT: &str = "restrict";
const TRAVEL: &str = "maxMovement";

pub(super) const FIELDS: &[&str] = &[
    FEATURES,
    RADIUS,
    BORDERS,
    "passes",
    "strength",
    result_map::SHOW,
    result_map::AUTO_RAMP,
    result_map::RAMP,
    result_map::ACCEPTABLE,
    GREATEST,
    RESTRICT,
    TRAVEL,
    region::REGION,
    region::MODE,
    region::ANGLE,
    region::BRUSH,
    "done",
];
pub(super) const RESULTS: &[&str] = &[GREATEST];
/// The arguments of the operation.
pub(super) const KEYS: &[&str] = &[
    "passes",
    "strength",
    FEATURES,
    RADIUS,
    BORDERS,
    TRAVEL,
    region::REGION,
];

pub(super) const ROWS: &[FieldBlueprint] = &[
    toggle(FEATURES, "Preserve Features", true),
    size(RADIUS, "Radius", Dimension::Length, "5 mm"),
    toggle(BORDERS, "Fix Boundaries", true),
    quantity("passes", "Number of Iterations", Dimension::Unitless, "4"),
    quantity("strength", "Strength", Dimension::Unitless, "0.5"),
    note(GREATEST, "Greatest"),
    toggle(RESTRICT, "Restrict", false),
    size(TRAVEL, "Maximum Permitted", Dimension::Length, "1 mm"),
];

pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        TRAVEL => values.get(RESTRICT) == Some(&PanelValue::Toggle(true)),
        _ if result_map::SETTINGS.contains(&field) => result_map::is_on(values),
        _ => region::is_shown(field, values),
    }
}

/// Write the settings of the panel into the arguments. The radius has an effect only at the limit of
/// a region.
pub(super) fn add_settings(
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<(), DomainError> {
    args["passes"] = json!(input.count("passes")?);
    args["strength"] = json!(input.number("strength")?);
    args[FEATURES] = json!(input.toggle(FEATURES)?);
    args[BORDERS] = json!(input.toggle(BORDERS)?);
    if input.toggle(RESTRICT)? {
        args[TRAVEL] = json!(input.expression(TRAVEL)?);
    }
    region::add_region(input, args)?;
    if args.get(region::REGION).is_some() {
        args[RADIUS] = json!(input.expression(RADIUS)?);
    }
    Ok(())
}

/// A recipe from before has none of these arguments: the border stays, and all other vertices move.
pub(super) fn limits(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<SmoothLimits, DomainError> {
    let travel = source.text(TRAVEL);
    let travel = travel.map(|_| above_zero(doc, source, (TRAVEL, 0.1)));
    Ok(SmoothLimits {
        frees_border: !source.switch(BORDERS, true)?,
        keeps_features: source.switch(FEATURES, false)?,
        most_travel: travel.transpose()?,
        region: region::region_of(source)?,
        feather: source.length_or(doc, RADIUS, 0.0)?,
    })
}

/// The settings of a feature that exists.
pub(super) fn shown(limits: &SmoothLimits) -> InitialPanelValues {
    let mut shown = panel_map([
        (FEATURES, PanelValue::Toggle(limits.keeps_features)),
        (BORDERS, PanelValue::Toggle(!limits.frees_border)),
        (RESTRICT, PanelValue::Toggle(limits.most_travel.is_some())),
    ]);
    if let Some(travel) = limits.most_travel {
        shown.insert(TRAVEL.into(), expr_val(travel, "cm"));
    }
    if let Some(own) = &limits.region {
        shown.extend(region::shown(own));
        shown.insert(RADIUS.into(), expr_val(limits.feather, "cm"));
    }
    shown
}

/// The largest movement of a vertex.
///
/// Example: `result_lines(&source, &smoothed)` is `["Greatest: 0.0420 mm"]`.
pub(super) fn result_lines(source: &TriangleMesh, smoothed: &TriangleMesh) -> Vec<String> {
    let greatest = 10.0 * greatest_travel(source, smoothed);
    vec![format!("Greatest: {greatest:.4} mm")]
}

#[cfg(test)]
#[path = "smooth_tests.rs"]
mod tests;
