// SPDX-License-Identifier: GPL-2.0-only
//! Curve, Edit CVs, Deform, and Mesh option-window schemas split from `surfacing_option_schema.rs`
//! (M49 Sections 5j–5l, #4250, #4251, #4261).

use super::{
    ALIGN_CONTINUITY, DEFORM_AXES, KEYPOINT_KINDS, KNOT_SPACINGS, MESH_HOLE_FILL_MODES,
    SurfacingOptionField, checkbox, dropdown, float, integer,
};
use crate::GuiSurfacingToolKind;

pub(super) fn ext_tool_option_schema(
    kind: GuiSurfacingToolKind,
) -> &'static [SurfacingOptionField] {
    macro_rules! fields {
        ($($item:expr),* $(,)?) => {
            const { &[$($item),*] }
        };
    }
    use GuiSurfacingToolKind as K;
    match kind {
        K::CvCurve => fields![
            integer("degree", "Degree", 3.0, 1, 7, false),
            dropdown("knot_spacing", "Knot Spacing", 0.0, KNOT_SPACINGS),
            checkbox("progressive_degree", "Progressive Degree", 1.0),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 1.0, 0.25, Some(0.001), None, true),
        ],
        K::EditPointCurve => fields![
            integer("degree", "Degree", 3.0, 1, 7, false),
            dropdown("knot_spacing", "Knot Spacing", 0.0, KNOT_SPACINGS),
            checkbox("progressive_degree", "Progressive Degree", 0.0),
            float("length", "Length", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 1.0, 0.25, Some(0.001), None, true),
        ],
        K::BlendCurve => fields![
            dropdown(
                "start_continuity",
                "Start Continuity",
                1.0,
                ALIGN_CONTINUITY
            ),
            dropdown("end_continuity", "End Continuity", 1.0, ALIGN_CONTINUITY),
            float(
                "start_scale",
                "Start Scale",
                1.0,
                0.1,
                Some(0.01),
                None,
                false
            ),
            float("end_scale", "End Scale", 1.0, 0.1, Some(0.01), None, false),
            checkbox("flip_start", "Flip Start", 0.0),
            checkbox("flip_end", "Flip End", 0.0),
            float("gap", "Gap", 2.0, 0.25, Some(0.0), None, true),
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
            float(
                "smoothing_factor",
                "Smoothing Factor",
                0.5,
                0.05,
                Some(0.01),
                Some(1.0),
                false
            ),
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
            float(
                "range_min",
                "Range Min",
                0.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float(
                "range_max",
                "Range Max",
                1.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            integer("lattice_u", "Lattice U", 3.0, 2, 8, false),
            integer("lattice_v", "Lattice V", 3.0, 2, 8, false),
            integer("lattice_w", "Lattice W", 2.0, 2, 8, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::BendDeform => fields![
            float("angle_deg", "Angle Deg", 20.0, 5.0, None, None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float(
                "range_min",
                "Range Min",
                0.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float(
                "range_max",
                "Range Max",
                1.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::TwistDeform => fields![
            float("rate_deg", "Rate Deg", 15.0, 5.0, None, None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float(
                "range_min",
                "Range Min",
                0.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float(
                "range_max",
                "Range Max",
                1.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::TaperDeform => fields![
            float("factor", "Factor", 0.15, 0.05, None, None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float(
                "range_min",
                "Range Min",
                0.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float(
                "range_max",
                "Range Max",
                1.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::StretchDeform => fields![
            float("scale", "Scale", 1.5, 0.1, Some(0.01), None, false),
            dropdown("axis", "Axis", 0.0, DEFORM_AXES),
            float(
                "range_min",
                "Range Min",
                0.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float(
                "range_max",
                "Range Max",
                1.0,
                0.1,
                Some(0.0),
                Some(1.0),
                false
            ),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
            float("height", "Height", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::NurbsToMesh => fields![
            integer("resolution", "Resolution", 8.0, 2, 64, false),
            float(
                "max_edge_length",
                "Max Edge Length",
                1.0,
                0.25,
                Some(0.05),
                Some(100.0),
                false
            ),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::MeshSmooth => fields![
            integer("iterations", "Iterations", 3.0, 1, 100, false),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::MeshReduce => fields![
            integer(
                "target_triangles",
                "Target Triangles",
                12.0,
                4,
                100_000,
                false
            ),
            float("width", "Width", 4.0, 0.5, Some(0.001), None, true),
        ],
        K::MeshHoleFill => fields![
            dropdown("fill_mode", "Fill Mode", 0.0, MESH_HOLE_FILL_MODES),
            integer(
                "max_boundary_edges",
                "Max Boundary Edges",
                64.0,
                3,
                1000,
                false
            ),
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
        _ => &[],
    }
}
