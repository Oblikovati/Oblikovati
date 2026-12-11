// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PanelSection` builders for Class-A Surfacing tools (F01-F03).

use super::SurfacingPanelKind as K;
use oblikovati_command_core::{PanelControlSpec, PanelSection, SelectorKind};
use oblikovati_foundation::Dimension;

pub(super) fn build_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::ConstructionPlane
        | K::ConstructionPoint
        | K::ConstructionVector
        | K::PickFilter
        | K::StudioCamera => build_f01_sections(kind),
        K::SymmetryPlane
        | K::CvSculpt
        | K::MoveCvNormal
        | K::ProportionalCvMod
        | K::TransformObject
        | K::SetPivot
        | K::SurfaceArray => build_f02_sections(kind),
        K::CvCurve
        | K::EditPointCurve
        | K::KeypointCurve
        | K::BlendCurve
        | K::CurveFillet
        | K::OffsetCurve
        | K::SectionCurve => build_f03_sections(kind),
        K::Skin
        | K::Rail
        | K::Square
        | K::SurfaceRevolve
        | K::SurfacePrimitive
        | K::SetPlanar
        | K::SurfaceOffset => super::sections_f04_f07::build_f04_sections(kind),
        K::SurfaceFillet | K::FreeformBlend | K::Flange | K::BallCorner | K::TubeFlange => {
            super::sections_f04_f07::build_f05_sections(kind)
        }
        K::TrimSurface
        | K::UntrimSurface
        | K::ExtendSurface
        | K::ReverseSurface
        | K::ShellBoolean => super::sections_f04_f07::build_f06_sections(kind),
        K::AlignSurface
        | K::RebuildSurface
        | K::FairSurface
        | K::RebuildCurve
        | K::FairCurve
        | K::PlanarizeCurve => super::sections_f04_f07::build_f07_sections(kind),
        K::DiagnosticShading
        | K::CurvatureComb
        | K::SurfaceCurvature
        | K::DraftAnalysis
        | K::ZebraAnalysis
        | K::ContinuityCheck => super::sections_f08_f13::build_f08_sections(kind),
        K::DeviationMap
        | K::PointLocator
        | K::CurveCurvatureLocator
        | K::SurfaceContinuityLocator
        | K::MeasureDistance
        | K::MinMaxGap => super::sections_f08_f13::build_f09_sections(kind),
        K::SubdPrimitive
        | K::SubdExtrude
        | K::SubdCrease
        | K::SubdBridge
        | K::SubdToNurbs
        | K::SubdAlignToCurve => super::sections_f08_f13::build_f10_sections(kind),
        K::NurbsToMesh
        | K::MeshSmooth
        | K::MeshReduce
        | K::MeshHoleFill
        | K::MeshOffset
        | K::FitNurbsFromMesh => super::sections_f08_f13::build_f11_sections(kind),
        K::LatticeFfd
        | K::BendDeform
        | K::TwistDeform
        | K::TaperDeform
        | K::StretchDeform
        | K::CanvasMarkup => super::sections_f08_f13::build_f12_sections(kind),
        K::LayerCollections
        | K::DisplayStyle
        | K::StudioLighting
        | K::StageWorkspace
        | K::TurntableAnimation => super::sections_f08_f13::build_f13_sections(kind),
    }
}

