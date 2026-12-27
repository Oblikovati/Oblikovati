// SPDX-License-Identifier: GPL-2.0-only
//! The controls of the panels that machine the components of an assembly (#4428).

use super::assembly_panel_specs::{choice, quantity, section, selector, toggle};
use oblikovati_command_core::{PanelControlSpec, PanelSection, SelectorKind};
use oblikovati_foundation::Dimension;

pub(super) fn extrude() -> Vec<PanelSection> {
    let controls = vec![
        profile(),
        quantity("distance", "Distance", Dimension::Length, "10 mm"),
        // A cut from a face of a component goes into the material, against the normal.
        choice("direction", "Direction", &["Default", "Flipped"], "Flipped"),
        operation(),
    ];
    vec![section("extrude", "Extrude", controls)]
}

pub(super) fn revolve() -> Vec<PanelSection> {
    let controls = vec![
        profile(),
        selector("axis", "Axis", SelectorKind::Axis, 1, Some(1)),
        quantity("angle", "Angle", Dimension::Angle, "360 deg"),
        operation(),
    ];
    vec![section("revolve", "Revolve", controls)]
}

pub(super) fn hole() -> Vec<PanelSection> {
    let controls = vec![
        selector("center", "Center", SelectorKind::Vertex, 1, Some(1)),
        selector("face", "Face", SelectorKind::WorkPlane, 1, Some(1)),
        quantity("diameter", "Diameter", Dimension::Length, "6 mm"),
        quantity("depth", "Depth", Dimension::Length, "10 mm"),
        toggle("flip", "Flip Direction", false),
    ];
    vec![section("hole", "Hole", controls)]
}

/// A fillet or a chamfer: edges with one size.
pub(super) fn edges(id: &str, title: &str, size: &str) -> Vec<PanelSection> {
    let controls = vec![
        selector("edges", "Edges", SelectorKind::Edge, 1, None),
        quantity("size", size, Dimension::Length, "2 mm"),
    ];
    vec![section(id, title, controls)]
}

fn profile() -> PanelControlSpec {
    selector("profile", "Profile", SelectorKind::Profile, 1, Some(1))
}

fn operation() -> PanelControlSpec {
    choice("operation", "Operation", &["Cut", "Join"], "Cut")
}
