// SPDX-License-Identifier: GPL-2.0-only
//! Freeform control-cage edge extraction, ray picking, loop traversal, and crease highlight ribbons (#3918).
use super::mesh::{build_box_control_cage, local_to_world, ordered, push_ribbon_segment};
use oblikovati_model::{feature::freeform::FreeformBoxSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;
use std::collections::{BTreeMap, BTreeSet};

/// Bright glowing teal highlight for currently selected edge(s) or edge loop (#3918).
pub(crate) const CREASE_HIGHLIGHT_COLOR: [f32; 4] = [0.18, 0.83, 0.75, 1.0];
/// Emphasized amber/gold ridge for accepted creased edges on the active freeform (#3918).
pub(crate) const CREASED_EDGE_COLOR: [f32; 4] = [0.95, 0.62, 0.16, 1.0];

/// Stable topology key for an undirected control-cage edge: `(primitive_index, v_min, v_max)`.
pub(crate) type FreeformEdgeId = (usize, usize, usize);

/// World-space segment for one freeform control-cage edge.
#[derive(Clone, Debug)]
pub(crate) struct FreeformEdgeSegment {
    pub(crate) id: FreeformEdgeId,
    pub(crate) a: [f64; 3],
    pub(crate) b: [f64; 3],
}

/// Extract undirected control-cage edges and quad topology for a Freeform Box primitive.
pub(crate) fn extract_box_control_edges(
    primitive_index: usize,
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
) -> (Vec<FreeformEdgeSegment>, Vec<[usize; 4]>) {
    let (verts, quads) = build_box_control_cage(spec);
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let mut seen = BTreeSet::new();
    let mut edges = Vec::new();
    for q in &quads {
        for k in 0..4 {
            let (u, v) = ordered(q[k], q[(k + 1) % 4]);
            if seen.insert((u, v)) {
                edges.push(FreeformEdgeSegment {
                    id: (primitive_index, u, v),
                    a: to_world(verts[u]),
                    b: to_world(verts[v]),
                });
            }
        }
    }
    (edges, quads)
}

/// Find the closest edge segment to a 3D picking ray within `max_dist`.
pub(crate) fn pick_nearest_edge(
    line: [[f64; 3]; 2],
    edges: &[FreeformEdgeSegment],
    max_dist: f64,
) -> Option<FreeformEdgeId> {
    let mut best: Option<(f64, FreeformEdgeId)> = None;
    for seg in edges {
        let dist = ray_to_segment_distance(line, seg.a, seg.b);
        if dist <= max_dist && best.is_none_or(|(b_dist, _)| dist < b_dist) {
            best = Some((dist, seg.id));
        }
    }
    best.map(|(_, id)| id)
}

/// Traverse an edge loop across regular (valence-4) quad vertices starting from `(u, v)`.
pub(crate) fn compute_edge_loop(
    quads: &[[usize; 4]],
    primitive_index: usize,
    start: (usize, usize),
) -> Vec<FreeformEdgeId> {
    let start = ordered(start.0, start.1);
    let mut vert_edges: BTreeMap<usize, BTreeSet<(usize, usize)>> = BTreeMap::new();
    let mut edge_quads: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (qi, q) in quads.iter().enumerate() {
        for k in 0..4 {
            let e = ordered(q[k], q[(k + 1) % 4]);
            vert_edges.entry(e.0).or_default().insert(e);
            vert_edges.entry(e.1).or_default().insert(e);
            edge_quads.entry(e).or_default().push(qi);
        }
    }

    let mut loop_edges = BTreeSet::new();
    loop_edges.insert((primitive_index, start.0, start.1));

    for &initial_curr in &[start.1, start.0] {
        let mut curr_v = initial_curr;
        let mut curr_e = start;
        for _ in 0..quads.len().max(16) {
            let Some(next_e) = next_loop_edge(curr_v, curr_e, &vert_edges, &edge_quads) else {
                break;
            };
            let id = (primitive_index, next_e.0, next_e.1);
            if !loop_edges.insert(id) {
                break;
            }
            let next_v = if next_e.0 == curr_v {
                next_e.1
            } else {
                next_e.0
            };
            if next_v == curr_v {
                break;
            }
            curr_v = next_v;
            curr_e = next_e;
        }
    }
    loop_edges.into_iter().collect()
}

fn next_loop_edge(
    vertex: usize,
    incoming: (usize, usize),
    vert_edges: &BTreeMap<usize, BTreeSet<(usize, usize)>>,
    edge_quads: &BTreeMap<(usize, usize), Vec<usize>>,
) -> Option<(usize, usize)> {
    let incident = vert_edges.get(&vertex)?;
    if incident.len() != 4 {
        return None;
    }
    let incoming_quads = edge_quads.get(&incoming)?;
    incident.iter().copied().find(|&candidate| {
        if candidate == incoming {
            return false;
        }
        let Some(cand_quads) = edge_quads.get(&candidate) else {
            return false;
        };
        !cand_quads.iter().any(|q| incoming_quads.contains(q))
    })
}

/// Emit crease ridge and active selection highlight ribbons into `out`.
pub(crate) fn push_crease_overlay_triangles(
    out: &mut Vec<ViewportTriangle>,
    edges: &[FreeformEdgeSegment],
    creased: &BTreeSet<FreeformEdgeId>,
    selected: &BTreeSet<FreeformEdgeId>,
) {
    for seg in edges {
        if selected.contains(&seg.id) {
            push_ribbon_segment(out, seg.a, seg.b, 0.065, CREASE_HIGHLIGHT_COLOR);
        } else if creased.contains(&seg.id) {
            push_ribbon_segment(out, seg.a, seg.b, 0.045, CREASED_EDGE_COLOR);
        }
    }
}

fn ray_to_segment_distance(line: [[f64; 3]; 2], a: [f64; 3], b: [f64; 3]) -> f64 {
    let u = sub(line[1], line[0]);
    let v = sub(b, a);
    let w = sub(line[0], a);
    let aa = dot(u, u);
    let bb = dot(u, v);
    let cc = dot(v, v);
    let dd = dot(u, w);
    let ee = dot(v, w);
    let denom = aa * cc - bb * bb;
    let t_seg = if denom.abs() < 1e-12 {
        if cc > 1e-12 {
            (ee / cc).clamp(0.0, 1.0)
        } else {
            0.0
        }
    } else {
        ((aa * ee - bb * dd) / denom).clamp(0.0, 1.0)
    };
    let s_ray = if aa > 1e-12 {
        (bb * t_seg - dd) / aa
    } else {
        0.0
    };
    let p_ray = [
        line[0][0] + u[0] * s_ray,
        line[0][1] + u[1] * s_ray,
        line[0][2] + u[2] * s_ray,
    ];
    let p_seg = [
        a[0] + v[0] * t_seg,
        a[1] + v[1] * t_seg,
        a[2] + v[2] * t_seg,
    ];
    let diff = sub(p_ray, p_seg);
    dot(diff, diff).sqrt()
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_box_midline_edge_produces_closed_eight_edge_loop() {
        let spec = FreeformBoxSpec::default();
        let (edges, quads) = extract_box_control_edges(0, &SketchPlane::xy(), &spec);
        assert_eq!(edges.len(), 48);
        let midline = edges
            .iter()
            .find(|e| (e.a[2] - 1.25).abs() < 1e-6 && (e.b[2] - 1.25).abs() < 1e-6)
            .expect("expected a midline horizontal edge on the 2x2x2 box");
        let loop_ids = compute_edge_loop(&quads, 0, (midline.id.1, midline.id.2));
        assert_eq!(loop_ids.len(), 8, "expected closed 8-edge loop around box");
    }

    #[test]
    fn ray_picking_finds_nearest_box_edge_and_emits_highlight_ribbons() {
        let spec = FreeformBoxSpec::default();
        let (edges, _) = extract_box_control_edges(0, &SketchPlane::xy(), &spec);
        let target = &edges[0];
        let mid = [
            (target.a[0] + target.b[0]) * 0.5,
            (target.a[1] + target.b[1]) * 0.5,
            (target.a[2] + target.b[2]) * 0.5,
        ];
        let ray = [
            [mid[0], mid[1], mid[2] + 10.0],
            [mid[0], mid[1], mid[2] - 10.0],
        ];
        let picked = pick_nearest_edge(ray, &edges, 1.0);
        assert_eq!(picked, Some(target.id));

        let mut selected = BTreeSet::new();
        selected.insert(target.id);
        let mut tris = Vec::new();
        push_crease_overlay_triangles(&mut tris, &edges, &BTreeSet::new(), &selected);
        assert_eq!(tris.len(), 2);
        assert_eq!(tris[0].color, CREASE_HIGHLIGHT_COLOR);
    }
}
