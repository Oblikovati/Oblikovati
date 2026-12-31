// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the Rail, Square, and Revolve surfaces, and their requests.
use super::{
    super::{
        curve_input::{shown_curve, shown_curves},
        panel_parts::{choice, operation, quantity, shown_choice},
    },
    KIND_RAIL, KIND_REVOLVE, KIND_SQUARE,
};
use crate::{
    feature::surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation, rail_side},
    features::{
        field::{one_pick, picks},
        panel_input::{PanelInput, PanelRequest},
        panel_values::axis_values,
        shown_fields::selected_count,
        spec::{open_section, prelude::*},
    },
    surfacing::ContinuityOrder,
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
        picks("profile", "Generation Curves", SelectorKind::Edge, 1, None),
        curve("rail1", "First Rail"),
        continuity(CONTINUITIES[0], "First Rail Continuity"),
        picks("rail2", "Second Rail", SelectorKind::Edge, 0, Some(1)),
        continuity(CONTINUITIES[1], "Second Rail Continuity"),
        CROWN,
    ],
)];

/// The arguments with the continuity on the first rail and on the second rail.
const CONTINUITIES: [&str; 2] = ["rail1Continuity", "rail2Continuity"];
const ORDERS: &[(&str, &str)] = &[
    ("G0 Position", "g0"),
    ("G1 Tangent", "g1"),
    ("G2 Curvature", "g2"),
    ("G3 Curvature", "g3"),
];

const fn continuity(id: &'static str, label: &'static str) -> FieldBlueprint {
    let names = &["G0 Position", "G1 Tangent", "G2 Curvature", "G3 Curvature"];
    choice(id, label, names, "G0 Position")
}

/// True when the rail panel shows `field`: the second continuity needs a second rail.
pub(crate) fn rail_shows(field: &str, values: &InitialPanelValues) -> bool {
    field != CONTINUITIES[1] || selected_count("rail2", values) > 0
}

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
    let has_second = input.optional_pick("rail2")?.is_some();
    let second = has_second.then(|| one_curve(input, "rail2")).transpose()?;
    let mut curves = input.curves("profile")?;
    if curves.is_empty() {
        input.single_pick("profile")?;
    }
    let mut args = json!({
        "profile": curves.remove(0),
        "rail1": one_curve(input, "rail1")?,
        "rail2": second,
        "crown": input.expression("crown")?,
    });
    if !curves.is_empty() {
        args["moreProfiles"] = json!(curves);
    }
    add_continuities(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_RAIL, args))
}

fn add_continuities(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let [first, second] = CONTINUITIES;
    args[first] = json!(input.choice_as(first, ORDERS)?);
    input.not_applicable(&[second]);
    if !args["rail2"].is_null() {
        args[second] = json!(input.choice_as(second, ORDERS)?);
    }
    Ok(())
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
    let Some(SurfacingOperation::Rail { crown, rail_2, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let has_second = rail_2.is_some();
    let curves = generation_curves(def, 2 + usize::from(has_second));
    let mut shown = panel_map([
        ("profile", curves),
        ("rail1", shown_curve(def, 1)),
        ("crown", expr_val(*crown, "cm")),
        (CONTINUITIES[0], shown_order(def, 1)),
    ]);
    if has_second {
        shown.extend(panel_map([
            ("rail2", shown_curve(def, 2)),
            (CONTINUITIES[1], shown_order(def, 2)),
        ]));
    }
    shown
}

/// The first reference and those from `rest` on; the rails are between them.
fn generation_curves(def: &PartFeatureDefinition, rest: usize) -> PanelValue {
    let PanelValue::Selection(mut curves) = shown_curves(def) else {
        return sel_val(Vec::new());
    };
    curves.drain(1.min(curves.len())..rest.min(curves.len()));
    PanelValue::Selection(curves)
}

/// The continuity on the rail at this position of the references.
fn shown_order(def: &PartFeatureDefinition, position: usize) -> PanelValue {
    let order = match def {
        PartFeatureDefinition::Surfacing(surface) => rail_order(surface, position),
        _ => None,
    };
    let name = match order {
        Some(ContinuityOrder::G1Tangent) => "g1",
        Some(ContinuityOrder::G2Curvature) => "g2",
        Some(ContinuityOrder::G3CurvatureRate) => "g3",
        _ => "g0",
    };
    shown_choice(ORDERS, name)
}

fn rail_order(surface: &SurfacingFeatureDefinition, position: usize) -> Option<ContinuityOrder> {
    let SurfacingOperation::Rail { rail_1, rail_2, .. } = surface.operation() else {
        return None;
    };
    let rail = if position == 1 {
        Some(rail_1)
    } else {
        rail_2.as_ref()
    };
    let side = rail_side(&surface.operation().build_patch().ok()?, rail?);
    let sides = &surface.boundary_options()?.constraints;
    let own = sides.iter().find(|it| it.slave_edge == side);
    own.map(|it| it.continuity)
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
