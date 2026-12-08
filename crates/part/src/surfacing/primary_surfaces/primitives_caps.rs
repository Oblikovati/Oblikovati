// SPDX-License-Identifier: GPL-2.0-only
//! Planar end-cap construction for cylindrical and conical NURBS primitives (S3, #4251).

use super::{vec_add, vec_cross, vec_scale};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel,
    BrepSurfaceModel, BrepVertexModel,
};
use std::f64::consts::TAU;

pub(super) fn append_planar_cap(
    body: &mut BrepBodyModel,
    center: [f64; 3],
    outward_normal: [f64; 3],
    revolve_axis: [f64; 3],
    radial_hat: [f64; 3],
    radius: f64,
    sweep_rad: f64,
) {
    let tang_hat = vec_cross(revolve_axis, radial_hat);
    let p_start = vec_add(center, vec_scale(radial_hat, radius));
    let full_circle = sweep_rad >= TAU - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;

    let face_idx = body.faces.len() as i32;
    let uses = if full_circle {
        let v0 = push_vertex(body, p_start);
        let e0 = push_arc(
            body,
            v0,
            v0,
            center,
            outward_normal,
            radial_hat,
            radius,
            TAU,
        );
        vec![BrepEdgeUseModel {
            edge: e0,
            opposed: false,
            pcurve: None,
        }]
    } else {
        let end_dir = vec_add(
            vec_scale(radial_hat, sweep_rad.cos()),
            vec_scale(tang_hat, sweep_rad.sin()),
        );
        let p_end = vec_add(center, vec_scale(end_dir, radius));
        let same_dir = outward_normal[0] * revolve_axis[0]
            + outward_normal[1] * revolve_axis[1]
            + outward_normal[2] * revolve_axis[2]
            > 0.0;
        let (p_a, p_b, arc_ref) = if same_dir {
            (p_start, p_end, radial_hat)
        } else {
            (p_end, p_start, end_dir)
        };
        let vc = push_vertex(body, center);
        let va = push_vertex(body, p_a);
        let vb = push_vertex(body, p_b);
        let e0 = push_line(body, vc, va, center, p_a);
        let e1 = push_arc(
            body,
            va,
            vb,
            center,
            outward_normal,
            arc_ref,
            radius,
            sweep_rad,
        );
        let e2 = push_line(body, vb, vc, p_b, center);
        vec![
            BrepEdgeUseModel {
                edge: e0,
                opposed: false,
                pcurve: None,
            },
            BrepEdgeUseModel {
                edge: e1,
                opposed: false,
                pcurve: None,
            },
            BrepEdgeUseModel {
                edge: e2,
                opposed: false,
                pcurve: None,
            },
        ]
    };

    body.faces.push(BrepFaceModel {
        surface: BrepSurfaceModel {
            kind: "plane".to_string(),
            origin: Some(center.to_vec()),
            normal: Some(outward_normal.to_vec()),
            ..Default::default()
        },
        loops: vec![BrepLoopModel { uses }],
        ..Default::default()
    });
    if let Some(lump) = body.lumps.first_mut()
        && let Some(shell) = lump.shells.first_mut()
    {
        shell.faces.push(face_idx);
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
    body.edges.push(BrepEdgeModel {
        associative_id: 0,
        start_vertex: v0,
        end_vertex: v1,
        curve: BrepCurveModel {
            kind: "lineSegment".to_string(),
            points: Some(vec![a[0], a[1], a[2], b[0], b[1], b[2]]),
            ..Default::default()
        },
    });
    idx
}

#[allow(clippy::too_many_arguments)]
fn push_arc(
    body: &mut BrepBodyModel,
    v0: i32,
    v1: i32,
    center: [f64; 3],
    normal: [f64; 3],
    ref_dir: [f64; 3],
    radius: f64,
    sweep_angle: f64,
) -> i32 {
    let idx = body.edges.len() as i32;
    body.edges.push(BrepEdgeModel {
        associative_id: 0,
        start_vertex: v0,
        end_vertex: v1,
        curve: BrepCurveModel {
            kind: "arc".to_string(),
            center: Some(center.to_vec()),
            normal: Some(normal.to_vec()),
            ref_dir: Some(ref_dir.to_vec()),
            radius,
            start_angle: 0.0,
            sweep_angle,
            ..Default::default()
        },
    });
    idx
}
