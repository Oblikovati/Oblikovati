// SPDX-License-Identifier: GPL-2.0-only
//! Declarative [`PropertyPanelSpec`] definitions for contextual Freeform commands (#4432).

use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind};

/// The only mode of Weld Vertices that uses the tolerance.
pub(super) const WELD_TO_TOLERANCE: &str = "Weld to Tolerance";

pub(super) fn freeform_panel_spec(command_id: &str) -> Option<PropertyPanelSpec> {
    Some(match command_id {
        "Freeform.EditForm" => edit_form_spec(),
        "Freeform.Subdivide" => subdivide_spec(),
        "Freeform.Bridge" => bridge_spec(),
        "Freeform.Flatten" => flatten_spec(),
        "Freeform.InsertEdge" => insert_edge_spec(),
        "Freeform.MergeEdges" => merge_edges_spec(),
        "Freeform.WeldVertices" => weld_vertices_spec(),
        "Freeform.MatchEdge" => match_edge_spec(),
        _ => extended_freeform_spec(command_id)?,
    })
}

fn extended_freeform_spec(command_id: &str) -> Option<PropertyPanelSpec> {
    Some(match command_id {
        "Freeform.Thicken" => thicken_spec(),
        "Freeform.Symmetry" => symmetry_spec(),
        "Freeform.Mirror" => mirror_spec(),
        "Freeform.AddDistance" => add_distance_spec(),
        "Freeform.Crease" => crease_spec(),
        "Freeform.ModifyCrease" => modify_crease_spec(),
        _ => simple_freeform_spec(command_id)?,
    })
}

fn simple_freeform_spec(command_id: &str) -> Option<PropertyPanelSpec> {
    let (title, sel, kind, min) = match command_id {
        "Freeform.Uncrease" => ("Uncrease Edges", "Creased Edges", SelectorKind::Edge, 1),
        "Freeform.MakeUniform" => ("Make Uniform", "Bodies", SelectorKind::Body, 1),
        "Freeform.ConvertToNurbs" => ("Convert to NURBS", "Bodies", SelectorKind::Body, 1),
        _ => return None,
    };
    let ctrl = vec![selector("target", sel, kind, min)];
    Some(single_section_spec(command_id, title, ctrl))
}

pub(super) fn initial_status_for(command_id: &str, title: &str) -> String {
    match command_id {
        "Freeform.Bridge" => "Select connected faces or edges for Side 1".into(),
        "Freeform.Flatten" => "Select at least four vertices".into(),
        "Freeform.Symmetry" => "Select a face on the first side".into(),
        "Freeform.Crease" => "Pick edges to crease. Drag edges to change sharpness.".into(),
        "Freeform.ModifyCrease" => "Pick a creased edge.".into(),
        _ => title.to_owned(),
    }
}

fn single_section_spec(
    command_id: &str,
    title: &str,
    controls: Vec<PanelControlSpec>,
) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(command_id, title);
    spec.sections.push(PanelSection {
        id: "main".into(),
        title: title.into(),
        collapsed: false,
        controls,
    });
    spec
}

fn edit_form_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Freeform.EditForm", "Edit Form");
    spec.sections = vec![
        PanelSection {
            id: "transform".into(),
            title: "Edit Form".into(),
            collapsed: false,
            controls: edit_form_main_controls(),
        },
        PanelSection {
            id: "soft".into(),
            title: "Soft Modification".into(),
            collapsed: false,
            controls: edit_form_soft_controls(),
        },
    ];
    spec
}

fn edit_form_main_controls() -> Vec<PanelControlSpec> {
    vec![
        choice("entity", "Entity", &["All", "Point", "Edge", "Face"]),
        choice(
            "transform",
            "Transform",
            &["All", "Translation", "Rotation", "Scale"],
        ),
        choice("space", "Space", &["World", "View", "Local"]),
        selector("selection", "Selection", SelectorKind::Face, 0),
    ]
}

fn edit_form_soft_controls() -> Vec<PanelControlSpec> {
    vec![
        toggle("soft_mod", "Soft Modification", false),
        choice("soft_type", "Type", &["Circular", "Rectangle", "Grow"]),
        text_input("radius", "Radius", "10 mm"),
        choice("falloff", "Falloff", &["Smooth", "Linear", "Sphere"]),
    ]
}

fn subdivide_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.Subdivide",
        "Subdivide",
        vec![
            selector("faces", "Faces", SelectorKind::Face, 1),
            choice("mode", "Insertion Mode", &["Simple", "Exact"]),
            text_input("width", "Width", "2"),
            text_input("length", "Length", "2"),
        ],
    )
}

fn bridge_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.Bridge",
        "Bridge",
        vec![
            selector("side1", "Side1", SelectorKind::Face, 1),
            selector("side2", "Side2", SelectorKind::Face, 1),
            text_input("faces", "Faces", "2"),
            text_input("twists", "Twists", "0,00"),
        ],
    )
}

