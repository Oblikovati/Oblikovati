// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral unit tests covering trim chains, surface extension modes, Coons patches,
//! NURBS primitives + options, evaluation tools, SubD ops, and styled corner blends (M50).

use crate::feature::non_parametric_base::{BrepBodyModel, BrepFaceModel};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::eval_tools::{
    VisualClipState, classify_section_axis, compute_mesh_mass_properties,
    evaluate_min_max_curvature, evaluate_points_to_plane, evaluate_wad_impact_curve,
    extract_horizon_cos, inspect_surface_geometry, is_mesh_closed, signed_mesh_volume,
    sort_sections_to_layers,
};
use crate::surfacing::fillets_blends::{
    CornerBlendStyle, CornerBoundary, CornerFadeOut, CornerOptionBoundary, CornerOptionSpec,
    SurfaceEdgeSide, build_corner_blend_styled, verify_corner_blend_styled,
};
use crate::surfacing::keypoint_circle;
use crate::surfacing::mesh::TriangleMesh;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, SquareBoundarySpec, apply_boundary_tangent_angle,
    primitive_cone, primitive_cone_with_options, primitive_cube, primitive_cube_bicubic,
    primitive_cube_brep_body, primitive_cube_with_options, primitive_cylinder,
    primitive_cylinder_with_options, primitive_plane, primitive_plane_with_options,
    primitive_sphere, primitive_sphere_no_pole, primitive_sphere_with_options, primitive_torus,
    primitive_torus_with_options, square_coons_patch, square_patch_from_boundaries,
};
use crate::surfacing::studio::DisplayLayerManager;
use crate::surfacing::subd::{
    SubdCage, SubdError, canonical_edge, subd_bridge_edge_loops, subd_bridge_faces,
    subd_delete_face, subd_extrude_face, subd_set_edge_crease,
};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
use crate::surfacing::trim_extend::{
    ExtendMode, TrimExtendError, TrimKeepRegion, extend_surface_edge, trim_body_by_3d_curve,
    trim_body_by_plane, trim_body_with_uv_loop,
};
use crate::vec3;
use std::f64::consts::FRAC_1_SQRT_2;

fn line_c(a: [f64; 3], b: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, vec![a, b], None).expect("line")
}

fn closed_box_mesh(lx: f64, ly: f64, lz: f64) -> TriangleMesh {
    let v = vec![
        [0.0, 0.0, 0.0],
        [lx, 0.0, 0.0],
        [lx, ly, 0.0],
        [0.0, ly, 0.0],
        [0.0, 0.0, lz],
        [lx, 0.0, lz],
        [lx, ly, lz],
        [0.0, ly, lz],
    ];
    let t = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [2, 3, 7],
        [2, 7, 6],
        [0, 4, 7],
        [0, 7, 3],
        [1, 2, 6],
        [1, 6, 5],
    ];
    TriangleMesh::new(v, t).expect("closed box mesh")
}

fn crowned_patch() -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (i, row) in grid.iter_mut().enumerate() {
        for (j, pt) in row.iter_mut().enumerate() {
            let z = if (i == 1 || i == 2) && (j == 1 || j == 2) {
                2.0
            } else {
                0.0
            };
            *pt = [i as f64 * 3.0, j as f64 * 3.0, z];
        }
    }
    let k = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, k.clone(), k, grid, None).expect("crowned patch")
}

mod cases_1;
mod cases_2;
mod cases_3;
