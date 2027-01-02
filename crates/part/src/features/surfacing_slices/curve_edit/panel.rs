// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Edit Curve. Each operation reads its own fields; the request names the others.
use super::{
    super::{
        achieved,
        keep_source::{KEEP_ORIGINALS, keep_originals},
        panel_parts::{choice, quantity, toggle},
    },
    AXES, CurveTool, KEPT_PARTS, KIND_EDIT_CURVE, TOOLS, tool_fields, tool_request,
};
use crate::features::{
    field::{one_pick, picks},
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::{Value, json};

/// Rebuild has a panel of its own, thus it is not in the list.
const LABELS: &[&str] = &{
    let mut labels = [TOOLS[0].label; TOOLS.len() - 1];
    let mut place = 1;
    while place < labels.len() {
        labels[place] = TOOLS[place + 1].label;
        place += 1;
    }
    labels
};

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
    tool_fields::STRETCH,
    tool_fields::SECTION,
    tool_fields::TRANSFORM,
    tool_fields::TANGENT,
    tool_fields::FIT,
    tool_fields::ADD_POINTS,
];

const CURVE_FIELDS: &[FieldBlueprint] = &[
    one_pick("curve", "Curve", SelectorKind::Curve),
    picks("curves", "Curves", SelectorKind::Curve, 1, None),
    choice("operation", "Operation", LABELS, "Reverse"),
    picks("surfaces", "Surface", SelectorKind::Face, 0, Some(1)),
    picks("plane", "Plane", SelectorKind::WorkPlane, 0, Some(1)),
    quantity("distance", "Distance", Dimension::Length, "1 cm"),
    quantity("smoothing", "Smoothing", Dimension::Unitless, "0.5"),
    quantity("iterations", "Iterations", Dimension::Unitless, "10"),
    toggle("lockEnds", "Keep End Tangents", true),
    toggle("cutLoops", "Cut Curve Loops", false),
    picks("cutter", "Cutting Curve", SelectorKind::Curve, 0, Some(1)),
    choice(
        "keep",
        "Keep",
        &[KEPT_PARTS[0].0, KEPT_PARTS[1].0],
        KEPT_PARTS[0].0,
    ),
    keep_originals(true),
    toggle(tool_fields::KEEP_SOURCE, "Keep Originals", false),
    picks("second", "Second Curve", SelectorKind::Curve, 0, Some(1)),
    quantity("solution", "Solution", Dimension::Unitless, "1"),
    achieved::ROW,
    RESET,
];

/// The fields other than the curve and the operation: panel field and argument.
const FIELDS: [(&str, &str); 15] = [
    ("surfaces", "surface"),
    ("plane", "plane"),
    ("distance", "distance"),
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
    if let Some(is_shown) = tool_fields::is_shown(field, label, values) {
        return is_shown;
    }
    let tool = TOOLS.iter().find(|tool| tool.label == label);
    let argument = FIELDS.iter().find(|(shown, _)| *shown == field);
    match (tool, argument) {
        (Some(tool), Some((_, argument))) => is_read(tool, argument, values),
        _ => true,
    }
}

/// The tool reads the argument with these values: automatic directions replace the given ones.
fn is_read(tool: &CurveTool, argument: &str, values: &InitialPanelValues) -> bool {
    // A trim with one cutting curve has no plane.
    if tool.name == "trim" && argument == "plane" {
        return false;
    }
    let is_automatic = values.get("automaticDirection") != Some(&PanelValue::Toggle(false));
    tool.args.contains(&argument) && !(is_automatic && argument.starts_with("direction"))
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let tool = selected_tool(input)?;
    leave_out_others(input, tool);
    if let Some(request) = tool_request::request(input, tool)? {
        return Ok(request);
    }
    input.single_pick("curve")?;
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

/// The fields of the other tools stay without a use. Each request reads its own fields.
fn leave_out_others(input: &mut PanelInput<'_>, tool: &CurveTool) {
    input.not_applicable(&[achieved::FIELD, "curve", "curves", tool_fields::KEEP_SOURCE]);
    input.not_applicable(&tool_fields::of_others(tool.label));
    let others = FIELDS.iter().filter(|(_, arg)| !tool.args.contains(arg));
    input.not_applicable(&others.map(|(field, _)| *field).collect::<Vec<_>>());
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
        "iterations" | "solution" => json!(input.count(field)?),
        _ => json!(input.expression(field)?),
    })
}
