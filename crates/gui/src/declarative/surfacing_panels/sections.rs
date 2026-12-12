// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PanelSection` lookup table for Class-A Surfacing tools (F01-F03).

use super::SurfacingPanelKind as K;
use crate::declarative::property_panel::blueprint::{
    SectionBlueprint, chc, materialize_sections, qty, sec, sel, tog, txt,
};
use oblikovati_command_core::{PanelSection, SelectorKind};
use oblikovati_foundation::Dimension;

const SECTIONS_F01_F03: &[(K, &[SectionBlueprint])] = &[
    (
        K::ConstructionPlane,
        &[sec(
            "plane_ref",
            "Reference",
            &[
                sel(
                    "reference",
                    "Reference Plane",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                qty("offset", "Offset", Dimension::Length, "20 mm"),
                tog("flip_normal", "Flip Normal", false),
            ],
        )],
    ),
    (
        K::ConstructionPoint,
        &[sec(
            "point_def",
            "Position",
            &[
                chc(
                    "mode",
                    "Mode",
                    &["Position", "On Curve", "Intersection"],
                    "Position",
                ),
                qty("x", "X", Dimension::Length, "0 mm"),
                qty("y", "Y", Dimension::Length, "0 mm"),
                qty("z", "Z", Dimension::Length, "0 mm"),
            ],
        )],
    ),
    (
        K::ConstructionVector,
        &[sec(
            "vector_def",
            "Vector",
            &[
                chc(
                    "mode",
                    "Definition",
                    &["Two Points", "Normal to Surface", "Axis"],
                    "Two Points",
                ),
                qty("length", "Length", Dimension::Length, "50 mm"),
                tog("reverse", "Reverse Direction", false),
            ],
        )],
    ),
    (
        K::PickFilter,
        &[sec(
            "pick_mode",
            "Filter",
            &[
                chc(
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
                tog("pick_chain", "Tangent Chain", false),
                tog("pick_visible_only", "Visible Only", true),
            ],
        )],
    ),
    (
        K::StudioCamera,
        &[sec(
            "camera",
            "Camera",
            &[
                qty("fov", "Field of View", Dimension::Angle, "45 deg"),
                qty("near_clip", "Near Clip", Dimension::Length, "1 mm"),
                tog("true_scale", "1:1 True Scale", false),
            ],
        )],
    ),
    (
        K::SymmetryPlane,
        &[sec(
            "symmetry",
            "Symmetry",
            &[
                sel(
                    "work_plane",
                    "Work Plane",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                chc(
                    "continuity",
                    "Centerline Continuity",
                    &["None", "G1", "G2"],
                    "G1",
                ),
                tog("enabled", "Show Symmetry Mirror", true),
                tog("show_zebra", "Show Zebra Stripes", false),
            ],
        )],
    ),
    (
        K::CvSculpt,
        &[sec(
            "cv_sculpt",
            "CV Displacement",
            &[
                sel("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                chc("frame", "Move Frame", &["NUV", "XYZ", "Slide"], "NUV"),
                qty("delta_u", "Delta U", Dimension::Length, "0 mm"),
                qty("delta_v", "Delta V", Dimension::Length, "0 mm"),
                qty("delta_n", "Delta N", Dimension::Length, "10 mm"),
            ],
        )],
    ),
    (
        K::MoveCvNormal,
        &[sec(
            "move_cv_normal",
            "Normal Offset",
            &[
                sel("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                qty("distance", "Normal Distance", Dimension::Length, "5 mm"),
                tog("preserve_tangent", "Lock Boundary Tangents", true),
            ],
        )],
    ),
    (
        K::ProportionalCvMod,
        &[sec(
            "proportional_cv",
            "Proportional Falloff",
            &[
                sel("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                qty("radius", "Falloff Radius", Dimension::Length, "40 mm"),
                chc(
                    "falloff",
                    "Falloff Profile",
                    &["Linear", "Smooth", "Bell"],
                    "Smooth",
                ),
                qty("delta_n", "Crown Offset", Dimension::Length, "10 mm"),
            ],
        )],
    ),
    (
        K::TransformObject,
        &[sec(
            "transform",
            "Transform",
            &[
                sel("targets", "Objects", SelectorKind::Body, 1, None),
                chc(
                    "mode",
                    "Operation",
                    &["Move", "Rotate", "Uniform Scale", "Non-Proportional Scale"],
                    "Move",
                ),
                qty("distance", "Distance", Dimension::Length, "10 mm"),
                qty("angle", "Angle", Dimension::Angle, "0 deg"),
            ],
        )],
    ),
    (
        K::SetPivot,
        &[sec(
            "pivot",
            "Pivot & Local Axes",
            &[
                sel("target", "Object", SelectorKind::Body, 1, Some(1)),
                chc(
                    "placement",
                    "Placement",
                    &["Center Pivot", "Origin", "Custom Point"],
                    "Center Pivot",
                ),
                tog("align_to_plane", "Align Local Axes to Work Plane", false),
            ],
        )],
    ),
    (
        K::SurfaceArray,
        &[sec(
            "array",
            "Array Layout",
            &[
                sel("source", "Source Geometry", SelectorKind::Body, 1, None),
                chc(
                    "kind",
                    "Array Type",
                    &["Linear", "Path", "Surface UV"],
                    "Linear",
                ),
                txt("count", "Instance Count", "4", true),
                qty("spacing", "Spacing", Dimension::Length, "25 mm"),
            ],
        )],
    ),
    (
        K::CvCurve,
        &[sec(
            "cv_curve",
            "CV Curve",
            &[
                chc("degree", "Degree", &["1", "2", "3", "5", "7"], "3"),
                chc("knots", "Knot Spacing", &["Chord", "Uniform"], "Chord"),
                tog("closed", "Closed Periodic", false),
            ],
        )],
    ),
    (
        K::EditPointCurve,
        &[sec(
            "ep_curve",
            "Edit-Point Curve",
            &[
                chc("degree", "Degree", &["2", "3", "5"], "3"),
                chc(
                    "param",
                    "Parameterization",
                    &["Chord", "Centripetal", "Uniform"],
                    "Chord",
                ),
                tog("show_comb", "Show Curvature Comb", false),
            ],
        )],
    ),
    (
        K::KeypointCurve,
        &[sec(
            "kp_curve",
            "Keypoint Shape",
            &[
                chc(
                    "shape",
                    "Primitive",
                    &["Line", "3-Point Arc", "Circle", "Ellipse"],
                    "3-Point Arc",
                ),
                qty("radius", "Radius", Dimension::Length, "25 mm"),
                qty("sweep", "Sweep Angle", Dimension::Angle, "180 deg"),
            ],
        )],
    ),
    (
        K::BlendCurve,
        &[sec(
            "blend_curve",
            "Class-A Blend",
            &[
                sel("curves", "Input Curves", SelectorKind::Edge, 2, Some(2)),
                chc(
                    "start_continuity",
                    "Start Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                chc(
                    "end_continuity",
                    "End Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                qty("start_scale", "Start Scale", Dimension::Unitless, "1.0"),
                qty("end_scale", "End Scale", Dimension::Unitless, "1.0"),
            ],
        )],
    ),
    (
        K::CurveFillet,
        &[sec(
            "curve_fillet",
            "Curve Fillet",
            &[
                sel("curves", "Curves", SelectorKind::Edge, 2, Some(2)),
                qty("radius", "Radius", Dimension::Length, "15 mm"),
                chc(
                    "continuity",
                    "Continuity",
                    &["Circular", "G2 Curvature", "G3"],
                    "G2 Curvature",
                ),
                tog("trim_inputs", "Trim Original Curves", true),
            ],
        )],
    ),
    (
        K::OffsetCurve,
        &[sec(
            "offset_curve",
            "Offset Curve",
            &[
                sel("curve", "Source Curve", SelectorKind::Edge, 1, Some(1)),
                qty("distance", "Offset Distance", Dimension::Length, "10 mm"),
                tog("both_sides", "Both Sides", false),
            ],
        )],
    ),
    (
        K::SectionCurve,
        &[sec(
            "section_curve",
            "Section Curve",
            &[
                sel("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                sel(
                    "plane",
                    "Cutting Plane",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                chc("degree", "Fit Degree", &["2", "3", "5"], "3"),
            ],
        )],
    ),
];

const ALL_SECTION_TABLES: &[&[(K, &[SectionBlueprint])]] = &[
    SECTIONS_F01_F03,
    super::sections_f04_f07::SECTIONS_F04_F07,
    super::sections_f08_f10::SECTIONS_F08_F10,
    super::sections_f11_f13::SECTIONS_F11_F13,
];

pub(super) fn build_sections(kind: K) -> Vec<PanelSection> {
    ALL_SECTION_TABLES
        .iter()
        .flat_map(|table| table.iter())
        .find(|(entry, _)| *entry == kind)
        .map(|(_, sections)| materialize_sections(sections))
        .unwrap_or_default()
}
