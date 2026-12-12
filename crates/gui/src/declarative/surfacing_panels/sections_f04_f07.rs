// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PanelSection` blueprints for Class-A Surfacing tools (F04-F07).

use super::SurfacingPanelKind as K;
use crate::declarative::property_panel::blueprint::{SectionBlueprint, chc, qty, sec, sel, tog};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Dimension;

pub(super) const SECTIONS_F04_F07: &[(K, &[SectionBlueprint])] = &[
    (
        K::Skin,
        &[sec(
            "skin",
            "Skin Surface",
            &[
                sel("sections", "Section Curves", SelectorKind::Edge, 2, None),
                chc("topology", "Topology", &["Open", "Closed"], "Open"),
                qty("crown", "Crown Height", Dimension::Length, "0 mm"),
                tog("rebuild", "Rebuild Spans", false),
            ],
        )],
    ),
    (
        K::Rail,
        &[sec(
            "rail",
            "Rail / Bi-Rail Surface",
            &[
                sel(
                    "profile",
                    "Generation Curve",
                    SelectorKind::Edge,
                    1,
                    Some(1),
                ),
                sel("rails", "Rail Curves", SelectorKind::Edge, 1, Some(2)),
                chc("continuity", "Rail Continuity", &["G0", "G1", "G2"], "G1"),
                tog("parallel", "Parallel Sweep", false),
            ],
        )],
    ),
    (
        K::Square,
        &[sec(
            "square",
            "Square 4-Boundary Surface",
            &[
                sel(
                    "boundaries",
                    "4 Boundary Curves",
                    SelectorKind::Edge,
                    4,
                    Some(4),
                ),
                chc(
                    "continuity",
                    "Boundary Continuity",
                    &["G0", "G1", "G2"],
                    "G1",
                ),
                qty("crown", "Crown", Dimension::Length, "0 mm"),
            ],
        )],
    ),
    (
        K::SurfaceRevolve,
        &[sec(
            "surface_revolve",
            "Surface Revolve",
            &[
                sel("profile", "Profile Curve", SelectorKind::Edge, 1, Some(1)),
                sel("axis", "Axis", SelectorKind::Axis, 1, Some(1)),
                qty("angle", "Sweep Angle", Dimension::Angle, "360 deg"),
            ],
        )],
    ),
    (
        K::SurfacePrimitive,
        &[sec(
            "primitive",
            "Surface Primitive",
            &[
                chc(
                    "shape",
                    "Primitive Shape",
                    &["Plane", "Cylinder", "Sphere", "Cone", "Torus", "Cube"],
                    "Plane",
                ),
                qty("radius", "Radius / Width", Dimension::Length, "50 mm"),
                qty("height", "Height / Depth", Dimension::Length, "100 mm"),
                chc("degree", "NURBS Degree", &["1", "2", "3", "5"], "3"),
            ],
        )],
    ),
    (
        K::SetPlanar,
        &[sec(
            "set_planar",
            "Set Planar Surface",
            &[
                sel("boundary", "Closed Boundary", SelectorKind::Edge, 1, None),
                qty(
                    "tolerance",
                    "Planarity Tolerance",
                    Dimension::Length,
                    "0.01 mm",
                ),
            ],
        )],
    ),
    (
        K::SurfaceOffset,
        &[sec(
            "surface_offset",
            "Offset Surface",
            &[
                sel("surface", "Base Surface", SelectorKind::Face, 1, Some(1)),
                qty("distance", "Offset Distance", Dimension::Length, "5 mm"),
                tog("flip", "Flip Offset Side", false),
            ],
        )],
    ),
    (
        K::SurfaceFillet,
        &[sec(
            "surface_fillet",
            "Class-A Surface Fillet",
            &[
                sel(
                    "surfaces",
                    "Support Surfaces",
                    SelectorKind::Face,
                    2,
                    Some(2),
                ),
                chc(
                    "mode",
                    "Section Type",
                    &["Circular", "G1 Tangent", "G2 Curvature", "Chordal"],
                    "G2 Curvature",
                ),
                qty("radius", "Radius / Chord", Dimension::Length, "15 mm"),
                qty("form_factor", "Form Factor", Dimension::Unitless, "1.0"),
                chc(
                    "trim",
                    "Trim Supports",
                    &["Automatic", "Manual", "None"],
                    "Automatic",
                ),
            ],
        )],
    ),
    (
        K::FreeformBlend,
        &[sec(
            "freeform_blend",
            "Freeform Blend",
            &[
                sel("edges", "Boundary Edges", SelectorKind::Edge, 2, Some(2)),
                chc(
                    "continuity_a",
                    "Side A Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                chc(
                    "continuity_b",
                    "Side B Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                qty("crown", "Crown", Dimension::Length, "0 mm"),
            ],
        )],
    ),
    (
        K::Flange,
        &[sec(
            "flange",
            "Automotive Flange",
            &[
                sel("edge", "Base Edge", SelectorKind::Edge, 1, Some(1)),
                qty("length", "Flange Length", Dimension::Length, "20 mm"),
                qty("draft_angle", "Draft Angle", Dimension::Angle, "5 deg"),
                chc(
                    "direction",
                    "Direction",
                    &["Surface Normal", "Tangent", "Pull Vector"],
                    "Surface Normal",
                ),
            ],
        )],
    ),
    (
        K::BallCorner,
        &[sec(
            "ball_corner",
            "Ball Corner",
            &[
                sel(
                    "fillets",
                    "Converging Fillets",
                    SelectorKind::Face,
                    3,
                    Some(3),
                ),
                chc("continuity", "Edge Continuity", &["G1", "G2"], "G2"),
                qty("bulge", "Crown Bulge", Dimension::Unitless, "1.0"),
            ],
        )],
    ),
    (
        K::TubeFlange,
        &[sec(
            "tube_flange",
            "Tube Flange",
            &[
                sel("edge", "Spine Edge", SelectorKind::Edge, 1, Some(1)),
                qty("radius", "Tube Radius", Dimension::Length, "8 mm"),
                qty("angle", "Sweep Angle", Dimension::Angle, "90 deg"),
            ],
        )],
    ),
    (
        K::TrimSurface,
        &[sec(
            "trim_surface",
            "Trim Surface",
            &[
                sel("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                sel("tool", "Trim Boundary", SelectorKind::Edge, 1, None),
                chc(
                    "keep",
                    "Keep Region",
                    &["Keep Inside", "Keep Outside", "Divide"],
                    "Keep Inside",
                ),
            ],
        )],
    ),
    (
        K::UntrimSurface,
        &[sec(
            "untrim_surface",
            "Untrim Surface",
            &[
                sel("face", "Trimmed Face", SelectorKind::Face, 1, Some(1)),
                tog("keep_curves", "Retain Curves on Surface", true),
            ],
        )],
    ),
    (
        K::ExtendSurface,
        &[sec(
            "extend_surface",
            "Extend Surface",
            &[
                sel("edge", "Boundary Edge", SelectorKind::Edge, 1, Some(1)),
                chc(
                    "mode",
                    "Extend Mode",
                    &["Linear", "Extrapolate", "Merge", "Along Edge", "Circular"],
                    "Extrapolate",
                ),
                qty("distance", "Distance", Dimension::Length, "20 mm"),
                tog("merge", "Merge Spans", false),
            ],
        )],
    ),
    (
        K::ReverseSurface,
        &[sec(
            "reverse_surface",
            "Surface Orientation",
            &[
                sel("faces", "Surfaces / Shells", SelectorKind::Face, 1, None),
                tog("unify_normals", "Unify Adjacent Normals", true),
            ],
        )],
    ),
    (
        K::ShellBoolean,
        &[sec(
            "shell_boolean",
            "Shell Boolean",
            &[
                sel("shell_a", "Shell A", SelectorKind::Body, 1, Some(1)),
                sel("shell_b", "Shell B", SelectorKind::Body, 1, Some(1)),
                chc(
                    "op",
                    "Operation",
                    &["Union", "Subtract", "Intersect"],
                    "Union",
                ),
            ],
        )],
    ),
    (
        K::AlignSurface,
        &[sec(
            "align_surface",
            "Continuity Alignment",
            &[
                sel("slave_edge", "Slave Edge", SelectorKind::Edge, 1, Some(1)),
                sel("master_edge", "Master Edge", SelectorKind::Edge, 1, Some(1)),
                chc("continuity", "Continuity", &["G0", "G1", "G2", "G3"], "G2"),
                qty("influence", "Edge Influence", Dimension::Unitless, "1.0"),
            ],
        )],
    ),
    (
        K::RebuildSurface,
        &[sec(
            "rebuild_surface",
            "Rebuild Surface",
            &[
                sel("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                chc("u_degree", "U Degree", &["1", "2", "3", "5"], "3"),
                chc("v_degree", "V Degree", &["1", "2", "3", "5"], "3"),
                tog("non_rational", "Convert to Non-Rational", false),
            ],
        )],
    ),
    (
        K::FairSurface,
        &[sec(
            "fair_surface",
            "Surface Fairing",
            &[
                sel("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                qty("smoothing", "Smoothing Factor", Dimension::Unitless, "0.5"),
                tog("lock_boundary", "Lock Boundary CVs", true),
            ],
        )],
    ),
    (
        K::RebuildCurve,
        &[sec(
            "rebuild_curve",
            "Rebuild Curve",
            &[
                sel("curve", "Source Curve", SelectorKind::Edge, 1, Some(1)),
                chc("degree", "Degree", &["1", "2", "3", "5"], "3"),
                qty("spans", "Span Count", Dimension::Unitless, "4"),
            ],
        )],
    ),
    (
        K::FairCurve,
        &[sec(
            "fair_curve",
            "Fair Curve",
            &[
                sel("curve", "Source Curve", SelectorKind::Edge, 1, Some(1)),
                qty("smoothing", "Smoothing Factor", Dimension::Unitless, "0.5"),
                tog("lock_tangents", "Lock End Tangents", true),
            ],
        )],
    ),
    (
        K::PlanarizeCurve,
        &[sec(
            "planarize_curve",
            "Planarize Curve",
            &[
                sel("curve", "Source Curve", SelectorKind::Edge, 1, Some(1)),
                sel(
                    "plane",
                    "Target Plane (Optional)",
                    SelectorKind::WorkPlane,
                    0,
                    Some(1),
                ),
            ],
        )],
    ),
];
