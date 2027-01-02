// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the 3D sketch panels that take faces, planes, and geometry of the model.

use super::{Sketch3DPanelKind, choice_control, selector};
use oblikovati_command_core::{PanelControlSpec, SelectorKind};

pub(super) fn surface_and_include_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    use Sketch3DPanelKind as K;
    match kind {
        K::IntersectionCurve => vec![
            selector("firstSet", "1", SelectorKind::Face, 1, None),
            selector("secondSet", "2", SelectorKind::Face, 1, None),
        ],
        K::ProjectToSurface => project_to_surface_controls(),
        K::ProjectTo3DSketch => vec![selector("faces", "Faces", SelectorKind::Face, 1, None)],
        K::CurveOnFace => vec![
            selector("face", "Target Face", SelectorKind::Face, 1, Some(1)),
            selector("points", "Fit Points", SelectorKind::Vertex, 2, None),
        ],
        K::SilhouetteCurve => vec![
            selector("faces", "Body / Faces", SelectorKind::Face, 1, None),
            selector("direction", "Direction", SelectorKind::Axis, 1, Some(1)),
        ],
        _ => include_geometry_controls(),
    }
}

fn include_geometry_controls() -> Vec<PanelControlSpec> {
    let kind = SelectorKind::Edge;
    vec![selector(
        "geometry",
        "Edges / Vertices / Sketch",
        kind,
        1,
        None,
    )]
}

fn project_to_surface_controls() -> Vec<PanelControlSpec> {
    const OUTPUTS: &[&str] = &[
        "Project Along Vector",
        "Project to Closest Point",
        "Wrap to Surface",
    ];
    vec![
        selector("faces", "Faces", SelectorKind::Face, 1, None),
        selector("curves", "Curves", SelectorKind::Edge, 1, None),
        selector("direction", "Direction", SelectorKind::Axis, 0, Some(1)),
        choice_control("output", "Output", OUTPUTS, true),
    ]
}
