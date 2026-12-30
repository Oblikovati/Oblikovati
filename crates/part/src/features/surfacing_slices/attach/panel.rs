// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Attach.
use super::{
    super::{
        curve_input::shown_curves,
        keep_source::{KEEP_ORIGINALS, keep_originals},
        panel_parts::{RESET, choice, number, quantity, shown_surfaces, toggle},
    },
    KIND_ATTACH, TYPES,
};
use crate::{
    feature::surfacing_feature::SurfacingFeatureDefinition,
    features::{
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
};
use serde_json::{Value, json};

const CURVES: &str = "curves";
const SURFACES: &str = "surfaces";
const TYPE: &str = "type";
const POSITION: &str = "position";
const BLEND_BIAS: &str = "blendBias";
const INSERT_SPANS: &str = "insertSpans";
const TWO_SOURCES: &str = "two curves or two surfaces";

pub(super) const SECTION: &[SectionBlueprint] = &[open_section(
    "attach",
    "Attach Options",
    &[
        picks(CURVES, "Curves", SelectorKind::Edge, 0, Some(2)),
        picks(SURFACES, "Surfaces", SelectorKind::Face, 0, Some(2)),
        choice(TYPE, "Type", &[TYPES[0].0, TYPES[1].0], TYPES[0].0),
        quantity(POSITION, "Position", Dimension::Length, "0.1 mm"),
        quantity(BLEND_BIAS, "Blend Bias", Dimension::Unitless, "0"),
        toggle(INSERT_SPANS, "Insert Spans", false),
        keep_originals(false),
        RESET,
    ],
)];

/// The fields that change only a blend.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    match values.get(TYPE) {
        Some(PanelValue::Choice(joint)) if joint == TYPES[1].0 => &[BLEND_BIAS, INSERT_SPANS],
        _ => &[],
    }
}

/// Why the panel cannot join its sources yet.
pub(crate) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let count = |source| match values.get(source) {
        Some(PanelValue::Selection(items)) => items.len(),
        _ => 0,
    };
    let other = match field {
        CURVES => SURFACES,
        SURFACES => CURVES,
        _ => return None,
    };
    match (count(field), count(other)) {
        (0, 0) if field == CURVES => Some(format!("select {TWO_SOURCES}")),
        (1, 0) => Some("select one more".into()),
        (1.., 1..) => Some(format!("select {TWO_SOURCES}, not both kinds")),
        _ => None,
    }
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let joint = input.choice_as(TYPE, &TYPES)?;
    let mut args = json!({
        TYPE: joint,
        POSITION: input.expression(POSITION)?,
        KEEP_ORIGINALS: input.toggle(KEEP_ORIGINALS)?,
    });
    for (key, source) in selected_sources(input)? {
        args[key] = source;
    }
    match joint {
        "blend" => {
            args[BLEND_BIAS] = json!(input.number(BLEND_BIAS)?);
            args[INSERT_SPANS] = json!(input.toggle(INSERT_SPANS)?);
        }
        _ => input.not_applicable(&[BLEND_BIAS, INSERT_SPANS]),
    }
    Ok(PanelRequest::feature(KIND_ATTACH, args))
}

fn selected_sources(input: &mut PanelInput<'_>) -> Result<Vec<(&'static str, Value)>, DomainError> {
    let counts = (input.picks(CURVES)?.len(), input.picks(SURFACES)?.len());
    let (keys, sources) = match counts {
        (2, 0) => (["curve", "secondCurve"], input.curves(CURVES)?),
        (0, 2) => {
            let surfaces = input.surfaces(SURFACES)?.into_iter().map(Value::from);
            (["surface", "secondSurface"], surfaces.collect())
        }
        (0, _) => return Err(input.refuse(SURFACES, TWO_SOURCES)),
        _ => return Err(input.refuse(CURVES, TWO_SOURCES)),
    };
    Ok(keys.into_iter().zip(sources).collect())
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(made) = def else {
        return InitialPanelValues::new();
    };
    let mut shown = shown_recipe(made);
    shown.extend(panel_map([
        (CURVES, shown_curves(def)),
        (SURFACES, shown_surfaces(def)),
    ]));
    shown
}

fn shown_recipe(made: &SurfacingFeatureDefinition) -> InitialPanelValues {
    let Some(attach) = made.attach() else {
        return InitialPanelValues::new();
    };
    let joint = TYPES[usize::from(attach.blend_bias.is_none())].0;
    panel_map([
        (TYPE, choice_value(joint)),
        (POSITION, expr_val(attach.position, "cm")),
        (BLEND_BIAS, number(attach.blend_bias.unwrap_or(0.0))),
        (INSERT_SPANS, PanelValue::Toggle(attach.insert_spans)),
        (
            KEEP_ORIGINALS,
            PanelValue::Toggle(made.replaced_source().is_none()),
        ),
    ])
}
