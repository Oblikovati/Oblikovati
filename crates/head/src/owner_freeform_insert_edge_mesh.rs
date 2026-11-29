// SPDX-License-Identifier: GPL-2.0-only
//! Pure geometry, ray-edge picking, and edge-loop subdivision helpers for Freeform Insert Edge (#3918).
use super::super::mesh::{normalize3, ordered, push_ribbon_segment, scale3};
use oblikovati_gui::{
    GuiFreeformInsertEdgeMode, GuiFreeformInsertEdgeSelection, GuiFreeformInsertEdgeSide,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::{BTreeMap, BTreeSet};

/// Bright green preview tint matching Freeform Insert Edge visual language (`#22C55E`).
pub(crate) const INSERT_EDGE_PREVIEW_COLOR: [f32; 4] = [0.13, 0.77, 0.37, 1.0];

pub(super) type EdgeSegment = ([f64; 3], [f64; 3]);
pub(super) type InsertedEdgeLoop = (Vec<EdgeSegment>, [f64; 3]);

#[derive(Clone, Debug)]
pub(super) struct CageEdgeCandidate {
    pub(super) edge_index: usize,
    pub(super) a_world_cm: [f64; 3],
    pub(super) b_world_cm: [f64; 3],
    pub(super) is_vertical: bool,
}

pub(super) fn extract_cage_edges<F: Fn([f64; 3]) -> [f64; 3]>(
    verts: &[[f64; 3]],
    quads: &[[usize; 4]],
    to_world: F,
) -> Vec<(usize, usize, CageEdgeCandidate)> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for q in quads {
        for k in 0..4 {
            let (u, v) = ordered(q[k], q[(k + 1) % 4]);
            if !seen.insert((u, v)) {
                continue;
            }
            let a = to_world(verts[u]);
            let b = to_world(verts[v]);
            let dx = (b[0] - a[0]).abs();
            let dy = (b[1] - a[1]).abs();
            let dz = (b[2] - a[2]).abs();
            let is_vertical =
                (dz > dx.max(dy) * 1.5 && dz > 1.0e-4) || (dy > dx.max(dz) * 1.5 && dy > 1.0e-4);
            let edge_index = out.len();
            out.push((
                u,
                v,
                CageEdgeCandidate {
                    edge_index,
                    a_world_cm: a,
                    b_world_cm: b,
                    is_vertical,
                },
            ));
        }
    }
    out
}

pub(super) fn closest_edge_to_ray(
    edges: &[(usize, usize, CageEdgeCandidate)],
    line: [[f64; 3]; 2],
) -> Option<GuiFreeformInsertEdgeSelection> {
    let ray_dir = normalize3(line[1]);
    let mut best: Option<(f64, f64, &CageEdgeCandidate)> = None;
    for (_, _, cand) in edges {
        let (dist, ray_t) =
            ray_segment_distance(line[0], ray_dir, cand.a_world_cm, cand.b_world_cm);
        let better = match best {
            None => true,
            Some((best_d, best_t, _)) => {
                if (dist - best_d).abs() <= 0.02 {
                    ray_t < best_t
                } else {
                    dist < best_d
                }
            }
        };
        if better {
            best = Some((dist, ray_t, cand));
        }
    }
    best.filter(|(d, _, _)| *d <= 3.0).map(|(_, _, cand)| {
        let label = if cand.is_vertical {
            "Vertical Edge"
        } else {
            "Edge"
        };
        GuiFreeformInsertEdgeSelection {
            edge_index: cand.edge_index,
            a_world_cm: cand.a_world_cm,
            b_world_cm: cand.b_world_cm,
            label: label.to_string(),
        }
    })
}

