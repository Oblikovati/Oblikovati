// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the surface extend tool as API arguments (#4308).
use super::panel_parts::{
    choice, number, operation, quantity, shown_choice, shown_reference, toggle,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
    },
    surfacing::trim_extend::ExtendMode,
};
use oblikovati_api::wire::featureargs::KIND_EXTEND;
use serde_json::json;

const EXTEND_MODES: &[(&str, &str)] = &[
    ("Linear", "linear"),
    ("Extrapolate", "extrapolate"),
    ("Circular", "circular"),
    ("AlongEdge", "alongEdge"),
];
pub(super) const EXTEND_MODE_OPTS: &[&str] = &["Linear", "Extrapolate", "Circular", "AlongEdge"];

const fn pick(id: &'static str, label: &'static str, kind: SelectorKind) -> FieldBlueprint {
    FieldBlueprint::Selector {
        id,
        label,
        kind,
        min_count: 1,
        max_count: Some(1),
    }
}

pub(super) const EXTEND_EXTENT_OPTS: &[&str] = &["Distance", "Percentage", "To"];

pub(super) const EXTEND_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_extend",
    title: "Surface Extend",
    collapsed: false,
    fields: &[
        pick("edges", "Boundary Edge", SelectorKind::Edge),
        choice("extent", "Extent", EXTEND_EXTENT_OPTS, "Distance"),
        quantity("distance", "Distance", Dimension::Length, "1.5 cm"),
        quantity("percent", "Percentage", Dimension::Unitless, "25"),
        FieldBlueprint::Selector {
            id: "target",
            label: "Termination",
            kind: SelectorKind::AnyEntity,
            min_count: 0,
            max_count: Some(1),
        },
        choice("extendMode", "Extend Mode", EXTEND_MODE_OPTS, "Linear"),
        toggle("merge", "Merge with Surface", false),
    ],
}];

pub(super) fn extend_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let edges = input.edges("edges")?;
    let [edge] = edges.as_slice() else {
        return Err(input.refuse("edges", "one edge"));
    };
    let (length, unused) = extend_length_field(input)?;
    input.not_applicable(&["target", unused]);
    let args = json!({
        "edgeRef": edge,
        length: input.expression(length)?,
        "extendMode": input.choice_as("extendMode", EXTEND_MODES)?,
        "merge": input.toggle("merge")?,
    });
    Ok(PanelRequest::feature(KIND_EXTEND, args))
}

/// The field that gives the length of the extension, and the one without an effect.
fn extend_length_field(
    input: &mut PanelInput<'_>,
) -> Result<(&'static str, &'static str), DomainError> {
    match input.choice("extent")?.as_ref() {
        "Distance" => Ok(("distance", "percent")),
        "Percentage" => Ok(("percent", "distance")),
        _ => {
            let _ = input.single_pick("target")?;
            Err(input.refuse("target", "Distance or Percentage extent"))
        }
    }
}

/// The cutting plane, edge, or curve; nothing for a plane without a reference.
pub(super) fn shown_tool(def: &PartFeatureDefinition) -> PanelValue {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return sel_val(Vec::new());
    };
    let refs = surface.input_refs();
    let mut tools = refs.face_refs.iter().chain(&refs.sketch_curve_refs);
    sel_val(tools.find_map(shown_reference).into_iter().collect())
}

fn extend_mode_name(mode: ExtendMode) -> &'static str {
    match mode {
        ExtendMode::Linear => "linear",
        ExtendMode::Extrapolate => "extrapolate",
        ExtendMode::Circular => "circular",
        ExtendMode::AlongEdge => "alongEdge",
        ExtendMode::Merge => "merge",
    }
}

pub(super) fn hydrate_extend(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::ExtendSurface {
        distance,
        percent,
        mode,
        merge,
        ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    let mut shown = extend_panel_values(def, *mode, *merge);
    shown.extend(extend_length_values(*distance, *percent));
    shown
}

fn extend_length_values(distance: Option<f64>, percent: Option<f64>) -> [(String, PanelValue); 2] {
    let (extent, field, value) = match (distance, percent) {
        (_, Some(percent)) => ("Percentage", "percent", number(percent)),
        (length, None) => (
            "Distance",
            "distance",
            expr_val(length.unwrap_or(0.0), "cm"),
        ),
    };
    [
        ("extent".into(), PanelValue::Choice(extent.into())),
        (field.into(), value),
    ]
}

fn extend_panel_values(
    def: &PartFeatureDefinition,
    mode: ExtendMode,
    merge: bool,
) -> InitialPanelValues {
    panel_map([
        ("edges", shown_tool(def)),
        ("target", sel_val(Vec::new())),
        (
            "extendMode",
            shown_choice(EXTEND_MODES, extend_mode_name(mode)),
        ),
        ("merge", PanelValue::Toggle(merge)),
    ])
}
