// SPDX-License-Identifier: GPL-2.0-only
//! Catmull-Clark Freeform Torus preview mesh, subdivision lines, and blue symmetry planes (#3918).
use super::mesh::{
    FREEFORM_PURPLE, SUBDIVISION_LINE_COLOR, catmull_clark_step, local_to_world,
    push_quad_triangles, push_subdivision_grid_lines, push_world_quad,
};
use oblikovati_model::{feature::freeform::FreeformTorusSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;
use std::f64::consts::TAU;

/// Translucent blue symmetry plane indicator color matching Freeform Torus visual language.
pub(crate) const TORUS_SYMMETRY_BLUE: [f32; 4] = [0.18, 0.48, 0.94, 0.52];

/// Build triangles for a Catmull-Clark Freeform Torus, its subdivision lines, and symmetry planes.
pub(crate) fn build_freeform_torus_preview_triangles(
    plane: &SketchPlane,
    spec: &FreeformTorusSpec,
) -> Vec<ViewportTriangle> {
    let (cage_verts, cage_quads) = build_torus_control_cage(spec);
    let (v1, q1) = catmull_clark_step(&cage_verts, &cage_quads);
    let (v2, q2) = catmull_clark_step(&v1, &q1);

    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let world_verts: Vec<[f64; 3]> = v2.into_iter().map(to_world).collect();

    let mut triangles = Vec::with_capacity(q2.len() * 2 + q1.len() * 8 + 12);
    for quad in &q2 {
        push_quad_triangles(&mut triangles, &world_verts, *quad, FREEFORM_PURPLE);
    }
    push_subdivision_grid_lines(
        &mut triangles,
        &v1,
        &q1,
        0.025,
        SUBDIVISION_LINE_COLOR,
        to_world,
    );
    push_torus_symmetry_planes(&mut triangles, spec, to_world);
    triangles
}

fn build_torus_control_cage(spec: &FreeformTorusSpec) -> (Vec<[f64; 3]>, Vec<[usize; 4]>) {
    let nu = spec.radius_faces.clamp(3, 32) as usize;
    let nv = spec.ring_faces.clamp(3, 32) as usize;
    let mut verts = Vec::with_capacity(nu * nv);
    for iu in 0..nu {
        let u = TAU * (iu as f64 / nu as f64);
        let (sin_u, cos_u) = u.sin_cos();
        for iv in 0..nv {
            let v = TAU * (iv as f64 / nv as f64);
            let (sin_v, cos_v) = v.sin_cos();
            let r_eff = spec.radius_cm + spec.ring_cm * cos_v;
            verts.push([r_eff * cos_u, r_eff * sin_u, spec.ring_cm * sin_v]);
        }
    }
    let idx = |iu: usize, iv: usize| (iu % nu) * nv + (iv % nv);
    let mut quads = Vec::with_capacity(nu * nv);
    for iu in 0..nu {
        for iv in 0..nv {
            quads.push([
                idx(iu, iv),
                idx(iu + 1, iv),
                idx(iu + 1, iv + 1),
                idx(iu, iv + 1),
            ]);
        }
    }
    (verts, quads)
}

fn push_torus_symmetry_planes<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    spec: &FreeformTorusSpec,
    to_world: F,
) {
    let outer = (spec.radius_cm + spec.ring_cm) * 1.2;
    let hz = spec.ring_cm * 1.4;
    if spec.symmetry_x {
        push_world_quad(
            out,
            [
                to_world([0.0, -outer, -hz]),
                to_world([0.0, outer, -hz]),
                to_world([0.0, outer, hz]),
                to_world([0.0, -outer, hz]),
            ],
            TORUS_SYMMETRY_BLUE,
        );
    }
    if spec.symmetry_y {
        push_world_quad(
            out,
            [
                to_world([-outer, 0.0, -hz]),
                to_world([outer, 0.0, -hz]),
                to_world([outer, 0.0, hz]),
                to_world([-outer, 0.0, hz]),
            ],
            TORUS_SYMMETRY_BLUE,
        );
    }
    if spec.symmetry_z {
        push_world_quad(
            out,
            [
                to_world([-outer, -outer, 0.0]),
                to_world([outer, -outer, 0.0]),
                to_world([outer, outer, 0.0]),
                to_world([-outer, outer, 0.0]),
            ],
            TORUS_SYMMETRY_BLUE,
        );
    }
}
