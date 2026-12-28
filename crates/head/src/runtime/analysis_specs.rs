// SPDX-License-Identifier: GPL-2.0-only
//! Declarative [`PropertyPanelSpec`] builders for Shape Generator (Analysis) commands (#4432).

use super::analysis_study::{AnalysisItem, AnalysisStudyState};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind};

/// Build a fresh create-mode panel spec for an `Analysis.*` command.
pub(super) fn panel_spec(
    command_id: &str,
    body_count: usize,
    study: &AnalysisStudyState,
) -> Option<PropertyPanelSpec> {
    Some(match command_id {
        "Analysis.Fixed" => constraint_spec(command_id, "Fixed Constraint", false),
        "Analysis.Pin" => constraint_spec(command_id, "Pin Constraint", true),
        "Analysis.Frictionless" => constraint_spec(command_id, "Frictionless Constraint", false),
        "Analysis.Force" => load_spec(command_id, "Force", "100 N", SelectorKind::Face),
        "Analysis.Pressure" => load_spec(command_id, "Pressure", "1 MPa", SelectorKind::Face),
        "Analysis.BearingLoad" => load_spec(command_id, "Bearing Load", "10 N", SelectorKind::Face),
        "Analysis.Moment" => load_spec(command_id, "Moment", "10 N mm", SelectorKind::Face),
        "Analysis.Gravity" => load_spec(command_id, "Gravity", "9.81 m/s^2", SelectorKind::Edge),
        _ => study_panel_spec(command_id, body_count, study)?,
    })
}

/// Build an edit-mode panel spec when reopening a study browser item (e.g. `Force:1`, `Pressure:1`).
pub(super) fn edit_item_spec(item: &AnalysisItem) -> PropertyPanelSpec {
    let title = format!("Edit {}", item.kind.label_prefix());
    let formatted = format_magnitude(&item.magnitude);
    let mut controls = vec![
        selector("location", "Location", SelectorKind::Face, item.refs.len()),
        text_input("magnitude", "Magnitude", &formatted),
        note("value_summary", &formatted),
        toggle("flip", "Flip", false),
        toggle("more", "More", false),
        toggle("vector_components", "Use Vector Components", false),
    ];
    controls.push(text_input("name", "Name", &item.name));
    section_spec(item.kind.command_id(), &title, "Parameters", controls)
}

fn study_panel_spec(
    command_id: &str,
    body_count: usize,
    study: &AnalysisStudyState,
) -> Option<PropertyPanelSpec> {
    Some(match command_id {
        "Analysis.PreserveRegion" => preserve_region_spec(),
        "Analysis.SymmetryPlane" => symmetry_plane_spec(),
        "Analysis.MeshSettings" => mesh_settings_spec(),
        "Analysis.GenerateShape" => generate_shape_spec(body_count, study),
        "Analysis.PromoteShape" => promote_shape_spec(),
        "Analysis.Report" => report_spec(),
        _ => return None,
    })
}

fn constraint_spec(command_id: &str, title: &str, has_pin_opts: bool) -> PropertyPanelSpec {
    let mut controls = vec![selector("faces", "Location", SelectorKind::Face, 0)];
    if has_pin_opts {
        controls.push(toggle("more", "More", false));
        controls.push(toggle("radial", "Radial", true));
        controls.push(toggle("axial", "Axial", true));
        controls.push(toggle("tangential", "Tangential", false));
    }
    section_spec(command_id, title, "Constraint", controls)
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
        "Load",
        vec![
            selector("location", "Location", kind, 0),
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
        "Region",
        vec![
            selector("face", "Location", SelectorKind::Face, 0),
            choice("shape", "Shape", &["Box", "Cylinder"]),
            text_input("radius", "Radius", "10 mm"),
            text_input("length", "Length", "20 mm"),
            text_input("center", "Center Point", "0, 0, 0"),
            toggle("glyph", "Glyph", true),
            text_input("name", "Name", "Preserve Region:1"),
        ],
    )
}

fn symmetry_plane_spec() -> PropertyPanelSpec {
    section_spec(
        "Analysis.SymmetryPlane",
        "Symmetry Plane",
        "Planes",
        vec![
            toggle("center_bbox", "Center of bounding box", false),
            toggle("display_glyph", "Display Glyph", true),
            note("name_summary", "Symmetry Plane:1"),
            text_input("name", "Name", "Symmetry Plane:1"),
        ],
    )
}

fn mesh_settings_spec() -> PropertyPanelSpec {
    section_spec(
        "Analysis.MeshSettings",
        "Mesh Settings",
        "Settings",
        vec![
            text_input("avg_size", "Average Element Size", "0.1"),
            text_input("min_size", "Minimum Element Size", "0.2"),
            text_input("grading", "Grading Factor", "1.5"),
            text_input("turn_angle", "Maximum Turn Angle", "60 deg"),
        ],
    )
}

