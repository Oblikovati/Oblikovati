// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Freeform environment mode, display toggles, and command panels (#4432).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_freeform_command(&mut self, command_id: &str) -> bool {
        if self.try_freeform_mode_command(command_id) {
            return true;
        }
        let Some(spec) = freeform_panel_spec(command_id) else {
            return false;
        };
        self.frame.in_freeform = true;
        self.dismiss_all_domain_panels(true);
        self.status_message = spec.title.clone();
        self.shell.open_property_panel(spec);
        true
    }

    fn try_freeform_mode_command(&mut self, command_id: &str) -> bool {
        match command_id {
            "Freeform.Finish" => self.finish_freeform_mode(),
            "Freeform.ToggleSmooth" => {
                self.frame.freeform_display.smooth = !self.frame.freeform_display.smooth;
            }
            "Freeform.ToggleTranslucent" => {
                self.frame.freeform_display.translucent = !self.frame.freeform_display.translucent;
            }
            "Freeform.SelectThrough" => {
                self.frame.freeform_display.select_through =
                    !self.frame.freeform_display.select_through;
            }
            _ => return false,
        }
        true
    }

    fn finish_freeform_mode(&mut self) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.in_freeform = false;
        self.status_message = "Finished Freeform".into();
    }

    pub(super) fn is_head_owned_contextual_panel(&self) -> bool {
        self.workspace.repl().active_tool().is_none()
            && self.shell.property_panel().active_spec().is_some_and(|s| {
                s.command_id.starts_with("Freeform.") || s.command_id.starts_with("Analysis.")
            })
    }

    pub(super) fn commit_head_owned_contextual_panel(&mut self, keep_open: bool) -> bool {
        if !self.is_head_owned_contextual_panel() {
            return false;
        }
        let title = self
            .shell
            .property_panel()
            .active_spec()
            .map(|s| s.title.clone())
            .unwrap_or_default();
        if !keep_open {
            self.shell.close_property_panel();
        }
        self.status_message = format!("Applied {title}");
        true
    }
}

fn freeform_panel_spec(command_id: &str) -> Option<PropertyPanelSpec> {
    Some(match command_id {
        "Freeform.EditForm" => edit_form_spec(),
        "Freeform.Subdivide" => subdivide_spec(),
        "Freeform.Bridge" => bridge_spec(),
        "Freeform.Flatten" => flatten_spec(),
        "Freeform.InsertEdge" => insert_edge_spec(),
        "Freeform.MergeEdges" => merge_edges_spec(),
        "Freeform.WeldVertices" => weld_vertices_spec(),
        "Freeform.MatchEdge" => match_edge_spec(),
        _ => simple_freeform_spec(command_id)?,
    })
}

fn simple_freeform_spec(command_id: &str) -> Option<PropertyPanelSpec> {
    let (title, sel, kind) = match command_id {
        "Freeform.AddDistance" => ("Add Distance", "Edges", SelectorKind::Edge),
        "Freeform.Crease" => ("Crease Edges", "Edges", SelectorKind::Edge),
        "Freeform.Uncrease" => ("Uncrease Edges", "Edges", SelectorKind::Edge),
        "Freeform.MakeUniform" => ("Make Uniform", "Bodies", SelectorKind::Body),
        "Freeform.Thicken" => ("Thicken", "Faces", SelectorKind::Face),
        "Freeform.Symmetry" => ("Symmetry", "Faces", SelectorKind::Face),
        "Freeform.Mirror" => ("Mirror", "Plane", SelectorKind::WorkPlane),
        "Freeform.ConvertToNurbs" => ("Convert to NURBS", "Bodies", SelectorKind::Body),
        _ => return None,
    };
    Some(single_section_spec(command_id, title, vec![selector("target", sel, kind)]))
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
        selector("selection", "Selection", SelectorKind::Face),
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
    let mut spec = PropertyPanelSpec::new("Freeform.Subdivide", "Subdivide");
    spec.sections.push(PanelSection {
        id: "subdivide".into(),
        title: "Subdivide".into(),
        collapsed: false,
        controls: vec![
            selector("faces", "Faces", SelectorKind::Face),
            choice("mode", "Insertion Mode", &["Simple", "Exact"]),
            text_input("width", "Width", "2"),
            text_input("length", "Length", "2"),
        ],
    });
    spec
}

fn bridge_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Freeform.Bridge", "Bridge");
    spec.sections.push(PanelSection {
        id: "bridge".into(),
        title: "Bridge".into(),
        collapsed: false,
        controls: vec![
            selector("side1", "Side1", SelectorKind::Edge),
            selector("side2", "Side2", SelectorKind::Edge),
            text_input("faces", "Faces", "2"),
        ],
    });
    spec
}

fn flatten_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Freeform.Flatten", "Flatten");
    spec.sections.push(PanelSection {
        id: "flatten".into(),
        title: "Flatten".into(),
        collapsed: false,
        controls: vec![
            selector("vertices", "Vertices", SelectorKind::Vertex),
            choice("direction", "Direction", &["Fit", "Parallel Plane"]),
        ],
    });
    spec
}

fn insert_edge_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Freeform.InsertEdge", "Insert Edge");
    spec.sections.push(PanelSection {
        id: "insert_edge".into(),
        title: "Insert Edge".into(),
        collapsed: false,
        controls: vec![
            selector("edges", "Edges", SelectorKind::Edge),
            text_input("location", "Location", "0.5"),
            choice("side", "Insert Side", &["Single", "Both"]),
            choice("mode", "Insertion Mode", &["Simple", "Exact"]),
        ],
    });
    spec
}

fn merge_edges_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Freeform.MergeEdges", "Merge Edges");
    spec.sections.push(PanelSection {
        id: "merge_edges".into(),
        title: "Merge Edges".into(),
        collapsed: false,
        controls: vec![
            selector("set1", "Set 1", SelectorKind::Edge),
            selector("set2", "Set 2", SelectorKind::Edge),
            choice("mode", "Mode", &["To Edge", "To Middle"]),
        ],
    });
    spec
}

fn weld_vertices_spec() -> PropertyPanelSpec {
    let modes = ["Vertex to Vertex", "Vertex to Midpoint", "Weld to Tolerance"];
    single_section_spec(
        "Freeform.WeldVertices",
        "Weld Vertices",
        vec![
            selector("vertices", "Vertices", SelectorKind::Vertex),
            choice("mode", "Mode", &modes),
        ],
    )
}

fn match_edge_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Freeform.MatchEdge", "Match Edge");
    spec.sections.push(PanelSection {
        id: "match_edge".into(),
        title: "Match Edge".into(),
        collapsed: false,
        controls: vec![
            selector("freeform_edge", "Freeform Edge", SelectorKind::Edge),
            selector("target", "Target", SelectorKind::Edge),
            toggle("target_chain", "Target Chain", false),
            choice("continuity", "Continuity", &["Position", "Tangent", "Curvature"]),
        ],
    });
    spec
}

fn choice(id: &str, label: &str, options: &[&str]) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: options.first().copied().unwrap_or_default().to_owned(),
        radio: true,
    }
}

fn selector(id: &str, label: &str, kind: SelectorKind) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count: 0,
        max_count: None,
        selected_count: 0,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text_input(id: &str, label: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required: false,
    }
}

#[cfg(test)]
#[path = "freeform_commands_tests.rs"]
mod tests;
