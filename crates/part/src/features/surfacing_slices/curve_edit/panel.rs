// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Edit Curve. Each operation reads its own fields; the request names the others.
use super::{
    super::{
        achieved,
        keep_source::{KEEP_ORIGINALS, keep_originals},
        panel_parts::{choice, quantity, toggle},
    },
    AXES, CurveTool, KEPT_PARTS, KIND_EDIT_CURVE, TOOLS,
};
use crate::features::{
    field::{one_pick, picks},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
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
    TOOLS[7].label,
    TOOLS[8].label,
];

const AXIS_LABELS: &[&str] = &[AXES[0].0, AXES[1].0, AXES[2].0];

/// Reset keeps the operation, because a command of the ribbon chose it.
const RESET: FieldBlueprint = FieldBlueprint::Button {
    id: "reset",
    label: "Reset",
    press: |values| {
        values.retain(|field, value| {
            field == "operation" || matches!(value, PanelValue::Selection(_))
        });
    },
};

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section("edit_curve", "Edit Curve", CURVE_FIELDS),
    open_section(
        "combine",
        "Combine Curves Options",
        &[
            toggle("automaticDirection", "Automatic Direction", true),
            choice("direction1", "Direction of Curve", AXIS_LABELS, AXES[2].0),
            choice(
                "direction2",
                "Direction of Second Curve",
                AXIS_LABELS,
                AXES[1].0,
            ),
        ],
    ),
];

const CURVE_FIELDS: &[FieldBlueprint] = &[
    one_pick("curve", "Curve", SelectorKind::Edge),
    choice("operation", "Operation", LABELS, "Reverse"),
    picks("surfaces", "Surface", SelectorKind::Face, 0, Some(1)),
    picks("plane", "Plane", SelectorKind::WorkPlane, 0, Some(1)),
    quantity("distance", "Distance", Dimension::Length, "1 cm"),
    quantity("degree", "Degree", Dimension::Unitless, "3"),
    quantity("spans", "Spans", Dimension::Unitless, "4"),
    quantity("smoothing", "Smoothing", Dimension::Unitless, "0.5"),
    quantity("iterations", "Iterations", Dimension::Unitless, "10"),
    toggle("lockEnds", "Keep End Tangents", true),
    toggle("cutLoops", "Cut Curve Loops", false),
    picks("cutter", "Cutting Curve", SelectorKind::Edge, 0, Some(1)),
    choice(
        "keep",
        "Keep",
        &[KEPT_PARTS[0].0, KEPT_PARTS[1].0],
        KEPT_PARTS[0].0,
    ),
    keep_originals(true),
    picks("second", "Second Curve", SelectorKind::Edge, 0, Some(1)),
    quantity("solution", "Solution", Dimension::Unitless, "1"),
    achieved::ROW,
    RESET,
];

/// The fields other than the curve and the operation: panel field and argument.
const FIELDS: [(&str, &str); 17] = [
    ("surfaces", "surface"),
    ("plane", "plane"),
    ("distance", "distance"),
    ("degree", "degree"),
    ("spans", "spans"),
    ("smoothing", "smoothing"),
    ("iterations", "iterations"),
    ("lockEnds", "lockEnds"),
    ("cutLoops", "cutLoops"),
    ("cutter", "cutter"),
    ("keep", "keep"),
    (KEEP_ORIGINALS, KEEP_ORIGINALS),
    ("second", "second"),
    ("automaticDirection", "automaticDirection"),
    ("direction1", "direction1"),
    ("direction2", "direction2"),
    ("solution", "solution"),
];

/// The panel shows only the fields that the operation reads.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    if !achieved::is_shown(field, values) {
        return false;
    }
    let label = match values.get("operation") {
        Some(PanelValue::Choice(label)) => label,
        _ => TOOLS[0].label,
    };
    let tool = TOOLS.iter().find(|tool| tool.label == label);
    let argument = FIELDS.iter().find(|(shown, _)| *shown == field);
    match (tool, argument) {
        (Some(tool), Some((_, argument))) => is_read(tool, argument, values),
        _ => true,
    }
}

/// The tool reads the argument with these values: automatic directions replace the given ones.
fn is_read(tool: &CurveTool, argument: &str, values: &InitialPanelValues) -> bool {
    let is_automatic = values.get("automaticDirection") != Some(&PanelValue::Toggle(false));
    tool.args.contains(&argument) && !(is_automatic && argument.starts_with("direction"))
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let tool = selected_tool(input)?;
    input.single_pick("curve")?;
    input.not_applicable(&[achieved::FIELD]);
    let mut args = json!({
        "curve": input.curves("curve")?.remove(0),
        "operation": tool.name,
    });
    let values = input.values().clone();
    for (field, arg) in FIELDS {
        match is_read(tool, arg, &values) {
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
        "surfaces" => json!(input.surfaces(field)?.remove(0)),
        "plane" => json!(input.optional_pick(field)?),
        "lockEnds" | "cutLoops" | "automaticDirection" | KEEP_ORIGINALS => {
            json!(input.toggle(field)?)
        }
        "direction1" | "direction2" => json!(input.choice_as(field, &AXES)?),
        "cutter" | "second" => {
            input.single_pick(field)?;
            input.curves(field)?.remove(0)
        }
        "keep" => json!(input.choice_as(field, &KEPT_PARTS)?),
        "smoothing" => json!(input.number(field)?),
        "degree" | "spans" | "iterations" | "solution" => json!(input.count(field)?),
        _ => json!(input.expression(field)?),
    })
}