/// Build the `Generate Shape` dialog with live readiness & warning notes.
pub(super) fn generate_shape_spec(
    body_count: usize,
    study: &AnalysisStudyState,
) -> PropertyPanelSpec {
    let (ready, mut controls) = readiness_controls(body_count, study);
    if let Some(err) = &study.last_run_error {
        controls.push(note("run_error", err));
    }
    controls.push(PanelControlSpec::Button {
        id: "run".into(),
        label: "Run".into(),
        enabled: ready,
    });
    section_spec(
        "Analysis.GenerateShape",
        "Generate Shape",
        "Study Readiness",
        controls,
    )
}

fn readiness_controls(bodies: usize, study: &AnalysisStudyState) -> (bool, Vec<PanelControlSpec>) {
    if bodies != 1 {
        return (false, multi_body_controls(study.show_details));
    }
    if !study.has_load() || !study.has_constraint() {
        let msg = "Study is not ready: No load and no constraint are defined.";
        return (false, vec![note("readiness", msg)]);
    }
    let mut ctrls = vec![note("readiness", "Study is ready.")];
    if study.has_load_on_fixed_face() {
        let warn = "Warning: Loads are applied to geometrical entities with fixed constraints; consider a different constraint type.";
        ctrls.push(note("fixed_warn", warn));
    }
    (true, ctrls)
}

fn multi_body_controls(show_details: bool) -> Vec<PanelControlSpec> {
    let mut ctrls = vec![toggle("details", "Details", show_details)];
    if show_details {
        let msg = "Warning: A part with a single body is required for this analysis type.";
        ctrls.push(note("readiness", msg));
    }
    ctrls
}

fn promote_shape_spec() -> PropertyPanelSpec {
    section_spec(
        "Analysis.PromoteShape",
        "Promote Shape",
        "Destination",
        vec![
            choice("dest", "Destination", &["Current Part File", "STL File"]),
            text_input("filename", "Filename", "ShapeGeneratorResult.stl"),
            PanelControlSpec::Button {
                id: "browse".into(),
                label: "Browse".into(),
                enabled: true,
            },
        ],
    )
}

fn report_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Analysis.Report", "Report");
    spec.has_pages = true;
    spec.sections.push(report_general_section());
    spec.sections.push(report_format_section());
    spec
}

const REPORT_FORMATS: &[&str] = &[
    "Web Page Single File",
    "HTML",
    "RTF",
    "PDF",
    "Word Document",
];

fn report_general_section() -> PanelSection {
    PanelSection {
        id: "general".into(),
        title: "General".into(),
        collapsed: false,
        controls: vec![
            choice("scope", "Scope", &["Complete", "Custom"]),
            toggle("properties", "Properties", true),
            toggle("studies", "Studies", true),
            choice("format", "Format", REPORT_FORMATS),
        ],
    }
}

fn report_format_section() -> PanelSection {
    PanelSection {
        id: "format_tab".into(),
        title: "Format".into(),
        collapsed: false,
        controls: vec![
            choice("format", "Format", REPORT_FORMATS),
            toggle("dynamic_content", "Dynamic Content", true),
        ],
    }
}

fn format_magnitude(raw: &str) -> String {
    let trimmed = raw.trim();
    let mut parts = trimmed.splitn(2, ' ');
    let num = parts.next().and_then(|s| s.parse::<f64>().ok());
    let unit = parts.next().unwrap_or("").trim();
    match (num, unit.is_empty()) {
        (Some(val), false) => format!("{val:.3} {unit}"),
        (Some(val), true) => format!("{val:.3}"),
        _ => trimmed.to_owned(),
    }
}

fn section_spec(
    command_id: &str,
    title: &str,
    section_title: &str,
    controls: Vec<PanelControlSpec>,
) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(command_id, title);
    spec.sections.push(PanelSection {
        id: "main".into(),
        title: section_title.into(),
        collapsed: false,
        controls,
    });
    spec
}

fn note(id: &str, text: &str) -> PanelControlSpec {
    PanelControlSpec::Note {
        id: id.into(),
        text: text.into(),
    }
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

fn selector(id: &str, label: &str, kind: SelectorKind, selected_count: usize) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count: 0,
        max_count: None,
        selected_count,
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

pub(super) fn build_study_entry(
    id: u64,
    name: &str,
    kind: super::analysis_study::AnalysisItemKind,
    face_ref: &str,
    mag: f64,
) -> Option<(&'static str, serde_json::Value)> {
    use super::analysis_study::AnalysisItemKind as K;
    let wrap = |inner| serde_json::json!({"id": id, "name": name, "kind": inner});
    Some(match kind {
        k if k.is_constraint() => ("constraints", wrap(constraint_kind_json(k, face_ref))),
        k if k.is_load() => ("loads", wrap(load_kind_json(k, face_ref, mag))),
        K::PreserveRegion => ("preserveRegions", region_json(id, name, face_ref)),
        K::SymmetryPlane => ("symmetryPlanes", sym_plane_json(id, name)),
        _ => return None,
    })
}

fn sym_plane_json(id: u64, name: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "name": name, "origin": [0.0, 0.0, 0.0],
        "activePlanes": [true, false, false], "displayGlyph": true
    })
}

