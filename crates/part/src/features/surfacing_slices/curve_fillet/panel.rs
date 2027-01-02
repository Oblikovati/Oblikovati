// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Curve Fillet.
use super::{
    super::{
        curve_input::shown_curve,
        panel_parts::{RESET, choice, number, quantity},
    },
    KIND_CURVE_FILLET, NORMALS, PLANES, SECTIONS, TRIMS,
};
use crate::{
    feature::surfacing_feature::CurveEditRecipe,
    features::{
        field::one_pick,
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
};
use serde_json::json;

const SHAPE: &str = "section";
const FORM_FACTOR: &str = "formFactor";
const PLANE: &str = "filletPlane";
const TRIM: &str = "trim";

pub(super) const SECTION: &[SectionBlueprint] = &[open_section(
    "curve_fillet",
    "Curve Fillet Control",
    &[
        one_pick("curve", "Curve", SelectorKind::Curve),
        one_pick("second", "Second Curve", SelectorKind::Curve),
        choice(
            SHAPE,
            "Section Type",
            &[SECTIONS[0].0, SECTIONS[1].0],
            SECTIONS[0].0,
        ),
        quantity("radius", "Center radius", Dimension::Length, "5 mm"),
        quantity(FORM_FACTOR, "Form Factor", Dimension::Unitless, "1"),
        choice(
            PLANE,
            "Fillet Plane",
            &[PLANES[0].0, PLANES[1].0, PLANES[2].0, PLANES[3].0],
            PLANES[0].0,
        ),
        choice(TRIM, "Trim Type", &[TRIMS[0].0, TRIMS[1].0], TRIMS[0].0),
        RESET,
    ],
)];

/// The fields that have no effect for the chosen section: a circular arc has no form factor.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    match values.get(SHAPE) {
        Some(PanelValue::Choice(shape)) if shape == SECTIONS[1].0 => &[FORM_FACTOR],
        _ => &[],
    }
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("curve")?;
    input.single_pick("second")?;
    let section = input.choice_as(SHAPE, &SECTIONS)?;
    let mut args = json!({
        "curve": input.curves("curve")?.remove(0),
        "second": input.curves("second")?.remove(0),
        "radius": input.expression("radius")?,
        SHAPE: section,
        PLANE: input.choice_as(PLANE, &PLANES)?,
        TRIM: input.choice_as(TRIM, &TRIMS)?,
    });
    match section {
        "tangent" => args[FORM_FACTOR] = json!(input.number(FORM_FACTOR)?),
        _ => input.not_applicable(&[FORM_FACTOR]),
    }
    Ok(PanelRequest::feature(KIND_CURVE_FILLET, args))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(round) = def else {
        return InitialPanelValues::new();
    };
    let mut shown = panel_map([
        ("curve", shown_curve(def, 0)),
        ("second", shown_curve(def, 1)),
    ]);
    shown.extend(
        round
            .curve_edit_recipe()
            .map(shown_recipe)
            .into_iter()
            .flatten(),
    );
    shown
}

fn shown_recipe(recipe: &CurveEditRecipe) -> InitialPanelValues {
    let CurveEditRecipe::Fillet {
        radius,
        trim,
        form_factor,
        plane_normal,
    } = recipe
    else {
        return InitialPanelValues::new();
    };
    let section = usize::from(form_factor.is_none());
    let plane = NORMALS.iter().position(|normal| normal == plane_normal);
    panel_map([
        ("radius", expr_val(*radius, "cm")),
        (SHAPE, choice_value(SECTIONS[section].0)),
        (FORM_FACTOR, number(form_factor.unwrap_or(1.0))),
        (PLANE, choice_value(plane.map_or("", |at| PLANES[at].0))),
        (TRIM, choice_value(TRIMS[usize::from(*trim)].0)),
    ])
}