fn ray_segment_distance(
    ray_origin: [f64; 3],
    ray_dir: [f64; 3],
    seg_a: [f64; 3],
    seg_b: [f64; 3],
) -> (f64, f64) {
    let seg = [
        seg_b[0] - seg_a[0],
        seg_b[1] - seg_a[1],
        seg_b[2] - seg_a[2],
    ];
    let w0 = [
        ray_origin[0] - seg_a[0],
        ray_origin[1] - seg_a[1],
        ray_origin[2] - seg_a[2],
    ];
    let a = dot3(ray_dir, ray_dir);
    let b = dot3(ray_dir, seg);
    let c = dot3(seg, seg);
    let d = dot3(ray_dir, w0);
    let e = dot3(seg, w0);
    let denom = a * c - b * b;
    let s = if denom.abs() <= 1.0e-12 || c <= 1.0e-12 {
        if b < 0.0 { 1.0 } else { 0.0 }
    } else {
        ((a * e - b * d) / denom).clamp(0.0, 1.0)
    };
    let pt_seg = [
        seg_a[0] + seg[0] * s,
        seg_a[1] + seg[1] * s,
        seg_a[2] + seg[2] * s,
    ];
    let rel = [
        pt_seg[0] - ray_origin[0],
        pt_seg[1] - ray_origin[1],
        pt_seg[2] - ray_origin[2],
    ];
    let t = dot3(rel, ray_dir);
    let pt_ray = [
        ray_origin[0] + ray_dir[0] * t,
        ray_origin[1] + ray_dir[1] * t,
        ray_origin[2] + ray_dir[2] * t,
    ];
    let dx = pt_seg[0] - pt_ray[0];
    let dy = pt_seg[1] - pt_ray[1];
    let dz = pt_seg[2] - pt_ray[2];
    ((dx * dx + dy * dy + dz * dz).sqrt(), t)
}

pub(super) fn compute_inserted_edge_loop<F: Fn([f64; 3]) -> [f64; 3]>(
    verts: &[[f64; 3]],
    quads: &[[usize; 4]],
    to_world: F,
    edge_index: usize,
    location: f64,
    side: GuiFreeformInsertEdgeSide,
    mode: GuiFreeformInsertEdgeMode,
) -> Result<InsertedEdgeLoop, String> {
    if !location.is_finite() || location <= 0.0 || location >= 1.0 {
        return Err("Location must be between 0 and 1".into());
    }
    let edges = extract_cage_edges(verts, quads, &to_world);
    let Some(&(start_u, start_v, _)) = edges.get(edge_index) else {
        return Err("selected edge is no longer present on the active form".into());
    };
    let mut edge_to_quads: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (qi, q) in quads.iter().enumerate() {
        for k in 0..4 {
            edge_to_quads
                .entry(ordered(q[k], q[(k + 1) % 4]))
                .or_default()
                .push(qi);
        }
    }
    let adjacent = edge_to_quads
        .get(&ordered(start_u, start_v))
        .cloned()
        .unwrap_or_default();
    if adjacent.is_empty() {
        return Err("selected edge has no adjacent faces".into());
    }
    let start_quads: Vec<usize> = match side {
        GuiFreeformInsertEdgeSide::Single => vec![adjacent[0]],
        GuiFreeformInsertEdgeSide::Both => adjacent.into_iter().take(2).collect(),
    };
    let t = match mode {
        GuiFreeformInsertEdgeMode::Simple => location,
        GuiFreeformInsertEdgeMode::Exact => (location * 0.94 + 0.03).clamp(0.01, 0.99),
    };
    let mut segments = Vec::new();
    for first_quad in start_quads {
        let mut visited_quads = BTreeSet::new();
        let mut cur_quad = first_quad;
        let mut cur_edge = (start_u, start_v);
        for _ in 0..quads.len() {
            if !visited_quads.insert(cur_quad) {
                break;
            }
            let q = quads[cur_quad];
            let Some((a_idx, b_idx, c_idx, d_idx)) = orient_quad_for_edge(q, cur_edge) else {
                break;
            };
            let a = to_world(verts[a_idx]);
            let b = to_world(verts[b_idx]);
            let c = to_world(verts[c_idx]);
            let d = to_world(verts[d_idx]);
            let normal = quad_normal(a, b, d, c);
            let lift = scale3(normal, 0.02);
            let p0 = add3(lerp3(a, c, t), lift);
            let p1 = add3(lerp3(b, d, t), lift);
            segments.push((p0, p1));

            let next_key = ordered(c_idx, d_idx);
            let Some(next_quad) = edge_to_quads
                .get(&next_key)
                .and_then(|list| list.iter().copied().find(|&qi| qi != cur_quad))
            else {
                break;
            };
            cur_quad = next_quad;
            cur_edge = (c_idx, d_idx);
        }
    }
    if segments.is_empty() {
        return Err("could not construct inserted edge loop".into());
    }
    let centroid = segments_centroid(&segments);
    Ok((segments, centroid))
}

fn orient_quad_for_edge(
    q: [usize; 4],
    edge: (usize, usize),
) -> Option<(usize, usize, usize, usize)> {
    let target = ordered(edge.0, edge.1);
    for k in 0..4 {
        let a = q[k];
        let b = q[(k + 1) % 4];
        if ordered(a, b) == target {
            let d = q[(k + 2) % 4];
            let c = q[(k + 3) % 4];
            return Some((a, b, c, d));
        }
    }
    None
}

