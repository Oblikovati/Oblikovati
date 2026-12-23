// SPDX-License-Identifier: GPL-2.0-only
//! NURBS surface orientation reversal and multi-face shell normal unification via BFS over
//! shared boundary edges (Milestone M49 P2, #4253).

use super::TrimExtendError;
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel,
};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const EDGE_SAMPLES: usize = 5;

/// Result of unifying outward normal orientation across a multi-patch NURBS shell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellOrientationResult {
    /// Oriented NURBS patches (any patch with `flipped[i] == true` has been reversed in U).
    pub patches: Vec<NurbsSurfacePatch>,
    /// Per-patch flag indicating whether the input patch was reversed to match shell orientation.
    pub flipped: Vec<bool>,
    /// Number of shared boundary edges discovered across the shell within `tolerance`.
    pub shared_edge_count: usize,
}

impl ShellOrientationResult {
    /// Assemble all oriented patches into a single multi-face ADR-0044 `BrepBodyModel` shell
    /// ready for `TransientBrepRegistry::create_from_model_definition` sewing.
    ///
    /// Example: `let body = unified.to_brep_body_model();`
    pub fn to_brep_body_model(&self) -> BrepBodyModel {
        let faces: Vec<BrepFaceModel> = self
            .patches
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
        let face_indices: Vec<i32> = (0..faces.len() as i32).collect();
        BrepBodyModel {
            solid: false,
            vertices: Vec::new(),
            edges: Vec::new(),
            faces,
            lumps: vec![BrepLumpModel {
                shells: vec![BrepShellModel {
                    faces: face_indices,
                }],
                wires: Vec::new(),
            }],
        }
    }
}

/// Reverse the outward normal orientation of a NURBS surface patch by reversing its U control
/// net, U weights (if rational), and reflected U knot vector without distorting geometry.
///
/// Example:
/// ```ignore
/// let flipped = reverse_surface_orientation(&patch)?;
/// ```ignore
pub fn reverse_surface_orientation(
    patch: &NurbsSurfacePatch,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (u_min, u_max) = patch.u_domain();
    let reflect_sum = u_min + u_max;

    let mut cv_grid = patch.cv_grid.clone();
    cv_grid.reverse();

    let weights = patch.weights.as_ref().map(|w| {
        let mut rw = w.clone();
        rw.reverse();
        rw
    });

    let u_knots: Vec<f64> = patch
        .u_knots
        .iter()
        .rev()
        .map(|&k| reflect_sum - k)
        .collect();

    Ok(NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        weights,
    )?)
}

/// Unify outward surface normal orientation across a multi-patch NURBS shell using BFS over
/// shared boundary edges within `tolerance` (database units `cm`).
///
/// Adjacent faces sharing a boundary edge have consistent outward normals iff they traverse the
/// shared edge in opposite 3D directions along their canonical CCW parametric boundaries.
///
/// Example:
/// ```ignore
/// let unified = unify_shell_normals(&[patch_a, patch_b_flipped], 1e-4)?;
/// assert_eq!(unified.flipped, vec![false, true]);
/// assert_eq!(unified.shared_edge_count, 1);
/// ```ignore
pub fn unify_shell_normals(
    patches: &[NurbsSurfacePatch],
    tolerance: f64,
) -> Result<ShellOrientationResult, TrimExtendError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(TrimExtendError::InvalidInput(format!(
            "shell unification tolerance {tolerance} must be finite and positive"
        )));
    }
    let count = patches.len();
    if count == 0 {
        return Ok(ShellOrientationResult {
            patches: Vec::new(),
            flipped: Vec::new(),
            shared_edge_count: 0,
        });
    }

    let boundary_samples: Vec<[[[f64; 3]; EDGE_SAMPLES]; 4]> =
        patches.iter().map(sample_ccw_boundary_edges).collect();

    let mut adj: Vec<Vec<(usize, bool)>> = vec![Vec::new(); count];
    let mut shared_edge_count = 0usize;

    for i in 0..count {
        for j in (i + 1)..count {
            if let Some(consistent_as_is) =
                find_shared_edge_relation(&boundary_samples[i], &boundary_samples[j], tolerance)
            {
                adj[i].push((j, consistent_as_is));
                adj[j].push((i, consistent_as_is));
                shared_edge_count += 1;
            }
        }
    }

    let mut visited = vec![false; count];
    let mut flipped = vec![false; count];
    let mut queue = VecDeque::new();

    for root in 0..count {
        if visited[root] {
            continue;
        }
        visited[root] = true;
        flipped[root] = false;
        queue.push_back(root);
        while let Some(curr) = queue.pop_front() {
            for &(nb, consistent_as_is) in &adj[curr] {
                if !visited[nb] {
                    visited[nb] = true;
                    flipped[nb] = if consistent_as_is {
                        flipped[curr]
                    } else {
                        !flipped[curr]
                    };
                    queue.push_back(nb);
                }
            }
        }
    }

    let mut out_patches = Vec::with_capacity(count);
    for (idx, patch) in patches.iter().enumerate() {
        if flipped[idx] {
            out_patches.push(reverse_surface_orientation(patch)?);
        } else {
            out_patches.push(patch.clone());
        }
    }

    Ok(ShellOrientationResult {
        patches: out_patches,
        flipped,
        shared_edge_count,
    })
}

/// Sample the 4 natural boundary edges in canonical CCW order (`VMin`, `UMax`, `VMax`, `UMin`).
fn sample_ccw_boundary_edges(patch: &NurbsSurfacePatch) -> [[[f64; 3]; EDGE_SAMPLES]; 4] {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let mut edges = [[[0.0; 3]; EDGE_SAMPLES]; 4];
    let params: [f64; EDGE_SAMPLES] =
        std::array::from_fn(|k| (k as f64) / ((EDGE_SAMPLES - 1) as f64));
    for (k, &t) in params.iter().enumerate() {
        let u_fwd = u0 + t * (u1 - u0);
        let u_rev = u1 - t * (u1 - u0);
        let v_fwd = v0 + t * (v1 - v0);
        let v_rev = v1 - t * (v1 - v0);
        edges[0][k] = patch.eval(u_fwd, v0); // VMin: u_min -> u_max
        edges[1][k] = patch.eval(u1, v_fwd); // UMax: v_min -> v_max
        edges[2][k] = patch.eval(u_rev, v1); // VMax: u_max -> u_min
        edges[3][k] = patch.eval(u0, v_rev); // UMin: v_max -> v_min
    }
    edges
}

/// Compare two patches' boundary edge sets. Returns `Some(true)` if they share an edge traversed
/// in opposite directions (consistent normals), `Some(false)` if traversed in the same direction
/// (opposite normals, one patch must flip), or `None` if no shared edge exists.
fn find_shared_edge_relation(
    edges_a: &[[[f64; 3]; EDGE_SAMPLES]; 4],
    edges_b: &[[[f64; 3]; EDGE_SAMPLES]; 4],
    tolerance: f64,
) -> Option<bool> {
    for ea in edges_a {
        for eb in edges_b {
            let opposite_match = (0..EDGE_SAMPLES)
                .all(|k| vec3::norm(vec3::sub(ea[k], eb[EDGE_SAMPLES - 1 - k])) <= tolerance);
            if opposite_match {
                return Some(true);
            }
            let same_match =
                (0..EDGE_SAMPLES).all(|k| vec3::norm(vec3::sub(ea[k], eb[k])) <= tolerance);
            if same_match {
                return Some(false);
            }
        }
    }
    None
}
