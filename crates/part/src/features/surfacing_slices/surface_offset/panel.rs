// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the surface offset.
use super::{
    super::{
        achieved,
        panel_parts::{
            choice, number, operation, quantity, shown_choice, shown_surfaces, surfaces, toggle,
        },
    },
    DEGREES, EDGE_ACCURACY, EXPLICIT, FLIPS, MIN_SPAN, MODE, MODES, SHRINK, SPANS, STRUCTURE,
    TOLERANCE,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
    surfacing::advanced_ops::{OffsetMode, OffsetRecipe},
};
use oblikovati_api::wire::featureargs::KIND_SURFACE_OFFSET;
use serde_json::json;

const MODE_TEXTS: &[&str] = &[MODES[0].0, MODES[1].0, MODES[2].0, MODES[3].0];

const FIELDS: &[FieldBlueprint] = &[
    surfaces("Surface", 1, 1),
    choice(MODE, "Offset Mode", MODE_TEXTS, MODES[0].0),
    quantity("distance", "Distance", Dimension::Length, "1.0 cm"),
    toggle(FLIPS, "Flip Offset", false),
    quantity(
        TOLERANCE,
        "Deviation Tolerance",
        Dimension::Length,
        "0.1 mm",
    ),
    quantity(MIN_SPAN, "Min. Span Length", Dimension::Length, "0.1 mm"),
    quantity(DEGREES[0], "Degree U", Dimension::Unitless, "3"),
    quantity(DEGREES[1], "Degree V", Dimension::Unitless, "3"),
    quantity(SPANS[0], "Spans U", Dimension::Unitless, "1"),
    quantity(SPANS[1], "Spans V", Dimension::Unitless, "1"),
    toggle(SHRINK, "Shrink to Trim", true),
    toggle(EDGE_ACCURACY, "Edge Accuracy", false),
    achieved::ROW,
];

pub(in super::super) const SECTIONS: &[SectionBlueprint] =
    &[open_section("surface_offset", "Surface Offset", FIELDS)];

/// Only the automatic mode has a tolerance, and only the explicit mode has a structure.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let has_mode = |(text, _): (&str, &str)| match values.get(MODE) {
        Some(PanelValue::Choice(chosen)) => chosen == text,
        _ => text == MODES[0].0,
    };
    match field {
        achieved::FIELD => achieved::is_shown(field, values),
        TOLERANCE | MIN_SPAN => has_mode(MODES[0]),
        _ if DEGREES.contains(&field) || SPANS.contains(&field) => has_mode(MODES[2]),
        _ => true,
    }
}

pub(in super::super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice_as(MODE, MODES)?;
    let mut args = json!({
        "surfaceKeys": input.surfaces("surfaces")?,
        "distance": input.expression("distance")?,
        (MODE): mode,
        (FLIPS): [input.toggle(FLIPS)?],
        (SHRINK): input.toggle(SHRINK)?,
        (EDGE_ACCURACY): input.toggle(EDGE_ACCURACY)?,
    });
    input.not_applicable(&[TOLERANCE, MIN_SPAN, achieved::FIELD]);
    input.not_applicable(&[DEGREES[0], DEGREES[1], SPANS[0], SPANS[1]]);
    add_mode_sizes(input, mode, &mut args)?;
    Ok(PanelRequest::feature(KIND_SURFACE_OFFSET, args))
}

/// The sizes that only one mode has.
fn add_mode_sizes(
    input: &mut PanelInput<'_>,
    mode: &str,
    args: &mut Value,
) -> Result<(), DomainError> {
    if mode == MODES[0].1 {
        for key in [TOLERANCE, MIN_SPAN] {
            args[key] = json!(input.expression(key)?);
        }
    }
    if mode == MODES[2].1 {
        args[STRUCTURE] = structure(input)?;
    }
    Ok(())
}

fn structure(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let mut structure = json!({ (EXPLICIT): true });
    for field in DEGREES.into_iter().chain(SPANS) {
        structure[field] = json!(input.count(field)?);
    }
    Ok(structure)
}

pub(in super::super) fn hydrate(
    def: &PartFeatureDefinition,
    _: &PartDocument,
) -> InitialPanelValues {
    let Some(SurfacingOperation::SurfaceOffset {
        distance, recipe, ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    let mut shown = shown_mode(recipe);
    shown.extend(panel_map([
        ("surfaces", shown_surfaces(def)),
        ("distance", expr_val(*distance, "cm")),
        (FLIPS, PanelValue::Toggle(recipe.flipped)),
        (SHRINK, PanelValue::Toggle(!recipe.full_surface)),
        (EDGE_ACCURACY, PanelValue::Toggle(recipe.edge_accuracy)),
    ]));
    shown
}

fn shown_mode(recipe: &OffsetRecipe) -> InitialPanelValues {
    let named = |name| (MODE, shown_choice(MODES, name));
    match recipe.effective_mode() {
        OffsetMode::CvOffset => panel_map([named("cvOffset")]),
        OffsetMode::Original => panel_map([named("original")]),
        OffsetMode::Explicit { degrees, spans } => shown_structure(degrees, spans),
        OffsetMode::Automatic {
            tolerance,
            min_span,
        } => panel_map([
            named("automatic"),
            (TOLERANCE, expr_val(10.0 * tolerance, "mm")),
            (MIN_SPAN, expr_val(10.0 * min_span, "mm")),
        ]),
    }
}

fn shown_structure(degrees: [usize; 2], spans: [usize; 2]) -> InitialPanelValues {
    panel_map([
        (MODE, shown_choice(MODES, "explicit")),
        (DEGREES[0], number(degrees[0] as f64)),
        (DEGREES[1], number(degrees[1] as f64)),
        (SPANS[0], number(spans[0] as f64)),
        (SPANS[1], number(spans[1] as f64)),
    ])
}
