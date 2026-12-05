// SPDX-License-Identifier: GPL-2.0-only
//! Alias-parity option-window field schemas, typed widgets, and pick-mode visibility rules
//! for Class-A surfacing tools (M49 Sections 5j–5l, #4251).

use crate::GuiSurfacingToolKind;

/// Interactive control widget rendered for a surfacing tool option field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SurfacingOptionWidget {
    /// Typed dropdown storing the selected option index (`0.0..=N`).
    Dropdown(&'static [&'static str]),
    /// Boolean checkbox storing `0.0` (unchecked) or `1.0` (checked).
    Checkbox,
    /// Integer stepper storing whole numbers clamped to `[min, max]`.
    Integer { min: i32, max: i32 },
    /// Floating-point numeric input with optional inclusive bounds.
    Float {
        step: f64,
        min: Option<f64>,
        max: Option<f64>,
    },
}

/// Declarative descriptor for a single option-window control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacingOptionField {
    /// Parameter key in `SurfacingToolSession::params`.
    pub key: &'static str,
    /// Visible Alias-parity label in the floating option window.
    pub label: &'static str,
    /// Default numeric value stored in `params` and restored by `Reset`.
    pub default_value: f64,
    /// Widget type (dropdown, checkbox, integer, or float).
    pub widget: SurfacingOptionWidget,
    /// When `true`, hidden while `pick_mode == true` and revealed only under Demo Defaults.
    pub demo_only: bool,
}

const PRIMITIVE_LABELS: &[&str] = &["Plane", "Cylinder", "Sphere", "Cone", "Torus", "Cube"];
const SKIN_CROWN_MODES: &[&str] = &["Proportional", "Fixed"];
const SKIN_FLOW_MODES: &[&str] = &["Free", "Tangent", "Curvature"];
const SKIN_TOPOLOGY_MODES: &[&str] = &["Single", "Multi"];
const EXTEND_TYPES: &[&str] = &["Linear", "Extrapolate", "Circular", "AlongEdge"];
const BOUNDARY_EDGES: &[&str] = &["U Min", "U Max", "V Min", "V Max"];
const TRIM_TYPES: &[&str] = &["Keep Inside", "Keep Outside", "Divide"];
const ALIGN_CONTINUITY: &[&str] = &["G0 Position", "G1 Tangent", "G2 Curvature", "G3 Torsion"];
const ALIGN_MODIFY: &[&str] = &["Project", "Edge"];
const FILLET_SECTION_MODES: &[&str] = &[
    "G0 Chamfer",
    "Circular",
    "G1 Tangent",
    "Chordal",
    "G2 Curvature",
    "G3 Curvature",
];
const FILLET_CONTINUITY: &[&str] = &["G0 Position", "G1 Tangent", "G2 Curvature", "G3 Curvature"];
const KEYPOINT_KINDS: &[&str] = &["Line", "Arc", "Circle"];
const RAIL_GEN_MODES: &[&str] = &["Natural", "Parallel"];
const DEFORM_AXES: &[&str] = &["X", "Y", "Z"];
const MESH_HOLE_FILL_MODES: &[&str] = &["Flat", "Smooth", "Tangent"];
const REVOLVE_AXES: &[&str] = &["Z Axis", "X Axis", "Y Axis"];

const fn dropdown(
    key: &'static str,
    label: &'static str,
    default_value: f64,
    options: &'static [&'static str],
) -> SurfacingOptionField {
    SurfacingOptionField {
        key,
        label,
        default_value,
        widget: SurfacingOptionWidget::Dropdown(options),
        demo_only: false,
    }
}

const fn checkbox(
    key: &'static str,
    label: &'static str,
    default_value: f64,
) -> SurfacingOptionField {
    SurfacingOptionField {
        key,
        label,
        default_value,
        widget: SurfacingOptionWidget::Checkbox,
        demo_only: false,
    }
}

const fn integer(
    key: &'static str,
    label: &'static str,
    default_value: f64,
    min: i32,
    max: i32,
    demo_only: bool,
) -> SurfacingOptionField {
    SurfacingOptionField {
        key,
        label,
        default_value,
        widget: SurfacingOptionWidget::Integer { min, max },
        demo_only,
    }
}

const fn float(
    key: &'static str,
    label: &'static str,
    default_value: f64,
    step: f64,
    min: Option<f64>,
    max: Option<f64>,
    demo_only: bool,
) -> SurfacingOptionField {
    SurfacingOptionField {
        key,
        label,
        default_value,
        widget: SurfacingOptionWidget::Float { step, min, max },
        demo_only,
    }
}

/// Returns `true` when the tool requires picked document geometry or placed points in pick mode.
pub fn tool_requires_picks(kind: GuiSurfacingToolKind) -> bool {
    !matches!(
        kind,
        GuiSurfacingToolKind::SurfacePrimitive | GuiSurfacingToolKind::SubdSurface
    )
}

