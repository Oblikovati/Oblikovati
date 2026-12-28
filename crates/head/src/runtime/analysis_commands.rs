// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Shape Generator (Analysis) environment mode and command panels (#4432).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_analysis_command(&mut self, command_id: &str) -> bool {
        if command_id == "Part.FinishAnalysis" {
            self.finish_analysis_mode();
            return true;
        }
        if command_id == "Analysis.MeshView" {
            self.frame.shape_generator_mesh_view = !self.frame.shape_generator_mesh_view;
            return true;
        }
        let Some(spec) = analysis_panel_spec(command_id) else {
            return false;
        };
        self.open_analysis_panel(spec);
        true
    }

    fn open_analysis_panel(&mut self, spec: PropertyPanelSpec) {
        self.frame.in_shape_generator = true;
        self.dismiss_all_domain_panels(true);
        self.status_message = spec.title.clone();
        self.shell.open_property_panel(spec);
    }

    fn finish_analysis_mode(&mut self) {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.in_shape_generator = false;
        self.frame.shape_generator_mesh_view = false;
        self.status_message = "Returned to 3D Model".into();
    }
}

fn analysis_panel_spec(command_id: &str) -> Option<PropertyPanelSpec> {
    Some(match command_id {
        "Analysis.Fixed" => constraint_spec(command_id, "Fixed Constraint", false),
        "Analysis.Pin" => constraint_spec(command_id, "Pin Constraint", true),
        "Analysis.Frictionless" => constraint_spec(command_id, "Frictionless Constraint", false),
        "Analysis.Force" => load_spec(command_id, "Force", "100 N", SelectorKind::Face),
        "Analysis.Pressure" => load_spec(command_id, "Pressure", "1 MPa", SelectorKind::Face),
        "Analysis.BearingLoad" => load_spec(command_id, "Bearing Load", "10 N", SelectorKind::Face),
        "Analysis.Moment" => load_spec(command_id, "Moment", "10 N mm", SelectorKind::Face),
        "Analysis.Gravity" => load_spec(command_id, "Gravity", "9.81 m/s^2", SelectorKind::Edge),
        _ => analysis_study_spec(command_id)?,
    })
}

fn analysis_study_spec(command_id: &str) -> Option<PropertyPanelSpec> {
    Some(match command_id {
        "Analysis.PreserveRegion" => preserve_region_spec(),
        "Analysis.SymmetryPlane" => symmetry_plane_spec(),
        "Analysis.MeshSettings" => mesh_settings_spec(),
        "Analysis.GenerateShape" => generate_shape_spec(),
        "Analysis.PromoteShape" => promote_shape_spec(),
        "Analysis.Report" => report_spec(),
        _ => return None,
    })
}

fn constraint_spec(command_id: &str, title: &str, has_pin_opts: bool) -> PropertyPanelSpec {
    let mut controls = vec![selector("faces", "Location", SelectorKind::Face)];
    if has_pin_opts {
        controls.push(toggle("more", "More", false));
        controls.push(toggle("tangential", "Tangential", false));
    }
    section_spec(command_id, title, controls)
}

fn load_spec(
    command_id: &str,
    title: &str,
    default_mag: &str,
    kind: SelectorKind,
) -> PropertyPanelSpec {
    section_spec(
        command_id,
        title,
        vec![
            selector("location", "Location", kind),
            text_input("magnitude", "Magnitude", default_mag),
            toggle("flip", "Flip", false),
            toggle("more", "More", false),
            toggle("vector_components", "Use Vector Components", false),
        ],
    )
}

fn preserve_region_spec() -> PropertyPanelSpec {
    section_spec(
        "Analysis.PreserveRegion",
        "Preserve Region",
        vec![
            selector("face", "Location", SelectorKind::Face),
            choice("shape", "Shape", &["Box", "Cylinder"]),
            text_input("radius", "Radius", "10 mm"),
            text_input("length", "Length", "20 mm"),
        ],
    )
}

fn symmetry_plane_spec() -> PropertyPanelSpec {
    section_spec(
        "Analysis.SymmetryPlane",
        "Symmetry Plane",
        vec![
            toggle("center_bbox", "Center of bounding box", false),
            toggle("display_glyph", "Display Glyph", true),
            text_input("name", "Name", "Symmetry Plane:1"),
        ],
    )
}

fn mesh_settings_spec() -> PropertyPanelSpec {
    section_spec(
        "Analysis.MeshSettings",
        "Mesh Settings",
        vec![
            text_input("avg_size", "Average Element Size", "0.1"),
            text_input("min_size", "Minimum Element Size", "0.2"),
            text_input("grading", "Grading Factor", "1.5"),
            text_input("turn_angle", "Maximum Turn Angle", "60 deg"),
        ],
    )
}

fn generate_shape_spec() -> PropertyPanelSpec {
    section_spec(
        "Analysis.GenerateShape",
        "Generate Shape",
        vec![
            PanelControlSpec::Note {
                id: "readiness".into(),
                text: "Study readiness check".into(),
            },
            PanelControlSpec::Button {
                id: "run".into(),
                label: "Run".into(),
                enabled: true,
            },
        ],
    )
}

fn promote_shape_spec() -> PropertyPanelSpec {
    section_spec(
        "Analysis.PromoteShape",
        "Promote Shape",
        vec![
            choice("dest", "Destination", &["Current Part File", "STL File"]),
            text_input("filename", "Filename", "ShapeGeneratorResult.stl"),
        ],
    )
}

fn report_spec() -> PropertyPanelSpec {
    let formats = [
        "Web Page Single File",
        "HTML",
        "RTF",
        "PDF",
        "Word Document",
    ];
    section_spec(
        "Analysis.Report",
        "Report",
        vec![
            choice("scope", "Scope", &["Complete", "Custom"]),
            toggle("properties", "Properties", true),
            toggle("studies", "Studies", true),
            choice("format", "Format", &formats),
        ],
    )
}

fn section_spec(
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
#[path = "analysis_commands_tests.rs"]
mod tests;
