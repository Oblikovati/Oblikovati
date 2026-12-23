// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the Rail, Square, and Revolve surfaces, and their requests.
use super::{
    super::{
        curve_input::shown_curve,
        panel_parts::{operation, quantity},
    },
    KIND_RAIL, KIND_REVOLVE, KIND_SQUARE,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        field::{one_pick, picks},
        panel_input::{PanelInput, PanelRequest},
        panel_values::axis_values,
        spec::{open_section, prelude::*},
    },
};
use serde_json::{Value, json};

const fn curve(id: &'static str, label: &'static str) -> FieldBlueprint {
    one_pick(id, label, SelectorKind::Edge)
}

const CROWN: FieldBlueprint = quantity("crown", "Crown", Dimension::Length, "0 cm");

pub(super) const RAIL: &[SectionBlueprint] = &[open_section(
    "rail_surface",
    "Rail Surface",
    &[
        curve("profile", "Profile"),
        curve("rail1", "First Rail"),
        picks("rail2", "Second Rail", SelectorKind::Edge, 0, Some(1)),
        CROWN,
    ],
)];

/// The arguments of the four sides; the first two are opposite.
const SIDES: [&str; 4] = ["c0", "c1", "d0", "d1"];

pub(super) const SQUARE: &[SectionBlueprint] = &[open_section(
    "square_surface",
    "Square Surface",
    &[
        curve(SIDES[0], "First Curve"),
        curve(SIDES[1], "Opposite Curve"),
        curve(SIDES[2], "First Side"),
        curve(SIDES[3], "Second Side"),
        CROWN,
    ],
)];

pub(super) const REVOLVE: &[SectionBlueprint] = &[open_section(
    "revolve_surface",
    "Revolved Surface",
    &[
        curve("profile", "Profile"),
        one_pick("axis", "Axis", SelectorKind::Axis),
        quantity("angle", "Angle", Dimension::Angle, "360 deg"),
    ],
)];

fn one_curve(input: &mut PanelInput<'_>, id: &'static str) -> Result<Value, DomainError> {
    input.single_pick(id)?;
    Ok(input.curves(id)?.remove(0))
}

pub(super) fn rail_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let second = match input.optional_pick("rail2")? {
        Some(_) => one_curve(input, "rail2")?,
        None => Value::Null,
    };
    let args = json!({
        "profile": one_curve(input, "profile")?,
        "rail1": one_curve(input, "rail1")?,
        "rail2": second,
        "crown": input.expression("crown")?,
    });
    Ok(PanelRequest::feature(KIND_RAIL, args))
}

pub(super) fn square_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({ "crown": input.expression("crown")? });
    for side in SIDES {
        args[side] = one_curve(input, side)?;
    }
    Ok(PanelRequest::feature(KIND_SQUARE, args))
}

pub(super) fn revolve_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let axis = input.axis("axis")?;
    let args = json!({
        "profile": one_curve(input, "profile")?,
        "axisOrigin": axis.origin,
        "axisDirection": axis.direction,
        "angle": input.expression("angle")?,
    });
    Ok(PanelRequest::feature(KIND_REVOLVE, args))
}

pub(super) fn show_rail(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::Rail { crown, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("profile", shown_curve(def, 0)),
        ("rail1", shown_curve(def, 1)),
        ("rail2", shown_curve(def, 2)),
        ("crown", expr_val(*crown, "cm")),
    ])
}

pub(super) fn show_square(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::Square { crown, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let mut shown = panel_map([("crown", expr_val(*crown, "cm"))]);
    for (position, side) in SIDES.into_iter().enumerate() {
        shown.extend(panel_map([(side, shown_curve(def, position))]));
    }
    shown
}

pub(super) fn show_revolve(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::Revolve {
        axis_origin,
        axis_dir,
        angle_rad,
        ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("profile", shown_curve(def, 0)),
        ("axis", axis_values(*axis_origin, *axis_dir)),
        ("angle", expr_val(angle_rad.to_degrees(), "deg")),
    ])
}
