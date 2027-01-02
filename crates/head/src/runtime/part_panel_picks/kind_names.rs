// SPDX-License-Identifier: GPL-2.0-only
//! The words of the status line for the items that a selector takes.
use oblikovati_command_core::SelectorKind;

pub(in crate::runtime) const fn kind_name(kind: SelectorKind) -> &'static str {
    match kind {
        SelectorKind::Face => "face",
        SelectorKind::Edge => "edge",
        SelectorKind::Vertex => "point",
        SelectorKind::Body => "body",
        SelectorKind::Profile => "closed profile",
        SelectorKind::SketchEntity => "sketch curve",
        SelectorKind::Axis => "work axis or sketch line",
        SelectorKind::WorkPlane => "work plane or planar face",
        SelectorKind::AnyEntity => "curve, edge, or face",
        SelectorKind::Boundary => "face, work plane, or point",
        SelectorKind::Section => "section",
        SelectorKind::Curve => "edge or sketch curve",
        SelectorKind::Place => "point or work plane",
        SelectorKind::Occurrence => "occurrence of the pattern",
    }
}

#[cfg(test)]
#[path = "kind_names_tests.rs"]
mod tests;