fn flatten_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.Flatten",
        "Flatten",
        vec![
            selector("vertices", "Vertices", SelectorKind::Vertex, 4),
            choice("direction", "Direction", &["Fit", "Parallel Plane"]),
            toggle("lock_ends", "Lock Ends", false),
        ],
    )
}

fn insert_edge_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.InsertEdge",
        "Insert Edge",
        vec![
            selector("edges", "Edges", SelectorKind::Edge, 1),
            text_input("location", "Location", "0.5"),
            note("location_readout", "Location: 0.5"),
            choice("side", "Insert Side", &["Single", "Both"]),
            choice("mode", "Insertion Mode", &["Simple", "Exact"]),
        ],
    )
}

fn merge_edges_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.MergeEdges",
        "Merge Edges",
        vec![
            selector("set1", "Set 1", SelectorKind::Edge, 1),
            selector("set2", "Set 2", SelectorKind::Edge, 1),
            choice("mode", "Mode", &["To Middle", "To Edge"]),
        ],
    )
}

fn weld_vertices_spec() -> PropertyPanelSpec {
    let modes = ["Vertex to Vertex", "Vertex to Midpoint", WELD_TO_TOLERANCE];
    let mut spec = single_section_spec(
        "Freeform.WeldVertices",
        "Weld Vertices",
        vec![
            selector("vertices", "Vertices", SelectorKind::Vertex, 2),
            choice("mode", "Mode", &modes),
            text_input("tolerance", "Tolerance", "0,010 mm"),
        ],
    );
    spec.set_enabled("tolerance", false);
    spec
}

fn match_edge_spec() -> PropertyPanelSpec {
    let cont = ["Tangent", "Position", "Curvature"];
    single_section_spec(
        "Freeform.MatchEdge",
        "Match Edge",
        vec![
            selector("freeform_edge", "Freeform Edge", SelectorKind::Edge, 1),
            selector("target", "Target", SelectorKind::Edge, 1),
            toggle("target_chain", "Target Chain", false),
            choice("continuity", "Continuity", &cont),
            text_input("tolerance", "Tolerance", "0.010 mm"),
            note("achieved_tolerance", "Achieved Tolerance: N/A"),
        ],
    )
}

fn crease_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.Crease",
        "Crease Edges",
        vec![
            selector("target", "Edges", SelectorKind::Edge, 1),
            text_input("sharpness", "Initial Sharpness", "1.00"),
        ],
    )
}

fn modify_crease_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.ModifyCrease",
        "Modify Subdiv Crease",
        vec![
            selector("target", "Edges", SelectorKind::Edge, 1),
            text_input("sharpness", "Sharpness", "1.0000"),
        ],
    )
}

fn thicken_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.Thicken",
        "Thicken",
        vec![
            selector("body", "Body", SelectorKind::Body, 1),
            choice("type", "Type", &["Sharp", "Soft", "No Edge"]),
            text_input("thickness", "Thickness", "2.5 mm"),
            choice("direction", "Direction", &["Normal", "Axis"]),
            toggle("flip", "Flip", false),
        ],
    )
}

fn symmetry_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.Symmetry",
        "Symmetry",
        vec![
            selector("face1", "Face1", SelectorKind::Face, 1),
            selector("face2", "Face2", SelectorKind::Face, 1),
        ],
    )
}

fn mirror_spec() -> PropertyPanelSpec {
    single_section_spec(
        "Freeform.Mirror",
        "Mirror",
        vec![
            selector("body", "Body", SelectorKind::Body, 1),
            selector("mirror_plane", "Mirror Plane", SelectorKind::WorkPlane, 1),
            toggle("weld", "Weld", true),
            text_input("weld_tolerance", "Weld Tolerance", "0.010 mm"),
        ],
    )
}

fn add_distance_spec() -> PropertyPanelSpec {
    let filters = ["All", "Point", "Edge", "Face", "Body"];
    single_section_spec(
        "Freeform.AddDistance",
        "Add Distance",
        vec![
            selector("entity", "Entity", SelectorKind::Vertex, 1),
            selector("plane", "Plane", SelectorKind::WorkPlane, 1),
            choice("filter", "Filter", &filters),
        ],
    )
}

pub(super) fn choice(id: &str, label: &str, options: &[&str]) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: options.first().copied().unwrap_or_default().to_owned(),
        radio: true,
    }
}

pub(super) fn selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min_count: usize,
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count,
        max_count: None,
        selected_count: 0,
    }
}

pub(super) fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

pub(super) fn text_input(id: &str, label: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required: false,
    }
}

pub(super) fn note(id: &str, text: &str) -> PanelControlSpec {
    PanelControlSpec::Note {
        id: id.into(),
        text: text.into(),
    }
}

#[cfg(test)]
#[path = "freeform_specs_tests.rs"]
mod tests;
