// SPDX-License-Identifier: GPL-2.0-only
//! The operations of the Edit Mesh panel in one table: the title, the prompt, the number of meshes,
//! and the fields of each of them (#4405).
use super::{bridge, cut, position, reduce, region_fields, repair, smooth, subset};
use crate::{
    feature::surfacing_feature::{SurfacingMeshKind, SurfacingOperation},
    features::spec::{InitialPanelValues, prelude::*},
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, ToolLaunchMode};

/// One operation of the Edit Mesh panel.
pub(super) struct MeshTool {
    /// The text of the operation in the panel, and its name in the API.
    label: &'static str,
    pub(super) name: &'static str,
    title: &'static str,
    prompt: &'static str,
    /// The label of the selection, and the number of its items.
    selection: (&'static str, usize, Option<usize>),
    /// The fields that only some operations have.
    pub(super) fields: &'static [&'static str],
    /// The text of the button that does the same as OK. An empty text is no button.
    button: &'static str,
}

const ONE: (&str, usize, Option<usize>) = ("Mesh or Surface", 1, Some(1));
const ONE_MESH: (&str, usize, Option<usize>) = ("Meshes", 1, Some(1));
const SEVERAL: (&str, usize, Option<usize>) = ("Meshes", 2, None);

const fn tool(
    [label, name]: [&'static str; 2],
    [title, prompt]: [&'static str; 2],
    selection: (&'static str, usize, Option<usize>),
    fields: &'static [&'static str],
    button: &'static str,
) -> MeshTool {
    MeshTool {
        label,
        name,
        title,
        prompt,
        selection,
        fields,
        button,
    }
}

pub(super) const BOUNDARIES: &str = "boundaries";
pub(super) const INTERSECT: &str = "intersect";
/// The number of the operations at the end of the table that make curves.
const CURVE_TOOLS: usize = 2;

/// The last two make curves, and `features.add` has the kind `cvCurve` for them.
const TOOLS: [MeshTool; 18] = [
    tool(
        ["Convert", "convert"],
        ["Edit Mesh", "Select a mesh or a surface, and an operation"],
        ONE,
        &[],
        "",
    ),
    tool(
        ["Fill Holes", "fillHoles"],
        ["Mesh Hole Fill Control", "Pick a mesh."],
        ONE,
        &["quality", "holeSize", "reset"],
        "Fill All",
    ),
    tool(
        ["Smooth", "smooth"],
        ["Mesh Smooth Control", "Select a mesh."],
        ONE,
        smooth::FIELDS,
        "Smooth",
    ),
    tool(
        ["Reduce", "reduce"],
        ["Mesh Reduce Control", "Select a mesh to reduce."],
        ONE,
        reduce::FIELDS,
        "Reduce",
    ),
    tool(
        ["Offset", "offset"],
        ["Mesh Offset Control", "Select a mesh."],
        ONE,
        &["distance", "output"],
        "Offset",
    ),
    tool(
        ["Weld Vertices", "weld"],
        ["Mesh Weld Vertices", "Select a mesh."],
        ONE_MESH,
        &["weldTolerance"],
        "Weld Vertices",
    ),
    tool(
        ["Stitch", "stitch"],
        ["Mesh Stitch Control", "Pick a mesh with seams to stitch."],
        ONE_MESH,
        &["stitchTolerance"],
        "Stitch",
    ),
    tool(
        ["Merge", "merge"],
        ["Mesh Merge", "Select the meshes to merge."],
        SEVERAL,
        &[],
        "Merge",
    ),
    tool(
        ["Reverse", "reverse"],
        ["Reverse Mesh Orientation", "Click on a component of a mesh"],
        ONE_MESH,
        &["component"],
        "Reverse",
    ),
    tool(
        ["Repair", "repair"],
        ["Mesh Repair Control", "Pick a mesh to repair."],
        ("Mesh", 1, Some(1)),
        repair::FIELDS,
        "",
    ),
    tool(
        ["Patch", "patch"],
        ["Mesh Patch Control", "Select a mesh."],
        ONE_MESH,
        &[
            "maxEdgeLength",
            "patchTolerance",
            PanelControlSpec::PREVIEW,
            PanelControlSpec::DONE,
        ],
        "Build",
    ),
    tool(
        ["Cut", cut::CUT],
        [
            "Mesh Cut Options",
            "Select a mesh, and a curve of degree 1 on it that divides the mesh.",
        ],
        ONE_MESH,
        &[cut::CURVE, cut::KEEP_HISTORY, "reset"],
        "",
    ),
    tool(
        ["Subset", subset::SUBSET],
        ["Mesh Subset Control", "Select a mesh."],
        ("Mesh", 1, Some(1)),
        subset::FIELDS,
        "Subset",
    ),
    tool(
        ["Delete", subset::DELETE_REGION],
        ["Mesh Delete", "Select the triangles to delete."],
        ("Mesh", 1, Some(1)),
        subset::DELETE_FIELDS,
        "Delete",
    ),
    tool(
        ["Bridge", bridge::BRIDGE],
        ["Mesh Bridge", "Pick the two sides of a gap in a mesh."],
        ("Meshes", 0, None),
        bridge::FIELDS,
        "",
    ),
    tool(
        ["Position", position::POSITION],
        ["Mesh Positioning Control", "Select a mesh to transform."],
        ("Pick Mesh", 1, Some(1)),
        position::FIELDS,
        "Go",
    ),
    tool(
        ["Intersect", INTERSECT],
        ["Mesh Intersect", "Select meshes or surfaces to intersect"],
        ("Meshes", 2, Some(2)),
        &[],
        "",
    ),
    tool(
        ["Boundaries", BOUNDARIES],
        ["Mesh Boundaries", "Select a mesh."],
        ONE_MESH,
        &[],
        "Extract All",
    ),
];

/// Panel text and API name of each operation.
pub(super) const MESH_TOOLS: &[(&str, &str)] = &{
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

/// The operations of the kind `editMesh`, which are all that make a mesh.
pub(super) const API_NAMES: &[&str] = &{
    let mut names = [""; TOOLS.len() - CURVE_TOOLS];
    let mut at = 0;
    while at < names.len() {
        names[at] = TOOLS[at].name;
        at += 1;
    }
    names
};

/// The operation that the panel has now. An unknown text shows the first one.
pub(super) fn chosen_tool(values: &InitialPanelValues) -> &'static MeshTool {
    let found = TOOLS.iter().find(
        |it| matches!(values.get("operation"), Some(PanelValue::Choice(text)) if text == it.label),
    );
    found.unwrap_or(&TOOLS[0])
}

/// Example: `is_shown("triangles", values)` is true for the operation Reduce.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let tool = chosen_tool(values);
    match field {
        // The two picked sides of a bridge give its meshes.
        "surfaces" => tool.name != bridge::BRIDGE,
        "operation" => true,
        PanelControlSpec::ACCEPT => !tool.button.is_empty(),
        _ => tool.fields.contains(&field) && has_effect(tool, field, values),
    }
}

/// Whether the field is for the choices that the operation has now.
fn has_effect(tool: &MeshTool, field: &str, values: &InitialPanelValues) -> bool {
    match tool.name {
        "reduce" => reduce::is_shown(field, values),
        "smooth" => smooth::is_shown(field, values),
        bridge::BRIDGE => bridge::is_shown(field, values),
        subset::SUBSET | subset::DELETE_REGION => region_fields::is_shown(field, values),
        _ => true,
    }
}

/// The prompt of the operation; example: `prompt(values)`.
pub(crate) fn prompt(values: &InitialPanelValues) -> &'static str {
    chosen_tool(values).prompt
}

