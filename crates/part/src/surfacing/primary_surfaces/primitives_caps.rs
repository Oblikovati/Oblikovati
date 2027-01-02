// SPDX-License-Identifier: GPL-2.0-only
//! Planar end-cap construction for cylindrical and conical NURBS primitives (S3, #4251).

use super::{vec_add, vec_cross, vec_dot, vec_scale};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel,
    BrepSurfaceModel, BrepVertexModel,
};
use std::f64::consts::TAU;

pub(super) fn append_planar_cap(
    body: &mut BrepBodyModel,
    (center, normal, axis, radial): ([f64; 3], [f64; 3], [f64; 3], [f64; 3]),
    (radius, sweep_rad): (f64, f64),
) {
    let full = sweep_rad >= TAU - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let uses = if full {
        full_circle_cap_uses(body, (center, normal, radial), radius)
    } else {
        sector_cap_uses(body, (center, normal, axis, radial), (radius, sweep_rad))
    };
    push_planar_face(body, center, normal, uses);
}

fn full_circle_cap_uses(
    body: &mut BrepBodyModel,
    (center, normal, radial): ([f64; 3], [f64; 3], [f64; 3]),
    radius: f64,
) -> Vec<BrepEdgeUseModel> {
    let v0 = push_vertex(body, vec_add(center, vec_scale(radial, radius)));
    let e0 = push_arc(body, (v0, v0), (center, normal, radial), (radius, TAU));
    vec![edge_use(e0)]
}

fn sector_cap_uses(
    body: &mut BrepBodyModel,
    (c, n, axis, rad): ([f64; 3], [f64; 3], [f64; 3], [f64; 3]),
    (r, sweep): (f64, f64),
) -> Vec<BrepEdgeUseModel> {
    let (p_a, p_b, arc_ref) = sector_endpoints((c, n, axis, rad), (r, sweep));
    let (vc, va, vb) = (
        push_vertex(body, c),
        push_vertex(body, p_a),
        push_vertex(body, p_b),
    );
    let e0 = push_line(body, vc, va, c, p_a);
    let e1 = push_arc(body, (va, vb), (c, n, arc_ref), (r, sweep));
    let e2 = push_line(body, vb, vc, p_b, c);
    vec![edge_use(e0), edge_use(e1), edge_use(e2)]
}

fn sector_endpoints(
    (c, n, axis, rad): ([f64; 3], [f64; 3], [f64; 3], [f64; 3]),
    (r, sweep): (f64, f64),
) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let p_start = vec_add(c, vec_scale(rad, r));
    let end_dir = vec_add(
        vec_scale(rad, sweep.cos()),
        vec_scale(vec_cross(axis, rad), sweep.sin()),
    );
    let p_end = vec_add(c, vec_scale(end_dir, r));
    if vec_dot(n, axis) > 0.0 {
        (p_start, p_end, rad)
    } else {
        (p_end, p_start, end_dir)
    }
}

fn edge_use(edge: i32) -> BrepEdgeUseModel {
    BrepEdgeUseModel {
        edge,
        opposed: false,
        pcurve: None,
    }
}

fn push_planar_face(
    body: &mut BrepBodyModel,
    c: [f64; 3],
    n: [f64; 3],
    uses: Vec<BrepEdgeUseModel>,
) {
    let face_idx = body.faces.len() as i32;
    body.faces.push(planar_face_model(c, n, uses));
    if let Some(shell) = body.lumps.first_mut().and_then(|l| l.shells.first_mut()) {
        shell.faces.push(face_idx);
    }
}

fn planar_face_model(c: [f64; 3], n: [f64; 3], uses: Vec<BrepEdgeUseModel>) -> BrepFaceModel {
    let surface = BrepSurfaceModel {
        kind: "plane".to_string(),
        origin: Some(c.to_vec()),
        normal: Some(n.to_vec()),
        ..Default::default()
    };
    BrepFaceModel {
        surface,
        loops: vec![BrepLoopModel { uses }],
        ..Default::default()
    }
}

fn push_vertex(body: &mut BrepBodyModel, p: [f64; 3]) -> i32 {
    let idx = body.vertices.len() as i32;
    body.vertices.push(BrepVertexModel {
        associative_id: 0,
        position: p.to_vec(),
    });
    idx
}

fn push_line(body: &mut BrepBodyModel, v0: i32, v1: i32, a: [f64; 3], b: [f64; 3]) -> i32 {
    let idx = body.edges.len() as i32;
    let curve = BrepCurveModel {
        kind: "lineSegment".to_string(),
        points: Some(vec![a[0], a[1], a[2], b[0], b[1], b[2]]),
        ..Default::default()
    };
    body.edges.push(BrepEdgeModel {
        associative_id: 0,
        start_vertex: v0,
        end_vertex: v1,
        curve,
    });
    idx
}

fn push_arc(
    body: &mut BrepBodyModel,
    (v0, v1): (i32, i32),
    frame: ([f64; 3], [f64; 3], [f64; 3]),
    (radius, sweep_angle): (f64, f64),
) -> i32 {
    let idx = body.edges.len() as i32;
    let curve = arc_curve_model(frame, radius, sweep_angle);
    body.edges.push(BrepEdgeModel {
        associative_id: 0,
        start_vertex: v0,
        end_vertex: v1,
        curve,
    });
    idx
}

fn arc_curve_model(
    (c, n, rdir): ([f64; 3], [f64; 3], [f64; 3]),
    radius: f64,
    sweep_angle: f64,
) -> BrepCurveModel {
    BrepCurveModel {
        kind: "arc".to_string(),
        center: Some(c.to_vec()),
        normal: Some(n.to_vec()),
        ref_dir: Some(rdir.to_vec()),
        radius,
        start_angle: 0.0,
        sweep_angle,
        ..Default::default()
    }
}
