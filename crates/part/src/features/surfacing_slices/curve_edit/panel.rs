// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Edit Curve. Each operation reads its own fields; the request names the others.
use super::{
    super::{
        curve_input::shown_curve,
        panel_parts::{choice, number, quantity, shown_reference, shown_surfaces, toggle},
    },
    CurveTool, KIND_EDIT_CURVE, TOOLS, edited_curve,
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation,
    },
    features::{
        field::{one_pick, picks},
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
};
use serde_json::{Value, json};

const LABELS: &[&str] = &[
    TOOLS[0].label,
    TOOLS[1].label,
    TOOLS[2].label,
    TOOLS[3].label,
    TOOLS[4].label,
    TOOLS[5].label,
    TOOLS[6].label,
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "edit_curve",
    "Edit Curve",
    &[
        one_pick("curve", "Curve", SelectorKind::Edge),
        choice("operation", "Operation", LABELS, "Reverse"),
        picks("second", "Second Curve", SelectorKind::Edge, 0, Some(1)),
        picks("surfaces", "Surface", SelectorKind::Face, 0, Some(1)),
        picks("plane", "Plane", SelectorKind::WorkPlane, 0, Some(1)),
        quantity("distance", "Distance", Dimension::Length, "1 cm"),
        quantity("radius", "Radius", Dimension::Length, "1 cm"),
        quantity("degree", "Degree", Dimension::Unitless, "3"),
        quantity("spans", "Spans", Dimension::Unitless, "4"),
        quantity("smoothing", "Smoothing", Dimension::Unitless, "0.5"),
        quantity("iterations", "Iterations", Dimension::Unitless, "10"),
        toggle("lockEnds", "Keep End Tangents", true),
    ],
)];

/// The fields other than the curve and the operation: panel field and argument.
const FIELDS: [(&str, &str); 10] = [
    ("second", "second"),
    ("surfaces", "surface"),
    ("plane", "plane"),
    ("distance", "distance"),
    ("radius", "radius"),
    ("degree", "degree"),
    ("spans", "spans"),
    ("smoothing", "smoothing"),
    ("iterations", "iterations"),
    ("lockEnds", "lockEnds"),
];

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let tool = selected_tool(input)?;
    input.single_pick("curve")?;
    let mut args = json!({
        "curve": input.curves("curve")?.remove(0),
        "operation": tool.name,
    });
    for (field, arg) in FIELDS {
        match tool.args.contains(&arg) {
            true => args[arg] = field_value(input, field)?,
            false => input.not_applicable(&[field]),
        }
    }
    Ok(PanelRequest::feature(KIND_EDIT_CURVE, args))
}

fn selected_tool(input: &mut PanelInput<'_>) -> Result<&'static CurveTool, DomainError> {
    let label = input.choice("operation")?;
    let found = TOOLS.iter().find(|tool| tool.label == label);
    found.ok_or_else(|| input.refuse("operation", "an operation of the list"))
}

fn field_value(input: &mut PanelInput<'_>, field: &'static str) -> Result<Value, DomainError> {
    Ok(match field {
        "second" => {
            input.single_pick(field)?;
            input.curves(field)?.remove(0)
        }
        "surfaces" => json!(input.surfaces(field)?.remove(0)),
        "plane" => json!(input.optional_pick(field)?),
        "lockEnds" => json!(input.toggle(field)?),
        "smoothing" => json!(input.number(field)?),
        "degree" | "spans" | "iterations" => json!(input.count(field)?),
        _ => json!(input.expression(field)?),
    })
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(edited) = edited_curve(def) else {
        return InitialPanelValues::new();
    };
    let references = edited.input_refs().face_refs.iter();
    let plane = references.filter_map(shown_reference).collect();
    let mut shown = panel_map([
        ("curve", shown_curve(def, 0)),
        ("second", shown_curve(def, 1)),
        ("surfaces", shown_surfaces(def)),
        ("plane", sel_val(plane)),
        ("operation", choice_value(shown_tool(edited))),
    ]);
    shown.extend(shown_sizes(edited.curve_edit_recipe()));
    shown
}

/// A curve of a different tool shows no operation, and the edit then refuses the feature.
fn shown_tool(edited: &SurfacingFeatureDefinition) -> &'static str {
    let SurfacingOperation::Curve3D { kind, .. } = edited.operation() else {
        return "";
    };
    match kind {
        SurfacingCurveKind::ReverseCurve => "Reverse",
        SurfacingCurveKind::RebuildCurve => "Rebuild",
        SurfacingCurveKind::FairCurve => "Fair",
        SurfacingCurveKind::PlanarizeCurve => "Planarize",
        SurfacingCurveKind::OffsetCurve => "Offset",
        SurfacingCurveKind::CurveFillet => "Fillet",
        SurfacingCurveKind::ProjectedCurve => "Project",
        _ => "",
    }
}

fn shown_fair_sizes(smoothing_factor: f64, iterations: usize, lock: bool) -> InitialPanelValues {
    panel_map([
        ("smoothing", number(smoothing_factor)),
        ("iterations", number(iterations as f64)),
        ("lockEnds", PanelValue::Toggle(lock)),
    ])
}

fn shown_sizes(recipe: Option<&CurveEditRecipe>) -> InitialPanelValues {
    match recipe {
        Some(CurveEditRecipe::Rebuild { degree, spans }) => panel_map([
            ("degree", number(*degree as f64)),
            ("spans", number(*spans as f64)),
        ]),
        Some(CurveEditRecipe::Fair {
            smoothing_factor,
            iterations,
            lock_end_tangents,
        }) => shown_fair_sizes(*smoothing_factor, *iterations, *lock_end_tangents),
        Some(CurveEditRecipe::Offset { distance }) => {
            panel_map([("distance", expr_val(*distance, "cm"))])
        }
        Some(CurveEditRecipe::Fillet { radius }) => {
            panel_map([("radius", expr_val(*radius, "cm"))])
        }
        _ => InitialPanelValues::new(),
    }
}