fn build_f01_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::ConstructionPlane => vec![section(
            "plane_ref",
            "Reference",
            vec![
                selector(
                    "reference",
                    "Reference Plane",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                quantity("offset", "Offset", Dimension::Length, "20 mm"),
                toggle("flip_normal", "Flip Normal", false),
            ],
        )],
        K::ConstructionPoint => vec![section(
            "point_def",
            "Position",
            vec![
                choice(
                    "mode",
                    "Mode",
                    &["Position", "On Curve", "Intersection"],
                    "Position",
                ),
                quantity("x", "X", Dimension::Length, "0 mm"),
                quantity("y", "Y", Dimension::Length, "0 mm"),
                quantity("z", "Z", Dimension::Length, "0 mm"),
            ],
        )],
        K::ConstructionVector => vec![section(
            "vector_def",
            "Vector",
            vec![
                choice(
                    "mode",
                    "Definition",
                    &["Two Points", "Normal to Surface", "Axis"],
                    "Two Points",
                ),
                quantity("length", "Length", Dimension::Length, "50 mm"),
                toggle("reverse", "Reverse Direction", false),
            ],
        )],
        K::PickFilter => vec![section(
            "pick_mode",
            "Filter",
            vec![
                choice(
                    "entity_kind",
                    "Pick Mode",
                    &[
                        "Object",
                        "CV",
                        "Hull",
                        "Edit Point",
                        "Edge",
                        "Curve on Surface",
                        "Face",
                        "SubDiv",
                    ],
                    "Object",
                ),
                toggle("pick_chain", "Tangent Chain", false),
                toggle("pick_visible_only", "Visible Only", true),
            ],
        )],
        K::StudioCamera => vec![section(
            "camera",
            "Camera",
            vec![
                quantity("fov", "Field of View", Dimension::Angle, "45 deg"),
                quantity("near_clip", "Near Clip", Dimension::Length, "1 mm"),
                toggle("true_scale", "1:1 True Scale", false),
            ],
        )],
        _ => Vec::new(),
    }
}

fn build_f02_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::SymmetryPlane => vec![section(
            "symmetry",
            "Symmetry",
            vec![
                selector(
                    "work_plane",
                    "Work Plane",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                choice(
                    "continuity",
                    "Centerline Continuity",
                    &["None", "G1", "G2"],
                    "G1",
                ),
                toggle("enabled", "Show Symmetry Mirror", true),
                toggle("show_zebra", "Show Zebra Stripes", false),
            ],
        )],
        K::CvSculpt => vec![section(
            "cv_sculpt",
            "CV Displacement",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                choice("frame", "Move Frame", &["NUV", "XYZ", "Slide"], "NUV"),
                quantity("delta_u", "Delta U", Dimension::Length, "0 mm"),
                quantity("delta_v", "Delta V", Dimension::Length, "0 mm"),
                quantity("delta_n", "Delta N", Dimension::Length, "10 mm"),
            ],
        )],
        K::MoveCvNormal => vec![section(
            "move_cv_normal",
            "Normal Offset",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                quantity("distance", "Normal Distance", Dimension::Length, "5 mm"),
                toggle("preserve_tangent", "Lock Boundary Tangents", true),
            ],
        )],
        K::ProportionalCvMod => vec![section(
            "proportional_cv",
            "Proportional Falloff",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                quantity("radius", "Falloff Radius", Dimension::Length, "40 mm"),
                choice(
                    "falloff",
                    "Falloff Profile",
                    &["Linear", "Smooth", "Bell"],
                    "Smooth",
                ),
                quantity("delta_n", "Crown Offset", Dimension::Length, "10 mm"),
            ],
        )],
        K::TransformObject => vec![section(
            "transform",
            "Transform",
            vec![
                selector("targets", "Objects", SelectorKind::Body, 1, None),
                choice(
                    "mode",
                    "Operation",
                    &["Move", "Rotate", "Uniform Scale", "Non-Proportional Scale"],
                    "Move",
                ),
                quantity("distance", "Distance", Dimension::Length, "10 mm"),
                quantity("angle", "Angle", Dimension::Angle, "0 deg"),
            ],
        )],
        K::SetPivot => vec![section(
            "pivot",
            "Pivot & Local Axes",
            vec![
                selector("target", "Object", SelectorKind::Body, 1, Some(1)),
                choice(
                    "placement",
                    "Placement",
                    &["Center Pivot", "Origin", "Custom Point"],
                    "Center Pivot",
                ),
                toggle("align_to_plane", "Align Local Axes to Work Plane", false),
            ],
        )],
        K::SurfaceArray => vec![section(
            "array",
            "Array Layout",
            vec![
                selector("source", "Source Geometry", SelectorKind::Body, 1, None),
                choice(
                    "kind",
                    "Array Type",
                    &["Linear", "Path", "Surface UV"],
                    "Linear",
                ),
                text("count", "Instance Count", "4"),
                quantity("spacing", "Spacing", Dimension::Length, "25 mm"),
            ],
        )],
        _ => Vec::new(),
    }
}

