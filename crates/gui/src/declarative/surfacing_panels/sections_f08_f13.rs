// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PanelSection` builders for Class-A Surfacing tools (F08-F13).

use super::{
    SurfacingPanelKind as K,
    sections::{choice, quantity, section, selector, toggle},
};
use oblikovati_command_core::{PanelSection, SelectorKind};
use oblikovati_foundation::Dimension;

pub(super) fn build_f08_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::DiagnosticShading => vec![section(
            "diag_shading",
            "Diagnostic Shading",
            vec![
                choice(
                    "mode",
                    "Shader Mode",
                    &[
                        "Off",
                        "Zebra",
                        "Isophotes",
                        "Gaussian Curvature",
                        "Mean Curvature",
                        "Min Radius",
                        "Draft",
                    ],
                    "Zebra",
                ),
                quantity("stripe_count", "Stripe Count", Dimension::Unitless, "12"),
                toggle("smooth_stripes", "Smooth Transitions", true),
            ],
        )],
        K::CurvatureComb => vec![section(
            "curvature_comb",
            "Curvature Comb",
            vec![
                selector("curves", "Curves / Edges", SelectorKind::Edge, 1, None),
                quantity("scale", "Comb Scale", Dimension::Unitless, "1.0"),
                quantity("samples", "Sample Count", Dimension::Unitless, "64"),
                toggle("show_inflections", "Highlight Inflections", true),
            ],
        )],
        K::SurfaceCurvature => vec![section(
            "surface_curvature",
            "Surface Curvature Map",
            vec![
                selector("surfaces", "Surfaces", SelectorKind::Face, 1, None),
                choice(
                    "metric",
                    "Curvature Metric",
                    &[
                        "Gaussian",
                        "Mean",
                        "Principal Max",
                        "Principal Min",
                        "Min Radius",
                    ],
                    "Gaussian",
                ),
                toggle("clamp_range", "Clamp Color Ramp", true),
            ],
        )],
        K::DraftAnalysis => vec![section(
            "draft_analysis",
            "Draft Angle Analysis",
            vec![
                selector("surfaces", "Surfaces", SelectorKind::Face, 1, None),
                selector("pull_dir", "Pull Direction", SelectorKind::Axis, 0, Some(1)),
                quantity("draft_angle", "Target Draft", Dimension::Angle, "3 deg"),
            ],
        )],
        K::ZebraAnalysis => vec![section(
            "zebra_analysis",
            "Zebra / Reflection Lines",
            vec![
                selector("surfaces", "Surfaces", SelectorKind::Face, 1, None),
                quantity("stripes", "Stripe Count", Dimension::Unitless, "16"),
                choice(
                    "axis",
                    "Stripe Orientation",
                    &["Horizontal", "Vertical", "Radial"],
                    "Horizontal",
                ),
            ],
        )],
        K::ContinuityCheck => vec![section(
            "continuity_check",
            "Edge Continuity Check",
            vec![
                selector("edge_a", "Edge A", SelectorKind::Edge, 1, Some(1)),
                selector("edge_b", "Edge B", SelectorKind::Edge, 1, Some(1)),
                choice("target", "Required Order", &["G0", "G1", "G2", "G3"], "G2"),
                quantity("samples", "Probe Stations", Dimension::Unitless, "17"),
            ],
        )],
        _ => Vec::new(),
    }
}
