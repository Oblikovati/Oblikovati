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