fn build_f03_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::CvCurve => vec![section(
            "cv_curve",
            "CV Curve",
            vec![
                choice("degree", "Degree", &["1", "2", "3", "5", "7"], "3"),
                choice("knots", "Knot Spacing", &["Chord", "Uniform"], "Chord"),
                toggle("closed", "Closed Periodic", false),
            ],
        )],
        K::EditPointCurve => vec![section(
            "ep_curve",
            "Edit-Point Curve",
            vec![
                choice("degree", "Degree", &["2", "3", "5"], "3"),
                choice(
                    "param",
                    "Parameterization",
                    &["Chord", "Centripetal", "Uniform"],
                    "Chord",
                ),
                toggle("show_comb", "Show Curvature Comb", false),
            ],
        )],
        K::KeypointCurve => vec![section(
            "kp_curve",
            "Keypoint Shape",
            vec![
                choice(
                    "shape",
                    "Primitive",
                    &["Line", "3-Point Arc", "Circle", "Ellipse"],
                    "3-Point Arc",
                ),
                quantity("radius", "Radius", Dimension::Length, "25 mm"),
                quantity("sweep", "Sweep Angle", Dimension::Angle, "180 deg"),
            ],
        )],
        K::BlendCurve => vec![section(
            "blend_curve",
            "Class-A Blend",
            vec![
                selector("curves", "Input Curves", SelectorKind::Edge, 2, Some(2)),
                choice(
                    "start_continuity",
                    "Start Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                choice(
                    "end_continuity",
                    "End Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                quantity("start_scale", "Start Scale", Dimension::Unitless, "1.0"),
                quantity("end_scale", "End Scale", Dimension::Unitless, "1.0"),
            ],
        )],
        K::CurveFillet => vec![section(
            "curve_fillet",
            "Curve Fillet",
            vec![
                selector("curves", "Curves", SelectorKind::Edge, 2, Some(2)),
                quantity("radius", "Radius", Dimension::Length, "15 mm"),
                choice(
                    "continuity",
                    "Continuity",
                    &["Circular", "G2 Curvature", "G3"],
                    "G2 Curvature",
                ),
                toggle("trim_inputs", "Trim Original Curves", true),
            ],
        )],
        K::OffsetCurve => vec![section(
            "offset_curve",
            "Offset Curve",
            vec![
                selector("curve", "Source Curve", SelectorKind::Edge, 1, Some(1)),
                quantity("distance", "Offset Distance", Dimension::Length, "10 mm"),
                toggle("both_sides", "Both Sides", false),
            ],
        )],
        K::SectionCurve => vec![section(
            "section_curve",
            "Section Curve",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                selector(
                    "plane",
                    "Cutting Plane",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                choice("degree", "Fit Degree", &["2", "3", "5"], "3"),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(crate) fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

pub(crate) fn selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count,
        max_count,
        selected_count: 0,
    }
}

pub(crate) fn quantity(
    id: &str,
    label: &str,
    dimension: Dimension,
    expr: &str,
) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expr.into(),
        parameter_menu: true,
    }
}

pub(crate) fn choice(id: &str, label: &str, options: &[&str], selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected: selected.into(),
        radio: false,
    }
}

pub(crate) fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

pub(super) fn text(id: &str, label: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required: true,
    }
}
