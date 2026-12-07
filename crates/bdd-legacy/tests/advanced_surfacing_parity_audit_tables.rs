// SPDX-License-Identifier: GPL-2.0-only
//! Static 36-tool parity table for `advanced_surfacing_parity_audit`.

use oblikovati_gui::GuiSurfacingToolKind;

pub(super) type ToolParitySpec = (
    &'static str,
    &'static str,
    GuiSurfacingToolKind,
    &'static [(&'static str, &'static str)],
);

/// Complete 36-tool mapping from spec short ID, `FUNCTIONAL.md` folder, `GuiSurfacingToolKind`,
/// and key `(functional_md_needle, gui_label_needle)` pairs verified against
/// `tool_option_field_labels(kind, true)`.
pub(super) const CORE_TOOL_SPECS: [ToolParitySpec; 36] = [
    (
        "srf-skin",
        "skin-surface",
        GuiSurfacingToolKind::Skin,
        &[
            ("crown", "Crown"),
            ("rebuild", "Rebuild"),
            ("topology", "Topology"),
        ],
    ),
    (
        "srf-rail",
        "rail-surface",
        GuiSurfacingToolKind::Rail,
        &[("rail", "Crown")],
    ),
    (
        "srf-square",
        "square-surface",
        GuiSurfacingToolKind::Square,
        &[("boundary", "Crown")],
    ),
    (
        "srf-revolve",
        "revolve-class-a",
        GuiSurfacingToolKind::SurfaceRevolve,
        &[("angle", "Angle")],
    ),
    (
        "srf-primitive",
        "nurbs-primitives",
        GuiSurfacingToolKind::SurfacePrimitive,
        &[("radius", "Radius"), ("height", "Height")],
    ),
    (
        "srf-fillet",
        "class-a-surface-fillet",
        GuiSurfacingToolKind::SurfaceFillet,
        &[("radius", "Radius"), ("form factor", "Form Factor")],
    ),
    (
        "srf-trim",
        "trim-surface-class-a",
        GuiSurfacingToolKind::TrimSurface,
        &[("trim", "Trim Type")],
    ),
    (
        "srf-untrim",
        "untrim",
        GuiSurfacingToolKind::UntrimSurface,
        &[("face", "Face Index")],
    ),
    (
        "srf-extend",
        "extend-surface-class-a",
        GuiSurfacingToolKind::ExtendSurface,
        &[
            ("extend", "Extend Type"),
            ("merge", "Merge"),
            ("distance", "Distance"),
        ],
    ),
    (
        "srf-align",
        "align-continuity",
        GuiSurfacingToolKind::AlignSurface,
        &[("continuity", "Continuity")],
    ),
    (
        "srf-rebuild",
        "rebuild-surface",
        GuiSurfacingToolKind::RebuildSurface,
        &[("degree", "U Degree"), ("spans", "U Spans")],
    ),
    (
        "srf-fair",
        "smooth-surface",
        GuiSurfacingToolKind::FairSurface,
        &[
            ("smoothing factor", "Smoothing Factor"),
            ("smooth u", "Smooth U"),
            ("edge influence", "Edge Influence"),
        ],
    ),
    (
        "subd-prim",
        "subdiv-primitives",
        GuiSurfacingToolKind::SubdSurface,
        &[("subdiv", "Subdiv Levels"), ("crease", "Crease Sharpness")],
    ),
    (
        "crv-new-cv",
        "new-cv-curve",
        GuiSurfacingToolKind::CvCurve,
        &[("degree", "Degree")],
    ),
    (
        "crv-new-ep",
        "new-edit-point-curve",
        GuiSurfacingToolKind::EditPointCurve,
        &[("degree", "Degree")],
    ),
    (
        "crv-blend",
        "blend-curve",
        GuiSurfacingToolKind::BlendCurve,
        &[("continuity", "Continuity")],
    ),
    (
        "crv-keypoint",
        "keypoint-lines",
        GuiSurfacingToolKind::KeypointCurve,
        &[("radius", "Radius")],
    ),
    (
        "crv-fillet",
        "curve-fillet",
        GuiSurfacingToolKind::CurveFillet,
        &[("radius", "Radius")],
    ),
    (
        "crv-reverse",
        "reverse-curve",
        GuiSurfacingToolKind::ReverseCurve,
        &[],
    ),
    (
        "crv-rebuild",
        "rebuild-curve",
        GuiSurfacingToolKind::RebuildCurve,
        &[("degree", "Degree"), ("span", "Spans")],
    ),
    (
        "crv-fair",
        "fit-curve",
        GuiSurfacingToolKind::FairCurve,
        &[("smooth", "Smoothing Factor")],
    ),
    (
        "crv-planarize",
        "curve-planarize",
        GuiSurfacingToolKind::PlanarizeCurve,
        &[],
    ),
    (
        "crv-project-cos",
        "project-curve-on-surface",
        GuiSurfacingToolKind::ProjectCos,
        &[],
    ),
    (
        "crv-offset",
        "curve-cos-offset",
        GuiSurfacingToolKind::OffsetCurve,
        &[("distance", "Distance")],
    ),
    (
        "def-lattice",
        "lattice-rig",
        GuiSurfacingToolKind::LatticeFfd,
        &[("lattice", "Lattice U"), ("range", "Range Min")],
    ),
    (
        "def-bend",
        "bend-rig",
        GuiSurfacingToolKind::BendDeform,
        &[("bend", "Angle")],
    ),
    (
        "def-twist",
        "twist-rig",
        GuiSurfacingToolKind::TwistDeform,
        &[("axis", "Axis"), ("twist", "Rate Deg")],
    ),
    (
        "def-taper",
        "transformer-rig",
        GuiSurfacingToolKind::TaperDeform,
        &[("scale", "Factor")],
    ),
    (
        "def-stretch",
        "curve-stretch",
        GuiSurfacingToolKind::StretchDeform,
        &[("scale", "Scale"), ("axis", "Axis")],
    ),
    (
        "msh-nurbs-to-mesh",
        "nurbs-to-mesh",
        GuiSurfacingToolKind::NurbsToMesh,
        &[("resolution", "Resolution"), ("edge", "Max Edge Length")],
    ),
    (
        "msh-smooth",
        "mesh-smooth",
        GuiSurfacingToolKind::MeshSmooth,
        &[("iteration", "Iterations")],
    ),
    (
        "msh-reduce",
        "mesh-reduce",
        GuiSurfacingToolKind::MeshReduce,
        &[("triangle", "Target Triangles")],
    ),
    (
        "msh-hole-fill",
        "mesh-hole-fill",
        GuiSurfacingToolKind::MeshHoleFill,
        &[("fill", "Fill Mode"), ("boundary", "Max Boundary Edges")],
    ),
    (
        "msh-offset",
        "mesh-offset",
        GuiSurfacingToolKind::MeshOffset,
        &[("distance", "Distance")],
    ),
    (
        "msh-fit-nurbs",
        "surface-from-mesh",
        GuiSurfacingToolKind::FitNurbsFromMesh,
        &[("degree", "U Degree")],
    ),
    (
        "srf-edit-cvs",
        "transform-cv",
        GuiSurfacingToolKind::EditCvs,
        &[("normal", "Delta Normal")],
    ),
];

pub(super) const FORBIDDEN_PICK_DEMO_LABELS: [&str; 3] = ["Width", "Height", "Length"];