/// Complete ordered schema of option-window fields for `kind` (including demo-only defaults).
pub fn tool_option_schema(kind: GuiSurfacingToolKind) -> &'static [SurfacingOptionField] {
    macro_rules! fields {
        ($($item:expr),* $(,)?) => {
            const { &[$($item),*] }
        };
    }
    use GuiSurfacingToolKind as K;
    match kind {
        K::Skin => fields![
            dropdown("crown_mode", "Crown Mode", 0.0, SKIN_CROWN_MODES),
            float("crown", "Crown", 0.0, 0.1, None, None, false),
            checkbox("explicit_control", "Explicit Control", 0.0),
            checkbox("rebuild", "Rebuild", 0.0),
            integer("rebuild_spans", "Rebuild Spans", 4.0, 1, 32, false),
            dropdown("flow_control_start", "Flow Control Start", 0.0, SKIN_FLOW_MODES),
            dropdown("flow_control_end", "Flow Control End", 0.0, SKIN_FLOW_MODES),
            dropdown("topology", "Topology", 0.0, SKIN_TOPOLOGY_MODES),
            float("min_span", "Min Span", 0.01, 0.01, Some(0.0001), None, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
            integer("sections", "Sections", 2.0, 2, 16, true),
        ],
        K::Rail => fields![
            float("crown", "Crown", 0.0, 0.1, None, None, false),
            dropdown("continuity", "Continuity", 1.0, ALIGN_CONTINUITY),
            dropdown("generation_mode", "Generation Mode", 0.0, RAIL_GEN_MODES),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 2.0, 0.5, Some(0.001), None, true),
        ],
        K::Square => fields![
            float("crown", "Crown", 0.0, 0.1, None, None, false),
            dropdown("boundary_continuity", "Boundary Continuity", 1.0, ALIGN_CONTINUITY),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::SurfaceRevolve => fields![
            dropdown("axis", "Axis", 0.0, REVOLVE_AXES),
            float(
                "angle_deg",
                "Angle Deg",
                180.0,
                5.0,
                Some(0.1),
                Some(360.0),
                false,
            ),
            float("radius", "Radius", 2.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 3.0, 0.5, Some(0.001), None, true),
        ],
        K::SurfacePrimitive => fields![
            dropdown("primitive_kind", "Primitive", 0.0, PRIMITIVE_LABELS),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, false),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, false),
            float("depth", "Depth", 4.0, 0.5, Some(0.001), None, false),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, false),
            float("radius", "Radius", 2.0, 0.5, Some(0.001), None, false),
            float("bottom_radius", "Bottom Radius", 2.0, 0.5, Some(0.001), None, false),
            float("top_radius", "Top Radius", 1.0, 0.5, Some(0.0), None, false),
            float("major_radius", "Major Radius", 4.0, 0.5, Some(0.001), None, false),
            float("minor_radius", "Minor Radius", 1.0, 0.25, Some(0.001), None, false),
        ],
        K::SurfaceFillet => fields![
            dropdown("section_mode", "Section Mode", 1.0, FILLET_SECTION_MODES),
            dropdown("continuity", "Continuity", 1.0, FILLET_CONTINUITY),
            float("radius", "Radius", 1.0, 0.25, Some(0.001), None, false),
            float("form_factor", "Form Factor", 1.0, 0.1, Some(0.01), None, false),
            integer("u_samples", "U Samples", 9.0, 3, 64, false),
            checkbox("flip_normal_a", "Flip Normal A", 0.0),
            checkbox("flip_normal_b", "Flip Normal B", 1.0),
        ],
        K::TrimSurface => fields![
            dropdown("trim_type", "Trim Type", 0.0, TRIM_TYPES),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
            float("u_min", "U Min", 0.2, 0.05, Some(0.01), Some(0.99), true),
            float("u_max", "U Max", 0.8, 0.05, Some(0.01), Some(0.99), true),
            float("v_min", "V Min", 0.2, 0.05, Some(0.01), Some(0.99), true),
            float("v_max", "V Max", 0.8, 0.05, Some(0.01), Some(0.99), true),
        ],
        K::UntrimSurface => fields![
            integer("face_index", "Face Index", 0.0, 0, 64, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::ExtendSurface => fields![
            dropdown("mode", "Extend Type", 0.0, EXTEND_TYPES),
            dropdown("edge", "Edge", 1.0, BOUNDARY_EDGES),
            checkbox("merge", "Merge", 0.0),
            float("distance", "Distance", 2.0, 0.5, Some(0.001), None, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::AlignSurface => fields![
            dropdown("continuity", "Continuity", 2.0, ALIGN_CONTINUITY),
            dropdown("modify", "Modify", 0.0, ALIGN_MODIFY),
            float("gap", "Gap", 0.2, 0.05, Some(0.0), None, false),
            float("tangent_scale", "Tangent", 1.0, 0.1, Some(0.01), None, false),
            float(
                "curvature_scale",
                "Curvature",
                1.0,
                0.1,
                Some(0.01),
                None,
                false,
            ),
        ],
        K::RebuildSurface => fields![
            integer("u_degree", "U Degree", 3.0, 1, 7, false),
            integer("v_degree", "V Degree", 3.0, 1, 7, false),
            integer("u_spans", "U Spans", 2.0, 1, 32, false),
            integer("v_spans", "V Spans", 2.0, 1, 32, false),
            checkbox("non_rational", "Non-Rational", 0.0),
            float(
                "max_deviation",
                "Max Deviation",
                0.01,
                0.005,
                Some(0.0),
                None,
                false,
            ),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::FairSurface => fields![
            float(
                "smoothing_factor",
                "Smoothing Factor",
                0.5,
                0.05,
                Some(0.01),
                Some(1.0),
                false,
            ),
            integer("iterations", "Iterations", 6.0, 1, 100, false),
            checkbox("lock_boundary", "Lock Boundary", 1.0),
            checkbox("smooth_u", "Smooth U", 1.0),
            checkbox("smooth_v", "Smooth V", 1.0),
            float(
                "edge_influence",
                "Edge Influence",
                1.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false,
            ),
        ],
        K::SubdSurface => fields![
            float("width", "Width", 4.0, 0.5, Some(0.001), None, false),
            float("depth", "Depth", 4.0, 0.5, Some(0.001), None, false),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, false),
            integer("subdiv_levels", "Subdiv Levels", 2.0, 2, 4, false),
            float(
                "crease_sharpness",
                "Crease Sharpness",
                0.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false,
            ),
        ],
        K::CvCurve | K::EditPointCurve => fields![
            integer("degree", "Degree", 3.0, 1, 7, false),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 1.0, 0.25, Some(0.001), None, true),
        ],
        K::BlendCurve => fields![
            dropdown("continuity", "Continuity", 2.0, ALIGN_CONTINUITY),
            float("gap", "Gap", 2.0, 0.25, Some(0.0), None, true),
            float("scale", "Scale", 1.0, 0.1, Some(0.01), None, false),
        ],
        K::KeypointCurve => fields![
            dropdown("kind", "Kind", 0.0, KEYPOINT_KINDS),
            float("radius", "Radius", 2.0, 0.5, Some(0.001), None, false),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::CurveFillet => fields![
            float("radius", "Radius", 1.0, 0.25, Some(0.001), None, false),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::ReverseCurve | K::PlanarizeCurve => fields![
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 1.0, 0.25, Some(0.001), None, true),
        ],
        K::RebuildCurve => fields![
            integer("degree", "Degree", 3.0, 1, 7, false),
            integer("spans", "Spans", 4.0, 1, 64, false),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 1.0, 0.25, Some(0.001), None, true),
        ],
        K::FairCurve => fields![
            float("smoothing_factor", "Smoothing Factor", 0.5, 0.05, Some(0.01), Some(1.0), false),
            integer("iterations", "Iterations", 6.0, 1, 100, false),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 1.0, 0.25, Some(0.001), None, true),
        ],
        K::ProjectCos => fields![
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::OffsetCurve => fields![
            float("distance", "Distance", 1.0, 0.25, None, None, false),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::EditCvs => fields![
            integer("u_index", "CV U Index", 1.0, 0, 64, false),
            integer("v_index", "CV V Index", 1.0, 0, 64, false),
            float("delta_u", "Delta U", 0.0, 0.1, None, None, false),
            float("delta_v", "Delta V", 0.0, 0.1, None, None, false),
            float("delta_n", "Delta Normal", 0.5, 0.1, None, None, false),
        ],
        K::LatticeFfd => fields![
            float("displacement", "Displacement", 0.8, 0.1, None, None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float("range_min", "Range Min", 0.0, 0.1, Some(0.0), Some(1.0), false),
            float("range_max", "Range Max", 1.0, 0.1, Some(0.0), Some(1.0), false),
            integer("lattice_u", "Lattice U", 3.0, 2, 8, false),
            integer("lattice_v", "Lattice V", 3.0, 2, 8, false),
            integer("lattice_w", "Lattice W", 2.0, 2, 8, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::BendDeform => fields![
            float("angle_deg", "Angle Deg", 20.0, 5.0, None, None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float("range_min", "Range Min", 0.0, 0.1, Some(0.0), Some(1.0), false),
            float("range_max", "Range Max", 1.0, 0.1, Some(0.0), Some(1.0), false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::TwistDeform => fields![
            float("rate_deg", "Rate Deg", 15.0, 5.0, None, None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float("range_min", "Range Min", 0.0, 0.1, Some(0.0), Some(1.0), false),
            float("range_max", "Range Max", 1.0, 0.1, Some(0.0), Some(1.0), false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::TaperDeform => fields![
            float("factor", "Factor", 0.15, 0.05, None, None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float("range_min", "Range Min", 0.0, 0.1, Some(0.0), Some(1.0), false),
            float("range_max", "Range Max", 1.0, 0.1, Some(0.0), Some(1.0), false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::StretchDeform => fields![
            float("scale", "Scale", 1.5, 0.1, Some(0.01), None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float("range_min", "Range Min", 0.0, 0.1, Some(0.0), Some(1.0), false),
            float("range_max", "Range Max", 1.0, 0.1, Some(0.0), Some(1.0), false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::NurbsToMesh => fields![
            integer("resolution", "Resolution", 8.0, 2, 64, false),
            float("max_edge_length", "Max Edge Length", 1.0, 0.25, Some(0.05), Some(100.0), false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::MeshSmooth => fields![
            integer("iterations", "Iterations", 3.0, 1, 100, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::MeshReduce => fields![
            integer("target_triangles", "Target Triangles", 12.0, 4, 100_000, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::MeshHoleFill => fields![
            dropdown("fill_mode", "Fill Mode", 0.0, MESH_HOLE_FILL_MODES),
            integer("max_boundary_edges", "Max Boundary Edges", 64.0, 3, 1000, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::MeshOffset => fields![
            float("distance", "Distance", 0.5, 0.1, None, None, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::FitNurbsFromMesh => fields![
            integer("u_degree", "U Degree", 3.0, 1, 7, false),
            integer("v_degree", "V Degree", 3.0, 1, 7, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
    }
}

/// Returns the visible option-window fields for `kind` given `pick_mode`.
///
/// For input-requiring tools (`tool_requires_picks(kind)`), demo-only fields are hidden
/// while `pick_mode == true` and revealed only when the user enables Demo Defaults (`pick_mode == false`).
pub fn tool_option_fields(kind: GuiSurfacingToolKind, pick_mode: bool) -> Vec<SurfacingOptionField> {
    let hide_demo = pick_mode && tool_requires_picks(kind);
    tool_option_schema(kind)
        .iter()
        .copied()
        .filter(|field| !(hide_demo && field.demo_only))
        .collect()
}

/// Returns the visible option-window fields for `kind` given `pick_mode` and current `params`.
/// For `SurfacePrimitive`, dynamically filters to ONLY the dimensions belonging to the selected
/// primitive kind (`Plane`, `Cylinder`, `Sphere`, `Cone`, `Torus`, `Cube`).
pub fn tool_option_fields_for_params(
    kind: GuiSurfacingToolKind,
    pick_mode: bool,
    params: &std::collections::BTreeMap<String, f64>,
) -> Vec<SurfacingOptionField> {
    if kind == GuiSurfacingToolKind::SurfacePrimitive {
        let prim = params
            .get("primitive_kind")
            .copied()
            .unwrap_or(0.0)
            .round()
            .max(0.0) as usize;
        let allowed: &[&str] = match prim {
            0 => &["primitive_kind", "width", "length"],
            1 => &["primitive_kind", "radius", "height"],
            2 => &["primitive_kind", "radius"],
            3 => &["primitive_kind", "bottom_radius", "top_radius", "height"],
            4 => &["primitive_kind", "major_radius", "minor_radius"],
            _ => &["primitive_kind", "width", "depth", "height"],
        };
        let schema = tool_option_schema(kind);
        return allowed
            .iter()
            .filter_map(|key| schema.iter().find(|f| f.key == *key).copied())
            .collect();
    }
    tool_option_fields(kind, pick_mode)
}

/// Returns the ordered visible field labels for `kind`, `pick_mode`, and current `params`.
pub fn tool_option_field_labels_for_params(
    kind: GuiSurfacingToolKind,
    pick_mode: bool,
    params: &std::collections::BTreeMap<String, f64>,
) -> Vec<&'static str> {
    tool_option_fields_for_params(kind, pick_mode, params)
        .into_iter()
        .map(|field| field.label)
        .collect()
}

/// Returns the ordered list of visible option-window field labels for `kind` and `pick_mode`.
///
/// Example: `tool_option_field_labels(GuiSurfacingToolKind::Skin, true)` excludes `"Width"`,
/// `"Length"`, and `"Sections"`.
pub fn tool_option_field_labels(kind: GuiSurfacingToolKind, pick_mode: bool) -> Vec<&'static str> {
    tool_option_fields(kind, pick_mode)
        .into_iter()
        .map(|field| field.label)
        .collect()
}
