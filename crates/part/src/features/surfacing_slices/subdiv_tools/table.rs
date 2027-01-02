// SPDX-License-Identifier: GPL-2.0-only
//! The subdivision tools in one table: the title, the prompt, and the fields of each of them (#4405).
use super::{panel::fields as f, wire_add::keys as k};
use crate::features::{
    shown_fields::missing_selection,
    spec::{InitialPanelValues, prelude::*},
};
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

/// The arguments of all tools.
const COMMON_ARGS: [&str; 4] = [k::OPERATION, k::BODIES, k::KEEP_ORIGINAL, k::PIECE];

/// The other arguments that each operation reads.
const OWN_ARGS: [(&str, &[&str]); 17] = [
    (
        "alignToCurve",
        &[
            k::PICKS,
            k::ALIGN_TARGET,
            k::ALIGN,
            k::APPROXIMATION,
            k::PROJECTION,
            k::DIRECTION,
            k::DISTRIBUTION,
            k::RANGE[0],
            k::RANGE[1],
        ],
    ),
    (
        "alignToSurface",
        &[
            k::PICKS,
            k::ALIGN_TARGET,
            k::ALIGN,
            k::APPROXIMATION,
            k::PROJECTION,
        ],
    ),
    (
        "bevel",
        &[
            k::PICKS,
            k::DISTANCE,
            k::SHARE,
            k::DIVISIONS,
            k::CROWN,
            k::EDGE_LOOP,
        ],
    ),
    (
        "bridge",
        &[
            k::PICKS,
            k::OTHER_PICKS,
            k::BRIDGES_FACES,
            k::DIVISIONS,
            k::ROTATION,
            k::FLIPS[0],
            k::FLIPS[1],
            k::BRIDGE_PROFILE,
            k::PATH,
        ],
    ),
    ("crease", &[k::PICKS, k::SHARPNESS, k::EDGE_LOOP]),
    ("cut", &[k::CUT_PATH]),
    ("delete", &[k::PICKS]),
    ("extract", &[k::PICKS]),
    (
        "extrude",
        &[
            k::PICKS,
            k::OTHER_PICKS,
            k::DISTANCE,
            k::DIRECTION_TYPE,
            k::DIRECTION,
            k::WELD_TOGETHER,
            k::AS_NEW_BODIES,
        ],
    ),
    ("fillHole", &[k::PICKS, k::SINGLE_FACE, k::EDGE_LOOP]),
    (
        "insertEdge",
        &[
            k::PICKS,
            k::SHARE,
            k::DISTANCE,
            k::BOTH_SIDES,
            k::EDGE_FLOW,
            k::CROSSES,
            k::ONE_FACE,
            k::EDGE_LOOP,
        ],
    ),
    (
        "planarize",
        &[k::PICKS, k::NORMAL, k::ADAPTIVE, k::LOCK_ENDS, k::EDGE_LOOP],
    ),
    ("smooth", &[k::PICKS, k::MODE, k::STRENGTH]),
    ("symmetryAlign", &[k::TOLERANCE, k::PLANE]),
    ("thicken", &[k::DISTANCE, k::CREASE_EDGES]),
    ("unweld", &[k::PICKS, k::EDGE_LOOP]),
    ("weld", &[k::PICKS, k::OTHER_PICKS, k::MODE, k::TOLERANCE]),
];

/// The arguments that an operation reads. All others have no function for it, thus the host refuses
/// them.
pub(super) fn args_of(operation: &str) -> Vec<&'static str> {
    let own = OWN_ARGS.iter().find(|(name, _)| *name == operation);
    [&COMMON_ARGS[..], own.map_or(&[], |(_, args)| args)].concat()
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

