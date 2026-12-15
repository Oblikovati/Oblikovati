// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PanelSection` builders for Class-A Surfacing tools (F04 primary surfaces and beyond).

use super::{
    SurfacingPanelKind as K,
    sections::{choice, quantity, section, selector, toggle},
};
use oblikovati_command_core::{PanelSection, SelectorKind};
use oblikovati_foundation::Dimension;

pub(super) fn build_f04_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::Skin => vec![section(
            "skin",
            "Skin Surface",
            vec![
                selector("sections", "Section Curves", SelectorKind::Edge, 2, None),
                choice("topology", "Topology", &["Open", "Closed"], "Open"),
                quantity("crown", "Crown Height", Dimension::Length, "0 mm"),
                toggle("rebuild", "Rebuild Spans", false),
            ],
        )],
        K::Rail => vec![section(
            "rail",
            "Rail / Bi-Rail Surface",
            vec![
                selector(
                    "profile",
                    "Generation Curve",
                    SelectorKind::Edge,
                    1,
                    Some(1),
                ),
                selector("rails", "Rail Curves", SelectorKind::Edge, 1, Some(2)),
                choice("continuity", "Rail Continuity", &["G0", "G1", "G2"], "G1"),
                toggle("parallel", "Parallel Sweep", false),
            ],
        )],
        K::Square => vec![section(
            "square",
            "Square 4-Boundary Surface",
            vec![
                selector(
                    "boundaries",
                    "4 Boundary Curves",
                    SelectorKind::Edge,
                    4,
                    Some(4),
                ),
                choice(
                    "continuity",
                    "Boundary Continuity",
                    &["G0", "G1", "G2"],
                    "G1",
                ),
                quantity("crown", "Crown", Dimension::Length, "0 mm"),
            ],
        )],
        K::SurfaceRevolve => vec![section(
            "surface_revolve",
            "Surface Revolve",
            vec![
                selector("profile", "Profile Curve", SelectorKind::Edge, 1, Some(1)),
                selector("axis", "Axis", SelectorKind::Axis, 1, Some(1)),
                quantity("angle", "Sweep Angle", Dimension::Angle, "360 deg"),
            ],
        )],
        K::SurfacePrimitive => vec![section(
            "primitive",
            "Surface Primitive",
            vec![
                choice(
                    "shape",
                    "Primitive Shape",
                    &["Plane", "Cylinder", "Sphere", "Cone", "Torus", "Cube"],
                    "Plane",
                ),
                quantity("radius", "Radius / Width", Dimension::Length, "50 mm"),
                quantity("height", "Height / Depth", Dimension::Length, "100 mm"),
                choice("degree", "NURBS Degree", &["1", "2", "3", "5"], "3"),
            ],
        )],
        K::SetPlanar => vec![section(
            "set_planar",
            "Set Planar Surface",
            vec![
                selector("boundary", "Closed Boundary", SelectorKind::Edge, 1, None),
                quantity(
                    "tolerance",
                    "Planarity Tolerance",
                    Dimension::Length,
                    "0.01 mm",
                ),
            ],
        )],
        K::SurfaceOffset => vec![section(
            "surface_offset",
            "Offset Surface",
            vec![
                selector("surface", "Base Surface", SelectorKind::Face, 1, Some(1)),
                quantity("distance", "Offset Distance", Dimension::Length, "5 mm"),
                toggle("flip", "Flip Offset Side", false),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(super) fn build_f05_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::SurfaceFillet => vec![section(
            "surface_fillet",
            "Class-A Surface Fillet",
            vec![
                selector(
                    "surfaces",
                    "Support Surfaces",
                    SelectorKind::Face,
                    2,
                    Some(2),
                ),
                choice(
                    "mode",
                    "Section Type",
                    &["Circular", "G1 Tangent", "G2 Curvature", "Chordal"],
                    "G2 Curvature",
                ),
                quantity("radius", "Radius / Chord", Dimension::Length, "15 mm"),
                quantity("form_factor", "Form Factor", Dimension::Unitless, "1.0"),
                choice(
                    "trim",
                    "Trim Supports",
                    &["Automatic", "Manual", "None"],
                    "Automatic",
                ),
            ],
        )],
        K::FreeformBlend => vec![section(
            "freeform_blend",
            "Freeform Blend",
            vec![
                selector("edges", "Boundary Edges", SelectorKind::Edge, 2, Some(2)),
                choice(
                    "continuity_a",
                    "Side A Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                choice(
                    "continuity_b",
                    "Side B Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                quantity("crown", "Crown", Dimension::Length, "0 mm"),
            ],
        )],
        K::Flange => vec![section(
            "flange",
            "Automotive Flange",
            vec![
                selector("edge", "Base Edge", SelectorKind::Edge, 1, Some(1)),
                quantity("length", "Flange Length", Dimension::Length, "20 mm"),
                quantity("draft_angle", "Draft Angle", Dimension::Angle, "5 deg"),
                choice(
                    "direction",
                    "Direction",
                    &["Surface Normal", "Tangent", "Pull Vector"],
                    "Surface Normal",
                ),
            ],
        )],
        K::BallCorner => vec![section(
            "ball_corner",
            "Ball Corner",
            vec![
                selector(
                    "fillets",
                    "Converging Fillets",
                    SelectorKind::Face,
                    3,
                    Some(3),
                ),
                choice("continuity", "Edge Continuity", &["G1", "G2"], "G2"),
                quantity("bulge", "Crown Bulge", Dimension::Unitless, "1.0"),
            ],
        )],
        K::TubeFlange => vec![section(
            "tube_flange",
            "Tube Flange",
            vec![
                selector("edge", "Spine Edge", SelectorKind::Edge, 1, Some(1)),
                quantity("radius", "Tube Radius", Dimension::Length, "8 mm"),
                quantity("angle", "Sweep Angle", Dimension::Angle, "90 deg"),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(super) fn build_f06_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::TrimSurface => vec![section(
            "trim_surface",
            "Trim Surface",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                selector("tool", "Trim Boundary", SelectorKind::Edge, 1, None),
                choice(
                    "keep",
                    "Keep Region",
                    &["Keep Inside", "Keep Outside", "Divide"],
                    "Keep Inside",
                ),
            ],
        )],
        K::UntrimSurface => vec![section(
            "untrim_surface",
            "Untrim Surface",
            vec![
                selector("face", "Trimmed Face", SelectorKind::Face, 1, Some(1)),
                toggle("keep_curves", "Retain Curves on Surface", true),
            ],
        )],
        K::ExtendSurface => vec![section(
            "extend_surface",
            "Extend Surface",
            vec![
                selector("edge", "Boundary Edge", SelectorKind::Edge, 1, Some(1)),
                choice(
                    "mode",
                    "Extend Mode",
                    &["Linear", "Extrapolate", "Merge", "Along Edge", "Circular"],
                    "Extrapolate",
                ),
                quantity("distance", "Distance", Dimension::Length, "20 mm"),
                toggle("merge", "Merge Spans", false),
            ],
        )],
        K::ReverseSurface => vec![section(
            "reverse_surface",
            "Surface Orientation",
            vec![
                selector("faces", "Surfaces / Shells", SelectorKind::Face, 1, None),
                toggle("unify_normals", "Unify Adjacent Normals", true),
            ],
        )],
        K::ShellBoolean => vec![section(
            "shell_boolean",
            "Shell Boolean",
            vec![
                selector("shell_a", "Shell A", SelectorKind::Body, 1, Some(1)),
                selector("shell_b", "Shell B", SelectorKind::Body, 1, Some(1)),
                choice(
                    "op",
                    "Operation",
                    &["Union", "Subtract", "Intersect"],
                    "Union",
                ),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(super) fn build_f07_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::AlignSurface => vec![section(
            "align_surface",
            "Continuity Alignment",
            vec![
                selector("slave_edge", "Slave Edge", SelectorKind::Edge, 1, Some(1)),
                selector("master_edge", "Master Edge", SelectorKind::Edge, 1, Some(1)),
                choice("continuity", "Continuity", &["G0", "G1", "G2", "G3"], "G2"),
                quantity("influence", "Edge Influence", Dimension::Unitless, "1.0"),
            ],
        )],
        K::RebuildSurface => vec![section(
            "rebuild_surface",
            "Rebuild Surface",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                choice("u_degree", "U Degree", &["1", "2", "3", "5"], "3"),
                choice("v_degree", "V Degree", &["1", "2", "3", "5"], "3"),
                toggle("non_rational", "Convert to Non-Rational", false),
            ],
        )],
        K::FairSurface => vec![section(
            "fair_surface",
            "Surface Fairing",
            vec![
                selector("surface", "Target Surface", SelectorKind::Face, 1, Some(1)),
                quantity("smoothing", "Smoothing Factor", Dimension::Unitless, "0.5"),
                toggle("lock_boundary", "Lock Boundary CVs", true),
            ],
        )],
        K::RebuildCurve => vec![section(
            "rebuild_curve",
            "Rebuild Curve",
            vec![
                selector("curve", "Source Curve", SelectorKind::Edge, 1, Some(1)),
                choice("degree", "Degree", &["1", "2", "3", "5"], "3"),
                quantity("spans", "Span Count", Dimension::Unitless, "4"),
            ],
        )],
        K::FairCurve => vec![section(
            "fair_curve",
            "Fair Curve",
            vec![
                selector("curve", "Source Curve", SelectorKind::Edge, 1, Some(1)),
                quantity("smoothing", "Smoothing Factor", Dimension::Unitless, "0.5"),
                toggle("lock_tangents", "Lock End Tangents", true),
            ],
        )],
        K::PlanarizeCurve => vec![section(
            "planarize_curve",
            "Planarize Curve",
            vec![
                selector("curve", "Source Curve", SelectorKind::Edge, 1, Some(1)),
                selector(
                    "plane",
                    "Target Plane (Optional)",
                    SelectorKind::WorkPlane,
                    0,
                    Some(1),
                ),
            ],
        )],
        _ => Vec::new(),
    }
}
