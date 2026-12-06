// SPDX-License-Identifier: GPL-2.0-only
//! Exact SubD-to-NURBS conversion of regular valence-4 interior Catmull-Clark quad faces into
//! clamped bicubic B-spline `NurbsSurfacePatch`es and multi-patch ADR-0044 `BrepBodyModel`
//! (Milestone M49 P4, #4257).

use super::{SubdCage, SubdError, canonical_edge, catmull_clark_subdivide};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use std::collections::{BTreeMap, BTreeSet};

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

/// Convert regular valence-4 interior quad faces of `cage` (after `pre_subdiv_levels` of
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
        let Some(grid_idx) = topo.extract_regular_4x4_stencil(&refined, fi) else {
            skipped_irregular_faces += 1;
            continue;
        };
        let patch = build_bicubic_patch(&refined.vertices, &grid_idx)?;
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

struct HalfEdgeTopology {
    half_edge_to_face: BTreeMap<(usize, usize), usize>,
    edge_face_count: BTreeMap<(usize, usize), usize>,
    vertex_face_count: Vec<usize>,
    vertex_neighbors: Vec<BTreeSet<usize>>,
}

impl HalfEdgeTopology {
    fn build(cage: &SubdCage) -> Self {
        let v_count = cage.vertices.len();
        let mut half_edge_to_face = BTreeMap::new();
        let mut edge_face_count = BTreeMap::new();
        let mut vertex_face_count = vec![0usize; v_count];
        let mut vertex_neighbors = vec![BTreeSet::new(); v_count];

        for (fi, face) in cage.faces.iter().enumerate() {
            let k = face.len();
            for i in 0..k {
                let u = face[i];
                let v = face[(i + 1) % k];
                half_edge_to_face.insert((u, v), fi);
                *edge_face_count.entry(canonical_edge(u, v)).or_insert(0) += 1;
                vertex_face_count[u] += 1;
                vertex_neighbors[u].insert(v);
                vertex_neighbors[v].insert(u);
            }
        }
        Self {
            half_edge_to_face,
            edge_face_count,
            vertex_face_count,
            vertex_neighbors,
        }
    }

    fn is_regular_interior_vertex(&self, v: usize) -> bool {
        if self.vertex_face_count[v] != 4 || self.vertex_neighbors[v].len() != 4 {
            return false;
        }
        self.vertex_neighbors[v]
            .iter()
            .all(|&nb| self.edge_face_count.get(&canonical_edge(v, nb)) == Some(&2))
    }

    fn quad_after_edge(&self, cage: &SubdCage, u: usize, v: usize) -> Option<(usize, usize)> {
        let fi = *self.half_edge_to_face.get(&(u, v))?;
        let face = &cage.faces[fi];
        if face.len() != 4 {
            return None;
        }
        let pos = face.iter().position(|&x| x == u)?;
        if face[(pos + 1) % 4] != v {
            return None;
        }
        Some((face[(pos + 2) % 4], face[(pos + 3) % 4]))
    }

    fn extract_regular_4x4_stencil(&self, cage: &SubdCage, fi: usize) -> Option<[[usize; 4]; 4]> {
        let face = &cage.faces[fi];
        if face.len() != 4 {
            return None;
        }
        let [p11, p21, p22, p12] = [face[0], face[1], face[2], face[3]];
        if ![p11, p21, p22, p12]
            .iter()
            .all(|&v| self.is_regular_interior_vertex(v))
        {
            return None;
        }

        // Four edge-adjacent quads around the central regular quad.
        let (p10, p20) = self.quad_after_edge(cage, p21, p11)?;
        let (p31, p32) = self.quad_after_edge(cage, p22, p21)?;
        let (p23, p13) = self.quad_after_edge(cage, p12, p22)?;
        let (p02, p01) = self.quad_after_edge(cage, p11, p12)?;

        // Four corner-adjacent quads with closing-vertex consistency checks.
        let (p00, chk_p10) = self.quad_after_edge(cage, p11, p01)?;
        let (p30, chk_p31) = self.quad_after_edge(cage, p21, p20)?;
        let (p33, chk_p23) = self.quad_after_edge(cage, p22, p32)?;
        let (p03, chk_p02) = self.quad_after_edge(cage, p12, p13)?;
        if chk_p10 != p10 || chk_p31 != p31 || chk_p23 != p23 || chk_p02 != p02 {
            return None;
        }

        Some([
            [p00, p01, p02, p03],
            [p10, p11, p12, p13],
            [p20, p21, p22, p23],
            [p30, p31, p32, p33],
        ])
    }
}

fn build_bicubic_patch(
    vertices: &[[f64; 3]],
    stencil: &[[usize; 4]; 4],
) -> Result<NurbsSurfacePatch, SubdError> {
    // Convert uniform bicubic B-spline 4x4 control net P into clamped bicubic Bezier net Q = M * P * M^T.
    let mut temp = [[[0.0; 3]; 4]; 4];
    for iu in 0..4 {
        for j in 0..4 {
            let mut acc = [0.0; 3];
            for k in 0..4 {
                let w = BSPLINE_TO_BEZIER[iu][k];
                let p = vertices[stencil[k][j]];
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