const TOOLS: [SubdivTool; 17] = [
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
        ["Align to Curve", "alignToCurve"],
        [
            "Subdiv Align To Curve",
            "Pick at least 3 CVs, then select action to perform.",
        ],
        &[
            f::VERTICES,
            f::CURVE,
            f::ALIGN,
            f::CURVE_PROJECTION,
            f::DISTRIBUTION,
            f::MODIFY_RANGE,
            f::RANGE_START,
            f::RANGE_END,
        ],
    ),
    tool(
        ["Align to Surface", "alignToSurface"],
        [
            "Subdiv Align To Surface",
            "Pick at least 3 CVs, then select action to perform.",
        ],
        &[
            f::VERTICES,
            f::SURFACE,
            f::ALIGN,
            f::APPROXIMATION,
            f::SURFACE_PROJECTION,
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
            f::ROTATION,
            f::FLIP_1,
            f::FLIP_2,
            f::PATH,
            f::PROFILE,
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
        ["Cut", "cut"],
        [
            "Subdiv Cut",
            "Select the places on the edges where the cut goes.",
        ],
        &[f::CUT_POINTS],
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
        ["Subdiv Extrude", "Select the faces or edges to extrude."],
        &[
            f::EXTRUDE_TYPE,
            f::FACES,
            f::EDGES,
            f::EXTRUDE_DISTANCE,
            f::DIRECTION_TYPE,
            f::DIRECTION_AXIS,
            f::DIRECTION_VECTOR,
            f::WELD_TOGETHER,
            f::AS_NEW_BODIES,
        ],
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
        ["Symmetry Align", "symmetryAlign"],
        [
            "Subdiv Symmetry Align",
            "Select the half bodies to align to the symmetry plane.",
        ],
        &[f::BODIES, f::SEAM_TOLERANCE, f::SYMMETRY_PLANE],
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
    if [f::OPERATION, f::RESET].contains(&field) {
        return true;
    }
    let tool = chosen_tool(values);
    let has_effect = match tool.name {
        "bridge" => bridge_shows(field, values),
        "extrude" => extrude_shows(field, values),
        _ => offset_shows(field, values),
    };
    has_effect && tool.fields.contains(&field)
}

fn bridge_shows(field: &str, values: &InitialPanelValues) -> bool {
    let joins_edges = choice_or(values, f::PICK_TYPE, "Edges") == "Edges";
    match field {
        f::EDGES | f::OTHER_EDGES => joins_edges,
        f::FACES | f::OTHER_FACES => !joins_edges,
        // A set of faces has no end at which it can start.
        f::FLIP_1 | f::FLIP_2 => joins_edges && has_sides(values),
        f::ROTATION | f::PATH => has_sides(values),
        f::PROFILE => has_sides(values) && missing_selection(f::PATH, values),
        _ => true,
    }
}

fn extrude_shows(field: &str, values: &InitialPanelValues) -> bool {
    let picked = choice_or(values, f::EXTRUDE_TYPE, "Subdiv Faces");
    let direction = choice_or(values, f::DIRECTION_TYPE, "Normal");
    match field {
        f::FACES => picked != "Subdiv Edges",
        f::EDGES => picked != "Subdiv Faces",
        f::AS_NEW_BODIES => picked == "Subdiv Edges",
        f::DIRECTION_AXIS => direction == "Global",
        f::DIRECTION_VECTOR => direction == "Vector",
        _ => true,
    }
}

/// The offset of a bevel or of a new edge is a length or a part of the faces.
fn offset_shows(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        f::BEVEL_WIDTH => choice_or(values, f::OFFSET_MODE, "Distance") == "Distance",
        f::BEVEL_SHARE => choice_or(values, f::OFFSET_MODE, "Distance") == "Relative",
        f::PARAMETER => choice_or(values, f::INSERT_OFFSET, "Relative") == "Relative",
        f::PARAMETER_DISTANCE => choice_or(values, f::INSERT_OFFSET, "Relative") == "Distance",
        _ => true,
    }
}

/// The settings of a bridge come after the user selected its two sides.
fn has_sides(values: &InitialPanelValues) -> bool {
    let is_picked =
        |fields: [&str; 2]| !fields.iter().any(|field| missing_selection(field, values));
    is_picked([f::EDGES, f::OTHER_EDGES]) || is_picked([f::FACES, f::OTHER_FACES])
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
        "alignToCurve" => disabled_for_curve(values),
        "symmetryAlign" if missing_selection(f::BODIES, values) => &[f::SYMMETRY_PLANE],
        "weld" if choice_or(values, f::WELD_TYPE, "To Target") != "To Tolerance" => {
            &[f::WELD_TOLERANCE]
        }
        _ => &[],
    }
}

/// The nearest point of each vertex gives no distribution, and the complete curve no range.
fn disabled_for_curve(values: &InitialPanelValues) -> &'static [&'static str] {
    let is_closest = choice_or(values, f::CURVE_PROJECTION, "Closest") == "Closest";
    let is_complete = values.get(f::MODIFY_RANGE) == Some(&PanelValue::Toggle(false));
    match (is_closest, is_complete) {
        (true, true) => &[f::DISTRIBUTION, f::RANGE_START, f::RANGE_END],
        (true, false) => &[f::DISTRIBUTION],
        (false, true) => &[f::RANGE_START, f::RANGE_END],
        (false, false) => &[],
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