fn region_json(id: u64, name: &str, face_ref: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "name": name, "shape": "box", "faceRef": face_ref,
        "center": [0.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0],
        "radiusMm": 10.0, "lengthMm": 20.0, "widthMm": 10.0, "heightMm": 10.0,
        "displayGlyph": true
    })
}

fn constraint_kind_json(
    kind: super::analysis_study::AnalysisItemKind,
    face_ref: &str,
) -> serde_json::Value {
    use super::analysis_study::AnalysisItemKind as K;
    let z = [0.0, 0.0, 0.0];
    let up = [0.0, 0.0, 1.0];
    match kind {
        K::FixedConstraint => {
            serde_json::json!({"kind": "fixed", "face_ref": face_ref, "face_center": z, "face_normal": up})
        }
        K::FrictionlessConstraint => {
            serde_json::json!({"kind": "frictionless", "face_ref": face_ref, "face_center": z, "face_normal": up})
        }
        _ => {
            serde_json::json!({"kind": "pin", "face_ref": face_ref, "face_center": z, "axis": up, "fix_radial": true, "fix_axial": true, "fix_tangential": false})
        }
    }
}

fn load_kind_json(
    kind: super::analysis_study::AnalysisItemKind,
    face_ref: &str,
    mag: f64,
) -> serde_json::Value {
    use super::analysis_study::AnalysisItemKind as K;
    match kind {
        K::Force => force_json(face_ref, mag),
        K::Pressure => pressure_json(face_ref, mag),
        K::Gravity => gravity_json(face_ref, mag),
        K::Moment => moment_json(face_ref, mag),
        _ => bearing_json(face_ref, mag),
    }
}

fn force_json(face_ref: &str, mag: f64) -> serde_json::Value {
    serde_json::json!({
        "kind": "force", "face_ref": face_ref, "face_center": [0.0, 0.0, 0.0],
        "face_normal": [0.0, 0.0, -1.0], "magnitude_n": mag,
        "use_vector_components": false, "components_n": [0.0, 0.0, -mag],
        "display_glyph": true, "glyph_scale": 1.0
    })
}

fn pressure_json(face_ref: &str, mag: f64) -> serde_json::Value {
    serde_json::json!({
        "kind": "pressure", "face_ref": face_ref, "face_center": [0.0, 0.0, 0.0],
        "face_normal": [0.0, 0.0, -1.0], "magnitude_mpa": mag,
        "display_glyph": true, "glyph_scale": 1.0
    })
}

fn gravity_json(edge_ref: &str, mag: f64) -> serde_json::Value {
    serde_json::json!({
        "kind": "gravity", "direction_edge_ref": edge_ref, "direction": [0.0, 0.0, -1.0],
        "reversed": false, "magnitude_mm_s2": mag, "use_vector_components": false,
        "components_mm_s2": [0.0, 0.0, -mag], "display_glyph": true
    })
}

fn moment_json(face_ref: &str, mag: f64) -> serde_json::Value {
    serde_json::json!({
        "kind": "moment", "face_ref": face_ref, "face_center": [0.0, 0.0, 0.0],
        "direction_edge_ref": "", "axis": [0.0, 0.0, 1.0],
        "magnitude_n_mm": mag, "display_glyph": true, "glyph_scale": 1.0
    })
}

fn bearing_json(face_ref: &str, mag: f64) -> serde_json::Value {
    serde_json::json!({
        "kind": "bearing", "face_ref": face_ref, "face_center": [0.0, 0.0, 0.0],
        "axis": [0.0, 0.0, 1.0], "magnitude_n": mag,
        "display_glyph": true, "glyph_scale": 1.0
    })
}

pub(super) type LoadMeta = (
    super::analysis_study::AnalysisItemKind,
    &'static str,
    &'static str,
    &'static str,
);

pub(super) fn load_meta(kind_str: Option<&str>) -> LoadMeta {
    use super::analysis_study::AnalysisItemKind as K;
    match kind_str {
        Some("pressure") => (K::Pressure, "/kind/magnitude_mpa", "MPa", "/kind/face_ref"),
        Some("gravity") => (
            K::Gravity,
            "/kind/magnitude_mm_s2",
            "mm/s^2",
            "/kind/direction_edge_ref",
        ),
        Some("moment") => (K::Moment, "/kind/magnitude_n_mm", "N mm", "/kind/face_ref"),
        Some("bearing") => (K::BearingLoad, "/kind/magnitude_n", "N", "/kind/face_ref"),
        _ => (K::Force, "/kind/magnitude_n", "N", "/kind/face_ref"),
    }
}
