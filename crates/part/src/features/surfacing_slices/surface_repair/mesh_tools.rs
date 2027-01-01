// SPDX-License-Identifier: GPL-2.0-only
//! The operations of the Edit Mesh panel in one table: the title, the prompt, the number of meshes,
//! and the fields of each of them (#4405).
use crate::features::spec::{InitialPanelValues, prelude::*};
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
}

const ONE: (&str, usize, Option<usize>) = ("Mesh or Surface", 1, Some(1));
const ONE_MESH: (&str, usize, Option<usize>) = ("Meshes", 1, Some(1));
const SEVERAL: (&str, usize, Option<usize>) = ("Meshes", 2, None);

const fn tool(
    [label, name]: [&'static str; 2],
    [title, prompt]: [&'static str; 2],
    selection: (&'static str, usize, Option<usize>),
    fields: &'static [&'static str],
) -> MeshTool {
    MeshTool {
        label,
        name,
        title,
        prompt,
        selection,
        fields,
    }
}

pub(super) const BOUNDARIES: &str = "boundaries";

/// The last one makes curves, and `features.add` has the kind `cvCurve` for them.
const TOOLS: [MeshTool; 9] = [
    tool(
        ["Convert", "convert"],
        ["Edit Mesh", "Select a mesh or a surface, and an operation"],
        ONE,
        &[],
    ),
    tool(
        ["Fill Holes", "fillHoles"],
        ["Mesh Hole Fill Control", "Pick a mesh."],
        ONE,
        &["quality", "holeSize", "reset", PanelControlSpec::ACCEPT],
    ),
    tool(
        ["Smooth", "smooth"],
        ["Mesh Smooth Control", "Select a mesh."],
        ONE,
        &["passes", "strength"],
    ),
    tool(
        ["Reduce", "reduce"],
        ["Mesh Reduce Control", "Select a mesh to reduce."],
        ONE,
        &["triangles"],
    ),
    tool(
        ["Offset", "offset"],
        ["Mesh Offset Control", "Select a mesh."],
        ONE,
        &["distance", "output"],
    ),
    tool(
        ["Weld Vertices", "weld"],
        ["Mesh Weld Vertices", "Select a mesh."],
        ONE_MESH,
        &["weldTolerance"],
    ),
    tool(
        ["Stitch", "stitch"],
        ["Mesh Stitch Control", "Pick a mesh with seams to stitch."],
        ONE_MESH,
        &["stitchTolerance"],
    ),
    tool(
        ["Merge", "merge"],
        ["Mesh Merge", "Select the meshes to merge."],
        SEVERAL,
        &[],
    ),
    tool(
        ["Boundaries", BOUNDARIES],
        ["Mesh Boundaries", "Select a mesh."],
        ONE_MESH,
        &[],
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

/// The operations of the kind `editMesh`, which are all but the boundaries.
pub(super) const API_NAMES: &[&str] = &{
    let mut names = [""; TOOLS.len() - 1];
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
    matches!(field, "surfaces" | "operation") || chosen_tool(values).fields.contains(&field)
}

/// The prompt of the operation; example: `prompt(values)`.
pub(crate) fn prompt(values: &InitialPanelValues) -> &'static str {
    chosen_tool(values).prompt
}

/// Give the panel the title and the selection of its operation. A panel that edits a feature keeps
/// its title.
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
    controls.for_each(|control| fit_selection(control, tool.selection));
}

fn fit_selection(
    control: &mut PanelControlSpec,
    (name, least, most): (&str, usize, Option<usize>),
) {
    if let PanelControlSpec::Selector {
        label,
        min_count,
        max_count,
        ..
    } = control
    {
        (*label, *min_count, *max_count) = (name.into(), least, most);
    }
}

#[cfg(test)]
#[path = "mesh_tools_tests.rs"]
mod tests;
