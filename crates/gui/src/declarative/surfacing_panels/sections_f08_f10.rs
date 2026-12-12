// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PanelSection` blueprints for Class-A Surfacing tools (F08-F10).

use super::SurfacingPanelKind as K;
use crate::declarative::property_panel::blueprint::{SectionBlueprint, chc, qty, sec, sel, tog};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Dimension;

pub(super) const SECTIONS_F08_F10: &[(K, &[SectionBlueprint])] = &[
    (
        K::DiagnosticShading,
        &[sec(
            "diag_shading",
            "Diagnostic Shading",
            &[
                chc(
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
                qty("stripe_count", "Stripe Count", Dimension::Unitless, "12"),
                tog("smooth_stripes", "Smooth Transitions", true),
            ],
        )],
    ),
    (
        K::CurvatureComb,
        &[sec(
            "curvature_comb",
            "Curvature Comb",
            &[
                sel("curves", "Curves / Edges", SelectorKind::Edge, 1, None),
                qty("scale", "Comb Scale", Dimension::Unitless, "1.0"),
                qty("samples", "Sample Count", Dimension::Unitless, "64"),
                tog("show_inflections", "Highlight Inflections", true),
            ],
        )],
    ),
    (
        K::SurfaceCurvature,
        &[sec(
            "surface_curvature",
            "Surface Curvature Map",
            &[
                sel("surfaces", "Surfaces", SelectorKind::Face, 1, None),
                chc(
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
                tog("clamp_range", "Clamp Color Ramp", true),
            ],
        )],
    ),
    (
        K::DraftAnalysis,
        &[sec(
            "draft_analysis",
            "Draft Angle Analysis",
            &[
                sel("surfaces", "Surfaces", SelectorKind::Face, 1, None),
                sel("pull_dir", "Pull Direction", SelectorKind::Axis, 0, Some(1)),
                qty("draft_angle", "Target Draft", Dimension::Angle, "3 deg"),
            ],
        )],
    ),
    (
        K::ZebraAnalysis,
        &[sec(
            "zebra_analysis",
            "Zebra / Reflection Lines",
            &[
                sel("surfaces", "Surfaces", SelectorKind::Face, 1, None),
                qty("stripes", "Stripe Count", Dimension::Unitless, "16"),
                chc(
                    "axis",
                    "Stripe Orientation",
                    &["Horizontal", "Vertical", "Radial"],
                    "Horizontal",
                ),
            ],
        )],
    ),
    (
        K::ContinuityCheck,
        &[sec(
            "continuity_check",
            "Edge Continuity Check",
            &[
                sel("edge_a", "Edge A", SelectorKind::Edge, 1, Some(1)),
                sel("edge_b", "Edge B", SelectorKind::Edge, 1, Some(1)),
                chc("target", "Required Order", &["G0", "G1", "G2", "G3"], "G2"),
                qty("samples", "Probe Stations", Dimension::Unitless, "17"),
            ],
        )],
    ),
    (
        K::DeviationMap,
        &[sec(
            "deviation_map",
            "Surface Deviation Map",
            &[
                sel("source", "Source Surfaces", SelectorKind::Face, 1, None),
                sel("target", "Target Surfaces", SelectorKind::Face, 1, None),
                qty("density", "Sample Density", Dimension::Unitless, "9"),
                tog("show_overlay", "Show Color Overlay", true),
            ],
        )],
    ),
    (
        K::PointLocator,
        &[sec(
            "point_locator",
            "Associative Point Locator",
            &[
                sel("entity", "Target Entity", SelectorKind::Face, 1, Some(1)),
                qty(
                    "tolerance",
                    "Proximity Tolerance",
                    Dimension::Length,
                    "1 mm",
                ),
                tog("pin_browser", "Pin Under Analysis", true),
            ],
        )],
    ),
    (
        K::CurveCurvatureLocator,
        &[sec(
            "curve_curv_locator",
            "Curve Curvature Locator",
            &[
                sel("edge", "Curve / Edge", SelectorKind::Edge, 1, None),
                qty("stations", "Stations", Dimension::Unitless, "16"),
                tog("show_radius", "Show Min Radius", true),
            ],
        )],
    ),
    (
        K::SurfaceContinuityLocator,
        &[sec(
            "surf_cont_locator",
            "Surface Continuity Locator",
            &[
                sel("edge_a", "Edge A", SelectorKind::Edge, 1, Some(1)),
                sel("edge_b", "Edge B", SelectorKind::Edge, 1, Some(1)),
                chc(
                    "order",
                    "Target Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                tog("auto_update", "Associative Update", true),
            ],
        )],
    ),
    (
        K::MeasureDistance,
        &[sec(
            "measure_distance",
            "Measure Distance & Clearance",
            &[
                sel("first", "First Entity", SelectorKind::Face, 1, Some(1)),
                sel("second", "Second Entity", SelectorKind::Face, 1, Some(1)),
                tog("show_delta", "Show XYZ Deltas", true),
                tog("pin_callout", "Pin as Locator", false),
            ],
        )],
    ),
    (
        K::MinMaxGap,
        &[sec(
            "min_max_gap",
            "Min / Max Gap Check",
            &[
                sel("primary", "Primary Geometry", SelectorKind::Edge, 1, None),
                sel(
                    "secondary",
                    "Secondary Geometry",
                    SelectorKind::Edge,
                    1,
                    None,
                ),
                qty("max_gap", "Tolerance Band", Dimension::Length, "0.5 mm"),
            ],
        )],
    ),
    (
        K::SubdPrimitive,
        &[sec(
            "subd_primitive",
            "SubD Control Cage",
            &[
                chc(
                    "shape",
                    "Primitive Shape",
                    &["Box", "Quadball", "Cylinder", "Torus", "Plane"],
                    "Box",
                ),
                qty(
                    "subdiv_levels",
                    "Subdivision Levels",
                    Dimension::Unitless,
                    "2",
                ),
                tog("smooth_cage", "Display Limit Surface", true),
            ],
        )],
    ),
    (
        K::SubdExtrude,
        &[sec(
            "subd_extrude",
            "Extrude SubD Faces",
            &[
                sel("faces", "SubD Faces", SelectorKind::Face, 1, None),
                qty("distance", "Extrude Distance", Dimension::Length, "10 mm"),
                qty("segments", "Segments", Dimension::Unitless, "1"),
            ],
        )],
    ),
    (
        K::SubdCrease,
        &[sec(
            "subd_crease",
            "SubD Edge / Vertex Crease",
            &[
                sel("edges", "Cage Edges", SelectorKind::Edge, 1, None),
                qty("sharpness", "Crease Weight", Dimension::Unitless, "0.75"),
                tog("hard_crease", "Infinite Sharpness", false),
            ],
        )],
    ),
    (
        K::SubdBridge,
        &[sec(
            "subd_bridge",
            "Bridge SubD Loops",
            &[
                sel("loop_a", "Edge Loop A", SelectorKind::Edge, 1, None),
                sel("loop_b", "Edge Loop B", SelectorKind::Edge, 1, None),
                qty("spans", "Bridge Spans", Dimension::Unitless, "2"),
                tog("twist_align", "Auto-Align Twist", true),
            ],
        )],
    ),
    (
        K::SubdToNurbs,
        &[sec(
            "subd_to_nurbs",
            "Convert SubD to NURBS",
            &[
                sel(
                    "cage",
                    "SubD / Freeform Body",
                    SelectorKind::Body,
                    1,
                    Some(1),
                ),
                qty("levels", "Refinement Levels", Dimension::Unitless, "1"),
                tog("preserve_creases", "Preserve Sharp Creases", true),
            ],
        )],
    ),
    (
        K::SubdAlignToCurve,
        &[sec(
            "subd_align_curve",
            "Align SubD Loop to Curve",
            &[
                sel("subd_loop", "SubD Edge Loop", SelectorKind::Edge, 1, None),
                sel(
                    "guide_curve",
                    "Target 3D Curve",
                    SelectorKind::Edge,
                    1,
                    Some(1),
                ),
                chc("continuity", "Boundary Order", &["G0", "G1", "G2"], "G1"),
            ],
        )],
    ),
];
