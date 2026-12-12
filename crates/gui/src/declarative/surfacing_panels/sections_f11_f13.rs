// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `PanelSection` blueprints for Class-A Surfacing tools (F11-F13).

use super::SurfacingPanelKind as K;
use crate::declarative::property_panel::blueprint::{SectionBlueprint, chc, qty, sec, sel, tog};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::Dimension;

pub(super) const SECTIONS_F11_F13: &[(K, &[SectionBlueprint])] = &[
    (
        K::NurbsToMesh,
        &[sec(
            "nurbs_to_mesh",
            "Tessellate NURBS to Mesh",
            &[
                sel("surfaces", "Surfaces", SelectorKind::Face, 1, None),
                qty("chord_tol", "Chord Tolerance", Dimension::Length, "0.1 mm"),
                tog("weld_seams", "Weld Shared Seams", true),
            ],
        )],
    ),
    (
        K::MeshSmooth,
        &[sec(
            "mesh_smooth",
            "Taubin Mesh Smooth",
            &[
                sel("mesh", "Target Mesh", SelectorKind::Body, 1, Some(1)),
                qty("iterations", "Iterations", Dimension::Unitless, "4"),
                qty("factor", "Smoothing Weight", Dimension::Unitless, "0.5"),
                tog("lock_boundary", "Lock Open Boundaries", true),
            ],
        )],
    ),
    (
        K::MeshReduce,
        &[sec(
            "mesh_reduce",
            "Decimate Triangle Mesh",
            &[
                sel("mesh", "Target Mesh", SelectorKind::Body, 1, Some(1)),
                qty(
                    "target_tris",
                    "Target Triangles",
                    Dimension::Unitless,
                    "500",
                ),
                tog("preserve_features", "Preserve Sharp Creases", true),
            ],
        )],
    ),
    (
        K::MeshHoleFill,
        &[sec(
            "mesh_hole_fill",
            "Fill Mesh Boundary Holes",
            &[
                sel("mesh", "Target Mesh", SelectorKind::Body, 1, Some(1)),
                chc(
                    "fill_quality",
                    "Patch Blending",
                    &["Flat", "Tangent", "Curvature"],
                    "Tangent",
                ),
                qty("max_edges", "Max Hole Edges", Dimension::Unitless, "64"),
            ],
        )],
    ),
    (
        K::MeshOffset,
        &[sec(
            "mesh_offset",
            "Offset Triangle Mesh",
            &[
                sel("mesh", "Target Mesh", SelectorKind::Body, 1, Some(1)),
                qty("distance", "Offset Distance", Dimension::Length, "1 mm"),
                tog("flip_dir", "Flip Normal Direction", false),
            ],
        )],
    ),
    (
        K::FitNurbsFromMesh,
        &[sec(
            "fit_nurbs_mesh",
            "Fit NURBS Patch from Mesh",
            &[
                sel("mesh", "Scan Mesh", SelectorKind::Body, 1, Some(1)),
                qty("u_degree", "U Degree", Dimension::Unitless, "3"),
                qty("v_degree", "V Degree", Dimension::Unitless, "3"),
                tog("show_deviation", "Report RMS Fit Error", true),
            ],
        )],
    ),
    (
        K::LatticeFfd,
        &[sec(
            "lattice_ffd",
            "3D Free-Form Deformation Lattice",
            &[
                sel("target", "Target Surface", SelectorKind::Face, 1, None),
                qty("u_pts", "U Divisions", Dimension::Unitless, "3"),
                qty("v_pts", "V Divisions", Dimension::Unitless, "3"),
                qty("w_pts", "W Divisions", Dimension::Unitless, "2"),
                qty("disp", "Center Displacement", Dimension::Length, "5 mm"),
            ],
        )],
    ),
    (
        K::BendDeform,
        &[sec(
            "bend_deform",
            "Global Bend Deformer",
            &[
                sel("target", "Target Surface", SelectorKind::Face, 1, None),
                chc("axis", "Bend Axis", &["X", "Y", "Z"], "X"),
                qty("angle", "Bend Angle", Dimension::Angle, "30 deg"),
            ],
        )],
    ),
    (
        K::TwistDeform,
        &[sec(
            "twist_deform",
            "Global Twist Deformer",
            &[
                sel("target", "Target Surface", SelectorKind::Face, 1, None),
                chc("axis", "Twist Axis", &["X", "Y", "Z"], "X"),
                qty("angle", "Twist Angle", Dimension::Angle, "45 deg"),
            ],
        )],
    ),
    (
        K::TaperDeform,
        &[sec(
            "taper_deform",
            "Global Taper Deformer",
            &[
                sel("target", "Target Surface", SelectorKind::Face, 1, None),
                chc("axis", "Taper Axis", &["X", "Y", "Z"], "X"),
                qty("factor", "Taper Factor", Dimension::Unitless, "0.25"),
            ],
        )],
    ),
    (
        K::StretchDeform,
        &[sec(
            "stretch_deform",
            "Global Stretch Deformer",
            &[
                sel("target", "Target Surface", SelectorKind::Face, 1, None),
                chc("axis", "Stretch Axis", &["X", "Y", "Z"], "X"),
                qty("scale", "Scale Factor", Dimension::Unitless, "1.25"),
            ],
        )],
    ),
    (
        K::CanvasMarkup,
        &[sec(
            "canvas_markup",
            "2D Canvas Paint & Review Markup",
            &[
                sel("plane", "Canvas Plane", SelectorKind::WorkPlane, 0, Some(1)),
                chc(
                    "brush",
                    "Brush Tool",
                    &["Pen", "Highlighter", "Callout", "Eraser"],
                    "Pen",
                ),
                qty("stroke_px", "Stroke Width", Dimension::Unitless, "3"),
            ],
        )],
    ),
    (
        K::LayerCollections,
        &[sec(
            "layer_collections",
            "Studio Layer Collections",
            &[
                sel("bodies", "Assigned Bodies", SelectorKind::Body, 0, None),
                tog("visible", "Layer Visible", true),
                tog("reference_lock", "Reference Lock", false),
            ],
        )],
    ),
    (
        K::DisplayStyle,
        &[sec(
            "display_style",
            "Viewport Display & Shadows",
            &[
                chc(
                    "shading",
                    "Display Mode",
                    &["Shaded with Edges", "Shaded", "Wireframe", "Realistic"],
                    "Shaded with Edges",
                ),
                tog("ground_shadows", "Ground Shadows", true),
                tog("ambient_shadows", "Ambient Occlusion", true),
            ],
        )],
    ),
    (
        K::StudioLighting,
        &[sec(
            "studio_lighting",
            "Studio IBL & Key Lighting",
            &[
                chc(
                    "rig",
                    "Lighting Style",
                    &["Warm Studio", "Cool Showroom", "Two Lights", "Outdoor"],
                    "Warm Studio",
                ),
                qty(
                    "shadow_density",
                    "Shadow Density",
                    Dimension::Unitless,
                    "0.6",
                ),
                qty(
                    "shadow_softness",
                    "Shadow Softness",
                    Dimension::Unitless,
                    "0.4",
                ),
            ],
        )],
    ),
    (
        K::StageWorkspace,
        &[sec(
            "stage_workspace",
            "Studio Stage & Variants",
            &[
                chc(
                    "floor",
                    "Stage Floor",
                    &["Reflective", "Matte", "Grid Only", "Hidden"],
                    "Reflective",
                ),
                tog("ground_reflections", "Ground Reflections", true),
            ],
        )],
    ),
    (
        K::TurntableAnimation,
        &[sec(
            "turntable_anim",
            "Turntable Presentation",
            &[
                qty("duration_s", "Duration (s)", Dimension::Unitless, "8.0"),
                qty("fps", "Frame Rate", Dimension::Unitless, "30"),
                tog("loop_playback", "Loop Turntable", true),
            ],
        )],
    ),
];
