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

pub(super) fn build_f09_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::DeviationMap => vec![section(
            "deviation_map",
            "Surface Deviation Map",
            vec![
                selector("source", "Source Surfaces", SelectorKind::Face, 1, None),
                selector("target", "Target Surfaces", SelectorKind::Face, 1, None),
                quantity("density", "Sample Density", Dimension::Unitless, "9"),
                toggle("show_overlay", "Show Color Overlay", true),
            ],
        )],
        K::PointLocator => vec![section(
            "point_locator",
            "Associative Point Locator",
            vec![
                selector("entity", "Target Entity", SelectorKind::Face, 1, Some(1)),
                quantity(
                    "tolerance",
                    "Proximity Tolerance",
                    Dimension::Length,
                    "1 mm",
                ),
                toggle("pin_browser", "Pin Under Analysis", true),
            ],
        )],
        K::CurveCurvatureLocator => vec![section(
            "curve_curv_locator",
            "Curve Curvature Locator",
            vec![
                selector("edge", "Curve / Edge", SelectorKind::Edge, 1, None),
                quantity("stations", "Stations", Dimension::Unitless, "16"),
                toggle("show_radius", "Show Min Radius", true),
            ],
        )],
        K::SurfaceContinuityLocator => vec![section(
            "surf_cont_locator",
            "Surface Continuity Locator",
            vec![
                selector("edge_a", "Edge A", SelectorKind::Edge, 1, Some(1)),
                selector("edge_b", "Edge B", SelectorKind::Edge, 1, Some(1)),
                choice(
                    "order",
                    "Target Continuity",
                    &["G0", "G1", "G2", "G3"],
                    "G2",
                ),
                toggle("auto_update", "Associative Update", true),
            ],
        )],
        K::MeasureDistance => vec![section(
            "measure_distance",
            "Measure Distance & Clearance",
            vec![
                selector("first", "First Entity", SelectorKind::Face, 1, Some(1)),
                selector("second", "Second Entity", SelectorKind::Face, 1, Some(1)),
                toggle("show_delta", "Show XYZ Deltas", true),
                toggle("pin_callout", "Pin as Locator", false),
            ],
        )],
        K::MinMaxGap => vec![section(
            "min_max_gap",
            "Min / Max Gap Check",
            vec![
                selector("primary", "Primary Geometry", SelectorKind::Edge, 1, None),
                selector(
                    "secondary",
                    "Secondary Geometry",
                    SelectorKind::Edge,
                    1,
                    None,
                ),
                quantity("max_gap", "Tolerance Band", Dimension::Length, "0.5 mm"),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(super) fn build_f10_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::SubdPrimitive => vec![section(
            "subd_primitive",
            "SubD Control Cage",
            vec![
                choice(
                    "shape",
                    "Primitive Shape",
                    &["Box", "Quadball", "Cylinder", "Torus", "Plane"],
                    "Box",
                ),
                quantity(
                    "subdiv_levels",
                    "Subdivision Levels",
                    Dimension::Unitless,
                    "2",
                ),
                toggle("smooth_cage", "Display Limit Surface", true),
            ],
        )],
        K::SubdExtrude => vec![section(
            "subd_extrude",
            "Extrude SubD Faces",
            vec![
                selector("faces", "SubD Faces", SelectorKind::Face, 1, None),
                quantity("distance", "Extrude Distance", Dimension::Length, "10 mm"),
                quantity("segments", "Segments", Dimension::Unitless, "1"),
            ],
        )],
        K::SubdCrease => vec![section(
            "subd_crease",
            "SubD Edge / Vertex Crease",
            vec![
                selector("edges", "Cage Edges", SelectorKind::Edge, 1, None),
                quantity("sharpness", "Crease Weight", Dimension::Unitless, "0.75"),
                toggle("hard_crease", "Infinite Sharpness", false),
            ],
        )],
        K::SubdBridge => vec![section(
            "subd_bridge",
            "Bridge SubD Loops",
            vec![
                selector("loop_a", "Edge Loop A", SelectorKind::Edge, 1, None),
                selector("loop_b", "Edge Loop B", SelectorKind::Edge, 1, None),
                quantity("spans", "Bridge Spans", Dimension::Unitless, "2"),
                toggle("twist_align", "Auto-Align Twist", true),
            ],
        )],
        K::SubdToNurbs => vec![section(
            "subd_to_nurbs",
            "Convert SubD to NURBS",
            vec![
                selector(
                    "cage",
                    "SubD / Freeform Body",
                    SelectorKind::Body,
                    1,
                    Some(1),
                ),
                quantity("levels", "Refinement Levels", Dimension::Unitless, "1"),
                toggle("preserve_creases", "Preserve Sharp Creases", true),
            ],
        )],
        K::SubdAlignToCurve => vec![section(
            "subd_align_curve",
            "Align SubD Loop to Curve",
            vec![
                selector("subd_loop", "SubD Edge Loop", SelectorKind::Edge, 1, None),
                selector(
                    "guide_curve",
                    "Target 3D Curve",
                    SelectorKind::Edge,
                    1,
                    Some(1),
                ),
                choice("continuity", "Boundary Order", &["G0", "G1", "G2"], "G1"),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(super) fn build_f11_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::NurbsToMesh => vec![section(
            "nurbs_to_mesh",
            "Tessellate NURBS to Mesh",
            vec![
                selector("surfaces", "Surfaces", SelectorKind::Face, 1, None),
                quantity("chord_tol", "Chord Tolerance", Dimension::Length, "0.1 mm"),
                toggle("weld_seams", "Weld Shared Seams", true),
            ],
        )],
        K::MeshSmooth => vec![section(
            "mesh_smooth",
            "Taubin Mesh Smooth",
            vec![
                selector("mesh", "Target Mesh", SelectorKind::Body, 1, Some(1)),
                quantity("iterations", "Iterations", Dimension::Unitless, "4"),
                quantity("factor", "Smoothing Weight", Dimension::Unitless, "0.5"),
                toggle("lock_boundary", "Lock Open Boundaries", true),
            ],
        )],
        K::MeshReduce => vec![section(
            "mesh_reduce",
            "Decimate Triangle Mesh",
            vec![
                selector("mesh", "Target Mesh", SelectorKind::Body, 1, Some(1)),
                quantity(
                    "target_tris",
                    "Target Triangles",
                    Dimension::Unitless,
                    "500",
                ),
                toggle("preserve_features", "Preserve Sharp Creases", true),
            ],
        )],
        K::MeshHoleFill => vec![section(
            "mesh_hole_fill",
            "Fill Mesh Boundary Holes",
            vec![
                selector("mesh", "Target Mesh", SelectorKind::Body, 1, Some(1)),
                choice(
                    "fill_quality",
                    "Patch Blending",
                    &["Flat", "Tangent", "Curvature"],
                    "Tangent",
                ),
                quantity("max_edges", "Max Hole Edges", Dimension::Unitless, "64"),
            ],
        )],
        K::MeshOffset => vec![section(
            "mesh_offset",
            "Offset Triangle Mesh",
            vec![
                selector("mesh", "Target Mesh", SelectorKind::Body, 1, Some(1)),
                quantity("distance", "Offset Distance", Dimension::Length, "1 mm"),
                toggle("flip_dir", "Flip Normal Direction", false),
            ],
        )],
        K::FitNurbsFromMesh => vec![section(
            "fit_nurbs_mesh",
            "Fit NURBS Patch from Mesh",
            vec![
                selector("mesh", "Scan Mesh", SelectorKind::Body, 1, Some(1)),
                quantity("u_degree", "U Degree", Dimension::Unitless, "3"),
                quantity("v_degree", "V Degree", Dimension::Unitless, "3"),
                toggle("show_deviation", "Report RMS Fit Error", true),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(super) fn build_f12_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::LatticeFfd => vec![section(
            "lattice_ffd",
            "3D Free-Form Deformation Lattice",
            vec![
                selector("target", "Target Surface", SelectorKind::Face, 1, None),
                quantity("u_pts", "U Divisions", Dimension::Unitless, "3"),
                quantity("v_pts", "V Divisions", Dimension::Unitless, "3"),
                quantity("w_pts", "W Divisions", Dimension::Unitless, "2"),
                quantity("disp", "Center Displacement", Dimension::Length, "5 mm"),
            ],
        )],
        K::BendDeform => vec![section(
            "bend_deform",
            "Global Bend Deformer",
            vec![
                selector("target", "Target Surface", SelectorKind::Face, 1, None),
                choice("axis", "Bend Axis", &["X", "Y", "Z"], "X"),
                quantity("angle", "Bend Angle", Dimension::Angle, "30 deg"),
            ],
        )],
        K::TwistDeform => vec![section(
            "twist_deform",
            "Global Twist Deformer",
            vec![
                selector("target", "Target Surface", SelectorKind::Face, 1, None),
                choice("axis", "Twist Axis", &["X", "Y", "Z"], "X"),
                quantity("angle", "Twist Angle", Dimension::Angle, "45 deg"),
            ],
        )],
        K::TaperDeform => vec![section(
            "taper_deform",
            "Global Taper Deformer",
            vec![
                selector("target", "Target Surface", SelectorKind::Face, 1, None),
                choice("axis", "Taper Axis", &["X", "Y", "Z"], "X"),
                quantity("factor", "Taper Factor", Dimension::Unitless, "0.25"),
            ],
        )],
        K::StretchDeform => vec![section(
            "stretch_deform",
            "Global Stretch Deformer",
            vec![
                selector("target", "Target Surface", SelectorKind::Face, 1, None),
                choice("axis", "Stretch Axis", &["X", "Y", "Z"], "X"),
                quantity("scale", "Scale Factor", Dimension::Unitless, "1.25"),
            ],
        )],
        K::CanvasMarkup => vec![section(
            "canvas_markup",
            "2D Canvas Paint & Review Markup",
            vec![
                selector("plane", "Canvas Plane", SelectorKind::WorkPlane, 0, Some(1)),
                choice(
                    "brush",
                    "Brush Tool",
                    &["Pen", "Highlighter", "Callout", "Eraser"],
                    "Pen",
                ),
                quantity("stroke_px", "Stroke Width", Dimension::Unitless, "3"),
            ],
        )],
        _ => Vec::new(),
    }
}

pub(super) fn build_f13_sections(kind: K) -> Vec<PanelSection> {
    match kind {
        K::LayerCollections => vec![section(
            "layer_collections",
            "Studio Layer Collections",
            vec![
                selector("bodies", "Assigned Bodies", SelectorKind::Body, 0, None),
                toggle("visible", "Layer Visible", true),
                toggle("reference_lock", "Reference Lock", false),
            ],
        )],
        K::DisplayStyle => vec![section(
            "display_style",
            "Viewport Display & Shadows",
            vec![
                choice(
                    "shading",
                    "Display Mode",
                    &["Shaded with Edges", "Shaded", "Wireframe", "Realistic"],
                    "Shaded with Edges",
                ),
                toggle("ground_shadows", "Ground Shadows", true),
                toggle("ambient_shadows", "Ambient Occlusion", true),
            ],
        )],
        K::StudioLighting => vec![section(
            "studio_lighting",
            "Studio IBL & Key Lighting",
            vec![
                choice(
                    "rig",
                    "Lighting Style",
                    &["Warm Studio", "Cool Showroom", "Two Lights", "Outdoor"],
                    "Warm Studio",
                ),
                quantity(
                    "shadow_density",
                    "Shadow Density",
                    Dimension::Unitless,
                    "0.6",
                ),
                quantity(
                    "shadow_softness",
                    "Shadow Softness",
                    Dimension::Unitless,
                    "0.4",
                ),
            ],
        )],
        K::StageWorkspace => vec![section(
            "stage_workspace",
            "Studio Stage & Variants",
            vec![
                choice(
                    "floor",
                    "Stage Floor",
                    &["Reflective", "Matte", "Grid Only", "Hidden"],
                    "Reflective",
                ),
                toggle("ground_reflections", "Ground Reflections", true),
            ],
        )],
        K::TurntableAnimation => vec![section(
            "turntable_anim",
            "Turntable Presentation",
            vec![
                quantity("duration_s", "Duration (s)", Dimension::Unitless, "8.0"),
                quantity("fps", "Frame Rate", Dimension::Unitless, "30"),
                toggle("loop_playback", "Loop Turntable", true),
            ],
        )],
        _ => Vec::new(),
    }
}
