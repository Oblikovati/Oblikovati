// SPDX-License-Identifier: GPL-2.0-only
//! Exact SubD-to-NURBS conversion of regular Catmull-Clark quad faces into
//! clamped bicubic B-spline `NurbsSurfacePatch`es and multi-patch ADR-0044 `BrepBodyModel`
//! (Milestone M49 P4, #4257).

use super::{
    SubdCage, SubdError, catmull_clark_subdivide,
    stencil::{HalfEdgeTopology, Stencil},
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

/// Exact 1D uniform cubic B-spline to cubic Bezier basis-conversion matrix on `[0, 1]`.
const BSPLINE_TO_BEZIER: [[f64; 4]; 4] = [
    [1.0 / 6.0, 4.0 / 6.0, 1.0 / 6.0, 0.0],
    [0.0, 4.0 / 6.0, 2.0 / 6.0, 0.0],
    [0.0, 2.0 / 6.0, 4.0 / 6.0, 0.0],
    [0.0, 1.0 / 6.0, 4.0 / 6.0, 1.0 / 6.0],
];

/// Output of converting a SubD cage into exact bicubic NURBS patches and an ADR-0044 B-Rep body.
#[derive(Clone, Debug, PartialEq)]
pub struct SubdNurbsConversion {
    pub patches: Vec<NurbsSurfacePatch>,
    pub brep_body: BrepBodyModel,
    pub regular_face_count: usize,
    pub skipped_irregular_faces: usize,
}

/// Convert regular quad faces, also those on an open border, of `cage` (after `pre_subdiv_levels` of
/// Catmull-Clark pre-subdivision to isolate extraordinary vertices) into exact bicubic B-spline
/// `NurbsSurfacePatch`es and an assembled multi-patch ADR-0044 `BrepBodyModel`.
///
/// Example: `let conv = subd_to_nurbs_patches(&cage, 2)?;`
pub fn subd_to_nurbs_patches(
    cage: &SubdCage,
    pre_subdiv_levels: usize,
) -> Result<SubdNurbsConversion, SubdError> {
    let refined = catmull_clark_subdivide(cage, pre_subdiv_levels)?;
    let topo = HalfEdgeTopology::build(&refined);

    let mut patches = Vec::new();
    let mut skipped_irregular_faces = 0usize;

    for fi in 0..refined.faces.len() {
        let Some(stencil) = topo.regular_stencil(&refined, fi) else {
            skipped_irregular_faces += 1;
            continue;
        };
        let patch = build_bicubic_patch(&stencil)?;
        patches.push(patch);
    }

    if patches.is_empty() {
        return Err(SubdError::NoRegularPatches { pre_subdiv_levels });
    }

    let brep_body = patches_to_brep_body(&patches)?;
    Ok(SubdNurbsConversion {
        regular_face_count: patches.len(),
        patches,
        brep_body,
        skipped_irregular_faces,
    })
}

/// Assemble a non-empty slice of `NurbsSurfacePatch`es into a single-shell ADR-0044
/// `BrepBodyModel` so Martensite stitches shared patch boundaries.
///
/// Example: `let body = patches_to_brep_body(&patches)?;`
pub fn patches_to_brep_body(patches: &[NurbsSurfacePatch]) -> Result<BrepBodyModel, SubdError> {
    if patches.is_empty() {
        return Err(SubdError::NoRegularPatches {
            pre_subdiv_levels: 0,
        });
    }
    let faces = patches
        .iter()
        .map(|patch| BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".to_string(),
                bspline: Some(patch.to_bspline_surface_model()),
                ..Default::default()
            },
            ..Default::default()
        })
        .collect();
    Ok(BrepBodyModel {
        solid: false,
        vertices: Vec::new(),
        edges: Vec::new(),
        faces,
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel {
                faces: (0..patches.len() as i32).collect(),
            }],
            wires: Vec::new(),
        }],
    })
}

fn build_bicubic_patch(stencil: &Stencil) -> Result<NurbsSurfacePatch, SubdError> {
    // Convert uniform bicubic B-spline 4x4 control net P into clamped bicubic Bezier net Q = M * P * M^T.
    let mut temp = [[[0.0; 3]; 4]; 4];
    for iu in 0..4 {
        for j in 0..4 {
            let mut acc = [0.0; 3];
            for k in 0..4 {
                let w = BSPLINE_TO_BEZIER[iu][k];
                let p = stencil[k][j];
                acc[0] += w * p[0];
                acc[1] += w * p[1];
                acc[2] += w * p[2];
            }
            temp[iu][j] = acc;
        }
    }

    let mut cv_grid = vec![vec![[0.0; 3]; 4]; 4];
    for iu in 0..4 {
        for iv in 0..4 {
            let mut acc = [0.0; 3];
            for k in 0..4 {
                let w = BSPLINE_TO_BEZIER[iv][k];
                let p = temp[iu][k];
                acc[0] += w * p[0];
                acc[1] += w * p[1];
                acc[2] += w * p[2];
            }
            cv_grid[iu][iv] = acc;
        }
    }

    let clamped = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    Ok(NurbsSurfacePatch::new(
        3,
        3,
        clamped.clone(),
        clamped,
        cv_grid,
        None,
    )?)
}