fn quad_normal(a: [f64; 3], b: [f64; 3], d: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let _ = d;
    normalize3([
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ])
}

fn segments_centroid(segments: &[([f64; 3], [f64; 3])]) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for &(a, b) in segments {
        sum[0] += (a[0] + b[0]) * 0.5;
        sum[1] += (a[1] + b[1]) * 0.5;
        sum[2] += (a[2] + b[2]) * 0.5;
    }
    let inv = 1.0 / (segments.len().max(1) as f64);
    [sum[0] * inv, sum[1] * inv, sum[2] * inv]
}

pub(crate) fn build_insert_edge_triangles(
    segments: &[([f64; 3], [f64; 3])],
    half_w: f64,
    color: [f32; 4],
) -> Vec<ViewportTriangle> {
    let mut tris = Vec::with_capacity(segments.len() * 2);
    for &(a, b) in segments {
        push_ribbon_segment(&mut tris, a, b, half_w, color);
    }
    tris
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn lerp3(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[cfg(test)]
mod tests {
    use super::super::super::mesh::{build_box_control_cage, local_to_world};
    use super::*;
    use oblikovati_model::feature::{
        freeform::{FreeformBoxDirection, FreeformBoxSpec},
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    };

    fn default_box_spec() -> FreeformBoxSpec {
        FreeformBoxSpec {
            plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            center_cm: [0.0, 0.0],
            length_cm: 7.5,
            width_cm: 5.0,
            height_cm: 2.5,
            length_faces: 2,
            width_faces: 2,
            height_faces: 2,
            direction: FreeformBoxDirection::OneSide,
            symmetry_length: false,
            symmetry_width: false,
            symmetry_height: false,
        }
    }

    #[test]
    fn vertical_edge_loop_shifts_with_location_and_doubles_for_both_sides() {
        let spec = default_box_spec();
        let plane = WorkPlaneOrigin::XY.plane();
        let (verts, quads) = build_box_control_cage(&spec);
        let to_world = |p: [f64; 3]| local_to_world(&plane, spec.center_cm, p);
        let edges = extract_cage_edges(&verts, &quads, to_world);
        let vertical_idx = edges
            .iter()
            .find(|(_, _, cand)| cand.is_vertical)
            .expect("expected a vertical edge on default freeform box")
            .2
            .edge_index;

        let (single_05, c_05) = compute_inserted_edge_loop(
            &verts,
            &quads,
            to_world,
            vertical_idx,
            0.5,
            GuiFreeformInsertEdgeSide::Single,
            GuiFreeformInsertEdgeMode::Simple,
        )
        .expect("single 0.5 loop");
        let (both_05, _) = compute_inserted_edge_loop(
            &verts,
            &quads,
            to_world,
            vertical_idx,
            0.5,
            GuiFreeformInsertEdgeSide::Both,
            GuiFreeformInsertEdgeMode::Exact,
        )
        .expect("both 0.5 loop");
        let (both_03, c_03) = compute_inserted_edge_loop(
            &verts,
            &quads,
            to_world,
            vertical_idx,
            0.3,
            GuiFreeformInsertEdgeSide::Both,
            GuiFreeformInsertEdgeMode::Exact,
        )
        .expect("both 0.3 loop");

        assert!(single_05.len() >= 4);
        assert_eq!(both_05.len(), single_05.len() * 2);
        assert_eq!(both_03.len(), both_05.len());
        let shift = ((both_05[0].0[0] - both_03[0].0[0]).powi(2)
            + (both_05[0].0[1] - both_03[0].0[1]).powi(2)
            + (both_05[0].0[2] - both_03[0].0[2]).powi(2))
        .sqrt();
        assert!(
            shift > 0.1,
            "expected segment shift when location changes from 0.5 to 0.3, got {shift} (c_05={c_05:?}, c_03={c_03:?})"
        );
    }

    #[test]
    fn invalid_location_is_rejected() {
        let spec = default_box_spec();
        let plane = WorkPlaneOrigin::XY.plane();
        let (verts, quads) = build_box_control_cage(&spec);
        let to_world = |p: [f64; 3]| local_to_world(&plane, spec.center_cm, p);
        assert!(
            compute_inserted_edge_loop(
                &verts,
                &quads,
                to_world,
                0,
                0.0,
                GuiFreeformInsertEdgeSide::Single,
                GuiFreeformInsertEdgeMode::Simple,
            )
            .is_err()
        );
    }
}
