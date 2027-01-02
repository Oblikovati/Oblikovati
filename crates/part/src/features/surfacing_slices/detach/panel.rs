// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Detach.
use super::{
    super::{
        curve_input::shown_curve,
        keep_source::{KEEP_ORIGINALS, keep_originals, replaces_source},
        panel_parts::{RESET, choice, number, quantity, shown_surfaces},
    },
    DIRECTIONS, KIND_DETACH,
};
use crate::features::{
    field::picks,
    panel_input::{PanelInput, PanelRequest},
    shown_fields::missing_selection,
    spec::{open_section, prelude::*},
};
use serde_json::{Value, json};

const CURVE: &str = "curve";
const SURFACE: &str = "surface";
const PARAMETER: &str = "at";
const DIRECTION: &str = "direction";

pub(super) const SECTION: &[SectionBlueprint] = &[open_section(
    "detach",
    "Detach Options",
    &[
        picks(CURVE, "Curve", SelectorKind::Curve, 0, Some(1)),
        picks(SURFACE, "Surface", SelectorKind::Face, 0, Some(1)),
        quantity(PARAMETER, "Parameter", Dimension::Unitless, "0.5"),
        choice(
            DIRECTION,
            "Direction",
            &[DIRECTIONS[0].0, DIRECTIONS[1].0],
            DIRECTIONS[0].0,
        ),
        keep_originals(false),
        RESET,
    ],
)];

/// A curve has only one direction.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    match missing_selection(CURVE, values) {
        true => &[],
        false => &[DIRECTION],
    }
}

/// Why the panel cannot divide its source yet.
pub(crate) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let has = |source| !missing_selection(source, values);
    match (field, has(CURVE), has(SURFACE)) {
        (CURVE, false, false) => Some("select a curve or a surface".into()),
        (SURFACE, true, true) => Some("select a curve or a surface, not both".into()),
        _ => None,
    }
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({
        PARAMETER: input.number(PARAMETER)?,
        KEEP_ORIGINALS: input.toggle(KEEP_ORIGINALS)?,
    });
    let (key, source) = selected_source(input)?;
    args[key] = source;
    match key {
        SURFACE => args[DIRECTION] = json!(input.choice_as(DIRECTION, &DIRECTIONS)?),
        _ => input.not_applicable(&[DIRECTION]),
    }
    Ok(PanelRequest::feature(KIND_DETACH, args))
}

fn selected_source(input: &mut PanelInput<'_>) -> Result<(&'static str, Value), DomainError> {
    let curve = input.optional_pick(CURVE)?;
    let surface = input.optional_pick(SURFACE)?;
    match (curve, surface) {
        (Some(_), None) => Ok((CURVE, input.curves(CURVE)?.remove(0))),
        (None, Some(_)) => Ok((SURFACE, json!(input.surfaces(SURFACE)?.remove(0)))),
        (None, None) => Err(input.refuse(CURVE, "a curve or a surface")),
        _ => Err(input.refuse(SURFACE, "a curve or a surface, not both")),
    }
}

pub(super) fn show(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(made) = def else {
        return InitialPanelValues::new();
    };
    let Some(detach) = made.detach() else {
        return InitialPanelValues::new();
    };
    let keeps = PanelValue::Toggle(!replaces_source(made, doc));
    panel_map([
        (CURVE, shown_curve(def, 0)),
        (SURFACE, shown_surfaces(def)),
        (PARAMETER, number(detach.at)),
        (
            DIRECTION,
            choice_value(DIRECTIONS[usize::from(detach.in_v)].0),
        ),
        (KEEP_ORIGINALS, keeps),
    ])
}
