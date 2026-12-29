// SPDX-License-Identifier: GPL-2.0-only
//! Multi-face developable chain layout for Unwrap: unfolds connected planar/cylindrical faces
//! into a single contiguous planar shell by rigid 2D edge matching.

use crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
use martensite_tkbrep::{brep::BRepTool, topexp, topods::Edge};
use std::collections::VecDeque;

/// One boundary edge of an unfolded face: its 2D endpoints and matching 3D endpoints.
pub(super) struct UnwrapEdge {
    pub(super) p2d: [[f64; 2]; 2],
    pub(super) p3d: [[f64; 3]; 2],
}

/// One unfolded face before chain placement.
pub(super) struct FlatFace {
    pub(super) edges: Vec<UnwrapEdge>,
}

/// 2D rigid motion (rotation + translation) placing a face onto a shared edge.
#[derive(Clone, Copy)]
struct Rigid2d {
    origin: [f64; 2],
    target: [f64; 2],
    cos: f64,
    sin: f64,
}

impl Rigid2d {
    fn translate_u(shift: f64) -> Self {
        Self {
            origin: [0.0, 0.0],
            target: [shift, 0.0],
            cos: 1.0,
            sin: 0.0,
        }
    }

    fn map_point(self, q: [f64; 2]) -> [f64; 2] {
        let dq = [q[0] - self.origin[0], q[1] - self.origin[1]];
        [
            self.target[0] + self.cos * dq[0] - self.sin * dq[1],
            self.target[1] + self.sin * dq[0] + self.cos * dq[1],
        ]
    }
}

/// Extract the 3D start and end points of `edge` in its cumulative orientation.
pub(super) fn edge_endpoints_3d(edge: &Edge) -> Result<[[f64; 3]; 2], String> {
    let (v1, v2) = topexp::vertices(edge, true);
    let p1 = BRepTool::pnt(&v1).map_err(|e| e.to_string())?;
    let p2 = BRepTool::pnt(&v2).map_err(|e| e.to_string())?;
    Ok([[p1.x(), p1.y(), p1.z()], [p2.x(), p2.y(), p2.z()]])
}

/// Arrange one or more unfolded faces into 2D outlines, stitching shared 3D edges rigidly.
pub(super) fn layout_chain(faces: Vec<FlatFace>, gap: f64) -> Vec<Vec<[f64; 2]>> {
    let mut placed: Vec<Option<Vec<UnwrapEdge>>> = (0..faces.len()).map(|_| None).collect();
    for seed in 0..faces.len() {
        if placed[seed].is_some() {
            continue;
        }
        let shifted = place_component_seed(&placed, &faces[seed], gap);
        placed[seed] = Some(shifted);
        expand_bfs(&faces, &mut placed, seed);
    }
    placed
        .into_iter()
        .flatten()
        .map(|edges| edges.into_iter().map(|e| e.p2d[0]).collect())
        .collect()
}

fn expand_bfs(faces: &[FlatFace], placed: &mut [Option<Vec<UnwrapEdge>>], seed: usize) {
    let mut queue = VecDeque::from([seed]);
    while let Some(curr) = queue.pop_front() {
        for next in 0..faces.len() {
            if placed[next].is_some() {
                continue;
            }
            let Some(curr_edges) = placed[curr].as_deref() else {
                continue;
            };
            if let Some(motion) = shared_edge_transform(curr_edges, &faces[next]) {
                placed[next] = Some(apply_rigid(&faces[next], motion));
                queue.push_back(next);
            }
        }
    }
}

fn place_component_seed(
    placed: &[Option<Vec<UnwrapEdge>>],
    face: &FlatFace,
    gap: f64,
) -> Vec<UnwrapEdge> {
    let Some(prev_max_u) = placed_max_u(placed) else {
        return clone_edges(face);
    };
    let shift = prev_max_u + gap - face_min_u(face);
    apply_rigid(face, Rigid2d::translate_u(shift))
}

fn face_min_u(face: &FlatFace) -> f64 {
    face.edges
        .iter()
        .map(|e| e.p2d[0][0])
        .fold(f64::MAX, f64::min)
}

fn placed_max_u(placed: &[Option<Vec<UnwrapEdge>>]) -> Option<f64> {
    placed
        .iter()
        .flatten()
        .flat_map(|edges| edges.iter().map(|e| e.p2d[0][0]))
        .fold(None, |acc, u| Some(acc.map_or(u, |m: f64| m.max(u))))
}

fn clone_edges(face: &FlatFace) -> Vec<UnwrapEdge> {
    face.edges
        .iter()
        .map(|e| UnwrapEdge {
            p2d: e.p2d,
            p3d: e.p3d,
        })
        .collect()
}

fn apply_rigid(face: &FlatFace, motion: Rigid2d) -> Vec<UnwrapEdge> {
    face.edges
        .iter()
        .map(|e| UnwrapEdge {
            p2d: [motion.map_point(e.p2d[0]), motion.map_point(e.p2d[1])],
            p3d: e.p3d,
        })
        .collect()
}

fn shared_edge_transform(placed_edges: &[UnwrapEdge], next: &FlatFace) -> Option<Rigid2d> {
    for a in placed_edges {
        for b in &next.edges {
            if points_match_3d(a.p3d[0], b.p3d[1]) && points_match_3d(a.p3d[1], b.p3d[0]) {
                return rigid_from_edges(b.p2d, [a.p2d[1], a.p2d[0]]);
            }
            if points_match_3d(a.p3d[0], b.p3d[0]) && points_match_3d(a.p3d[1], b.p3d[1]) {
                return rigid_from_edges(b.p2d, a.p2d);
            }
        }
    }
    None
}

fn points_match_3d(a: [f64; 3], b: [f64; 3]) -> bool {
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    (dx * dx + dy * dy + dz * dz).sqrt() <= GEOMETRIC_COINCIDENCE_TOL
}

fn rigid_from_edges(src: [[f64; 2]; 2], dst: [[f64; 2]; 2]) -> Option<Rigid2d> {
    let s = [src[1][0] - src[0][0], src[1][1] - src[0][1]];
    let d = [dst[1][0] - dst[0][0], dst[1][1] - dst[0][1]];
    let sl = s[0].hypot(s[1]);
    let dl = d[0].hypot(d[1]);
    if sl <= GEOMETRIC_COINCIDENCE_TOL || dl <= GEOMETRIC_COINCIDENCE_TOL {
        return None;
    }
    let (sx, sy) = (s[0] / sl, s[1] / sl);
    let (dx, dy) = (d[0] / dl, d[1] / dl);
    Some(Rigid2d {
        origin: src[0],
        target: dst[0],
        cos: sx * dx + sy * dy,
        sin: sx * dy - sy * dx,
    })
}
