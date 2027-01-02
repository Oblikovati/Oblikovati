// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the surface trim, extend, and stitch tools as API arguments (#4308).
use super::panel_parts::{
    choice, number, operation, quantity, shown_choice, shown_reference, shown_surfaces, surfaces,
    toggle,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        field::note,
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
        wire_helpers::dto::body_selector_token,
    },
    kernel::body_queries::hex_key,
    surfacing::trim_extend::{ExtendMode, TrimKeepRegion},
};
use oblikovati_api::wire::featureargs::{KIND_EXTEND, KIND_STITCH, KIND_TRIM};
use serde_json::{Value, json};

const KEEP: &[(&str, &str)] = &[
    ("KeepInside", "keepInside"),
    ("KeepOutside", "keepOutside"),
    ("Divide", "divide"),
];
pub(super) const KEEP_OPTS: &[&str] = &["KeepInside", "KeepOutside", "Divide"];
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

pub(super) const TRIM_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_trim",
    title: "Trim Surface",
    collapsed: false,
    fields: &[
        surfaces("Target Surface", 1, 1),
        pick(
            "tool",
            "Cutting Plane, Edge, or Curve",
            SelectorKind::AnyEntity,
        ),
        choice("trimMode", "Keep Region", KEEP_OPTS, "KeepInside"),
    ],
}];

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

pub(super) const STITCH_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "stitch_settings",
        title: "Stitch",
        collapsed: false,
        fields: &[
            FieldBlueprint::Selector {
                id: "surfaces",
                label: "Surfaces",
                kind: SelectorKind::Body,
                min_count: 2,
                max_count: None,
            },
            quantity("tolerance", "Tolerance", Dimension::Length, "0.01 cm"),
            toggle("maintainAsSurface", "Maintain as Surface", true),
        ],
    },
    SectionBlueprint {
        id: "stitch_analyze",
        title: "Analyze",
        collapsed: false,
        fields: &[
            toggle("showEdgeConditions", "Show Edge Conditions", false),
            toggle("showNearTangent", "Show Near Tangent", false),
            note("freeEdges", "Free Edges"),
        ],
    },
];

pub(super) fn trim_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = cutting_tool(input)?;
    let targets = input.surfaces("surfaces")?;
    let [target] = targets.as_slice() else {
        return Err(input.refuse("surfaces", "one surface"));
    };
    args["targetFaceKey"] = json!(target);
    args["trimMode"] = json!(input.choice_as("trimMode", KEEP)?);
    Ok(PanelRequest::feature(KIND_TRIM, args))
}

/// A sketch curve is a sketch and an entity; a plane or an edge is one reference.
fn cutting_tool(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let tool = input.single_pick("tool")?;
    if tool.starts_with("sketch:") {
        let (sketch, number) = input.curve_number("tool", &tool)?;
        return Ok(json!({ "toolSketchIndex": sketch.index, "toolLineIndex": number }));
    }
    if tool.contains("plane/") {
        return Ok(json!({ "toolRef": tool }));
    }
    Ok(json!({ "toolRef": input.edges("tool")?[0] }))
}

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

pub(super) fn stitch_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let bodies: Vec<String> = input
        .bodies("surfaces")?
        .iter()
        .map(|key| hex_key(key))
        .collect();
    input.not_applicable(&["showEdgeConditions", "showNearTangent", "freeEdges"]);
    let args = json!({
        "targetBodyKeys": bodies,
        "tolerance": input.expression("tolerance")?,
        "maintainAsSurface": input.toggle("maintainAsSurface")?,
    });
    Ok(PanelRequest::feature(KIND_STITCH, args))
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

pub(super) fn hydrate_trim(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::TrimSurface { keep, .. }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let keep = match keep {
        TrimKeepRegion::KeepInside => "keepInside",
        TrimKeepRegion::KeepOutside => "keepOutside",
        TrimKeepRegion::Divide => "divide",
    };
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("tool", shown_tool(def)),
        ("trimMode", shown_choice(KEEP, keep)),
    ])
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

pub(super) fn hydrate_stitch(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Stitch(stitch) = def else {
        return InitialPanelValues::new();
    };
    let sources = stitch.surface_sources();
    let bodies = stitch.surfaces().iter().enumerate();
    let bodies = bodies.map(|(index, raw)| body_selector_token(sources, index, raw));
    panel_map([
        ("surfaces", sel_val(bodies.collect())),
        (
            "tolerance",
            expr_val(stitch.maximum_tolerance_mm() * 0.1, "cm"),
        ),
        (
            "maintainAsSurface",
            PanelValue::Toggle(stitch.maintain_as_surface()),
        ),
    ])
}