/// Give the panel the title, the selection, and the button of its operation. A panel that edits a
/// feature keeps its title.
///
/// Example: `fit_panel(&mut panel, mode, values)`.
pub(crate) fn fit_panel(
    panel: &mut PropertyPanelSpec,
    mode: ToolLaunchMode,
    values: &InitialPanelValues,
) {
    let tool = chosen_tool(values);
    if mode == ToolLaunchMode::Create {
        panel.title = tool.title.into();
    }
    let controls = panel.sections.iter_mut().flat_map(|it| &mut it.controls);
    controls.for_each(|control| fit_control(control, tool));
    panel.actions.can_ok &= match tool.name {
        "repair" => repair::is_repaired(values),
        bridge::BRIDGE => bridge::is_ready(values),
        _ => true,
    };
}

/// The rows of results, in which nobody can type.
///
/// Example: `disabled(values)` has the number of triangles for the operation Repair.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    match chosen_tool(values).name {
        "repair" => repair::RESULTS,
        "reduce" => reduce::disabled(values),
        "smooth" => smooth::RESULTS,
        subset::SUBSET => subset::RESULTS,
        bridge::BRIDGE => bridge::RESULTS,
        position::POSITION => position::RESULTS,
        _ => &[],
    }
}

fn fit_control(control: &mut PanelControlSpec, tool: &MeshTool) {
    fit_selection(control, tool);
    match control {
        PanelControlSpec::TextInput { id, value, .. } if shows_length(id) => {
            *value = "0 mm".into();
        }
        PanelControlSpec::Button { id, label, .. } if id == PanelControlSpec::ACCEPT => {
            *label = tool.button.into();
        }
        _ => {}
    }
}

/// Whether the row shows a measured length, which is zero before the first result.
fn shows_length(field: &str) -> bool {
    field == smooth::GREATEST || position::RESULTS.contains(&field)
}

fn fit_selection(control: &mut PanelControlSpec, tool: &MeshTool) {
    let PanelControlSpec::Selector {
        id,
        label,
        min_count,
        max_count,
        ..
    } = control
    else {
        return;
    };
    if id == "surfaces" {
        let (name, least, most) = tool.selection;
        (*label, *min_count, *max_count) = (name.into(), least, most);
    } else if id == region_fields::REGION {
        // A smoothing without a region changes the whole mesh.
        *min_count = usize::from(matches!(tool.name, subset::SUBSET | subset::DELETE_REGION));
    }
}

/// The field that shows a size whose argument has a different name.
///
/// Example: the `deviation` of a reduction is in the field `maxDeviation`.
pub(crate) fn mesh_size_field(operation: &SurfacingOperation, size: &str) -> Option<&'static str> {
    use SurfacingMeshKind as K;
    let SurfacingOperation::MeshSurface { kind, .. } = operation else {
        return None;
    };
    match (kind, size) {
        (K::MeshReduce, "deviation") => Some(reduce::DEVIATION),
        (K::MeshWeld, "tolerance") => Some("weldTolerance"),
        (K::MeshStitch, "tolerance") => Some("stitchTolerance"),
        (K::MeshPatch, "tolerance") => Some("patchTolerance"),
        (K::MeshPosition, "tolerance") => Some(position::TOLERANCE),
        _ => None,
    }
}

#[cfg(test)]
#[path = "mesh_tools_tests.rs"]
pub(crate) mod tests;
