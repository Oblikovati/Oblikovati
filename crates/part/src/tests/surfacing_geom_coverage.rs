// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral unit tests covering trim chains, surface extension modes, Coons patches,
//! NURBS primitives + options, evaluation tools, SubD ops, and styled corner blends (M50).

use crate::feature::non_parametric_base::{BrepBodyModel, BrepFaceModel};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::keypoint_curves::keypoint_circle;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, PrimarySurfaceError, primitive_cone_with_options,
    primitive_cube_with_options, primitive_cylinder_with_options, primitive_plane,
    primitive_plane_with_options, primitive_sphere, primitive_sphere_with_options, primitive_torus,
    primitive_torus_with_options,
    primitives::{primitive_cone, primitive_cube, primitive_cylinder},
    square_coons_patch,
};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::trim_extend::{
    ExtendMode, TrimExtendError, TrimKeepRegion, extend_surface_edge, trim_body_by_3d_curve,
    trim_body_by_plane, trim_body_with_uv_loop,
};
use crate::vec3;
use std::f64::consts::FRAC_1_SQRT_2;

fn line_c(a: [f64; 3], b: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(1, vec![a, b], None).expect("line")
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
