// SPDX-License-Identifier: GPL-2.0-only
//! The subdivision tools in one table: the title, the prompt, and the fields of each of them (#4405).
use super::panel::fields as f;
use crate::features::spec::{InitialPanelValues, prelude::*};
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};

/// One tool of the Edit Subdiv panel.
pub(super) struct SubdivTool {
    /// The text of the tool in the panel, and its name in the API.
    label: &'static str,
    pub(super) name: &'static str,
    title: &'static str,
    prompt: &'static str,
    /// The fields of the tool.
    pub(super) fields: &'static [&'static str],
}

const fn tool(
    [label, name]: [&'static str; 2],
    [title, prompt]: [&'static str; 2],
    fields: &'static [&'static str],
) -> SubdivTool {
    SubdivTool {
        label,
        name,
        title,
        prompt,
        fields,
    }
}

const TOOLS: [SubdivTool; 13] = [
    tool(
        ["Bevel", "bevel"],
        ["Subdiv Bevel", "Select the edges to bevel."],
        &[
            f::EDGES,
            f::OFFSET_MODE,
            f::BEVEL_WIDTH,
            f::BEVEL_SHARE,
            f::DIVISIONS,
            f::CROWN,
            f::EDGE_LOOP,
        ],
    ),
    tool(
        ["Bridge", "bridge"],
        ["Subdiv Bridge", "Select two sides to connect."],
        &[
            f::PICK_TYPE,
            f::EDGES,
            f::OTHER_EDGES,
            f::FACES,
            f::OTHER_FACES,
            f::DIVISIONS,
        ],
    ),
    tool(
        ["Crease", "crease"],
        [
            "Subdiv Crease",
            "Select the edges to crease or to make smooth.",
        ],
        &[f::EDGES, f::SHARPNESS],
    ),
    tool(
        ["Delete", "delete"],
        ["Subdiv Delete", "Select the faces to remove."],
        &[f::FACES],
    ),
    tool(
        ["Extract", "extract"],
        ["Subdiv Extract", "Select the faces to extract."],
        &[f::FACES, f::KEEP_ORIGINAL],
    ),
    tool(
        ["Extrude", "extrude"],
        ["Subdiv Extrude", "Select the faces to extrude."],
        &[f::FACES, f::EXTRUDE_DISTANCE],
    ),
    tool(
        ["Fill Hole", "fillHole"],
        ["Subdiv Fill Hole", "Select an edge of each hole to fill."],
        &[f::EDGES, f::FILL_MODE],
    ),
    tool(
        ["Insert Edge", "insertEdge"],
        [
            "Subdiv Insert Edge",
            "Select the edges beside which new edges go.",
        ],
        &[
            f::EDGES,
            f::INSERT_MODE,
            f::PICK_LOOP,
            f::EDGE_FLOW,
            f::INSERT_OFFSET,
            f::PARAMETER,
            f::PARAMETER_DISTANCE,
            f::SIDES_MODE,
        ],
    ),
    tool(
        ["Planarize Edges", "planarize"],
        [
            "Subdiv Planarize Edges",
            "Pick at least 2 edges to planarize, choose plane and projection type.",
        ],
        &[
            f::EDGES,
            f::PLANE_TYPE,
            f::PROJECTION,
            f::PLANAR_LOOP,
            f::LOCK_ENDS,
        ],
    ),
    tool(
        ["Smooth", "smooth"],
        ["Subdiv Smooth", "Select the vertices to smooth."],
        &[f::VERTICES, f::SMOOTH_MODE, f::STRENGTH],
    ),
    tool(
        ["Thicken", "thicken"],
        ["Subdiv Thicken", "Pick one or more subdivs."],
        &[f::BODIES, f::THICKNESS, f::CREASE_EDGES],
    ),
    tool(
        ["Unweld Edges", "unweld"],
        ["Subdiv Unweld Edges", "Select the edges to unweld."],
        &[f::EDGES],
    ),
    tool(
        ["Weld", "weld"],
        [
            "Subdiv Weld Tool",
            "Select the first subdivision vertex or edge to weld.",
        ],
        &[f::EDGES, f::OTHER_EDGES, f::WELD_TYPE, f::WELD_TOLERANCE],
    ),
];

/// Panel text and API name of each tool.
pub(super) const SUBDIV_TOOLS: &[(&str, &str)] = &{
    let mut names = [("", ""); TOOLS.len()];
    let mut at = 0;
    while at < TOOLS.len() {
        names[at] = (TOOLS[at].label, TOOLS[at].name);
        at += 1;
    }
    names
};

pub(super) const TOOL_LABELS: &[&str] = &{
    let mut labels = [""; TOOLS.len()];
    let mut at = 0;
    while at < TOOLS.len() {
        labels[at] = TOOLS[at].label;
        at += 1;
    }
    labels
};

/// The choice of a field, or `first` when the user did not change it.
pub(super) fn choice_or<'a>(
    values: &'a InitialPanelValues,
    field: &str,
    first: &'a str,
) -> &'a str {
    match values.get(field) {
        Some(PanelValue::Choice(choice)) => choice,
        _ => first,
    }
}

/// The tool that the panel has now. An unknown text shows the first one.
pub(super) fn chosen_tool(values: &InitialPanelValues) -> &'static SubdivTool {
    let chosen = choice_or(values, f::OPERATION, TOOLS[0].label);
    let found = TOOLS.iter().find(|tool| tool.label == chosen);
    found.unwrap_or(&TOOLS[0])
}

/// Example: `is_shown("crown", values)` is true for the tool Bevel.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is = |id, first, other| choice_or(values, id, first) == other;
    let has_effect = match field {
        f::OPERATION | f::RESET => return true,
        f::BEVEL_WIDTH => is(f::OFFSET_MODE, "Distance", "Distance"),
        f::BEVEL_SHARE => is(f::OFFSET_MODE, "Distance", "Relative"),
        f::PARAMETER => is(f::INSERT_OFFSET, "Relative", "Relative"),
        f::PARAMETER_DISTANCE => is(f::INSERT_OFFSET, "Relative", "Distance"),
        f::FACES | f::OTHER_FACES if chosen_tool(values).name == "bridge" => {
            is(f::PICK_TYPE, "Edges", "Faces")
        }
        f::EDGES | f::OTHER_EDGES => is(f::PICK_TYPE, "Edges", "Edges"),
        _ => true,
    };
    has_effect && chosen_tool(values).fields.contains(&field)
}

/// The fields that have no effect for the other values.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    let tool = chosen_tool(values).name;
    let divisions = match values.get(f::DIVISIONS) {
        Some(PanelValue::Expression(text)) => text.trim(),
        _ => "1",
    };
    match tool {
        "bevel" if divisions.parse() == Ok(1.0) => &[f::CROWN],
        "weld" if choice_or(values, f::WELD_TYPE, "To Target") != "To Tolerance" => {
            &[f::WELD_TOLERANCE]
        }
        _ => &[],
    }
}

/// The prompt of the tool; example: `prompt(values)`.
pub(crate) fn prompt(values: &InitialPanelValues) -> &'static str {
    chosen_tool(values).prompt
}

/// Give a new panel the title of its tool.
///
/// Example: `fit_panel(&mut panel, mode, values)`.
pub(crate) fn fit_panel(
    panel: &mut PropertyPanelSpec,
    mode: ToolLaunchMode,
    values: &InitialPanelValues,
) {
    if mode == ToolLaunchMode::Create {
        panel.title = chosen_tool(values).title.into();
    }
}
