// SPDX-License-Identifier: GPL-2.0-only
//! Spherical Catmull-Clark Freeform Quadball preview mesh, grid lines, blue symmetry planes, and highlighted symmetry edges (#3918).
use super::mesh::{
    FREEFORM_PURPLE, SUBDIVISION_LINE_COLOR, catmull_clark_step, local_to_world, normalize3,
    ordered, push_quad_triangles, push_ribbon_segment, push_world_quad, scale3,
};
use oblikovati_model::{feature::freeform::FreeformQuadballSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// Translucent blue guide plane tint for Quadball X/Y/Z symmetry planes.
pub(crate) const QUADBALL_SYMMETRY_PLANE_BLUE: [f32; 4] = [0.20, 0.52, 0.96, 0.45];
/// Highlighted bright-blue symmetry edge tint on the Quadball surface.
pub(crate) const QUADBALL_SYMMETRY_EDGE_BLUE: [f32; 4] = [0.12, 0.72, 1.0, 1.0];

/// Build triangles for a spherical Freeform Quadball, its curved quad grid, blue symmetry planes, and symmetry edges.
pub(crate) fn build_freeform_quadball_preview_triangles(
    plane: &SketchPlane,
    spec: &FreeformQuadballSpec,
) -> Vec<ViewportTriangle> {
    let radius = spec.radius_cm.max(1.0e-4);
    let (cage_verts, cage_quads) = build_quadball_control_cage(spec.faces, radius);
    let (v1_raw, q1) = catmull_clark_step(&cage_verts, &cage_quads);
    let v1 = project_to_sphere(v1_raw, radius);
    let (v2_raw, q2) = catmull_clark_step(&v1, &q1);
    let v2 = project_to_sphere(v2_raw, radius);

    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let world_verts: Vec<[f64; 3]> = v2.into_iter().map(to_world).collect();

    let mut triangles = Vec::with_capacity(q2.len() * 2 + cage_quads.len() * 16 + 256);
    for quad in &q2 {
        push_quad_triangles(&mut triangles, &world_verts, *quad, FREEFORM_PURPLE);
    }
    push_quadball_grid_lines(&mut triangles, &cage_verts, &cage_quads, radius, to_world);
    push_quadball_symmetry(&mut triangles, spec, radius, to_world);
    triangles
}

fn build_quadball_control_cage(faces: u32, radius: f64) -> (Vec<[f64; 3]>, Vec<[usize; 4]>) {
    let n = faces.clamp(1, 16) as usize;
    let mut index_map: BTreeMap<(usize, usize, usize), usize> = BTreeMap::new();
    let mut verts = Vec::new();
    let mut vertex_id = |ix: usize, iy: usize, iz: usize| -> usize {
        if let Some(&id) = index_map.get(&(ix, iy, iz)) {
            return id;
        }
        let x = -1.0 + 2.0 * (ix as f64 / n as f64);
        let y = -1.0 + 2.0 * (iy as f64 / n as f64);
        let z = -1.0 + 2.0 * (iz as f64 / n as f64);
        let id = verts.len();
        verts.push(scale3(normalize3([x, y, z]), radius));
        index_map.insert((ix, iy, iz), id);
        id
    };

    let mut quads = Vec::with_capacity(6 * n * n);
    for i in 0..n {
        for j in 0..n {
            // +Z and -Z faces
            quads.push([
                vertex_id(i, j, n),
                vertex_id(i + 1, j, n),
                vertex_id(i + 1, j + 1, n),
                vertex_id(i, j + 1, n),
            ]);
            quads.push([
                vertex_id(i, j, 0),
                vertex_id(i, j + 1, 0),
                vertex_id(i + 1, j + 1, 0),
                vertex_id(i + 1, j, 0),
            ]);
            // -Y and +Y faces
            quads.push([
                vertex_id(i, 0, j),
                vertex_id(i + 1, 0, j),
                vertex_id(i + 1, 0, j + 1),
                vertex_id(i, 0, j + 1),
            ]);
            quads.push([
                vertex_id(i, n, j),
                vertex_id(i, n, j + 1),
                vertex_id(i + 1, n, j + 1),
                vertex_id(i + 1, n, j),
            ]);
            // +X and -X faces
            quads.push([
                vertex_id(n, i, j),
                vertex_id(n, i + 1, j),
                vertex_id(n, i + 1, j + 1),
                vertex_id(n, i, j + 1),
            ]);
            quads.push([
                vertex_id(0, i, j),
                vertex_id(0, i, j + 1),
                vertex_id(0, i + 1, j + 1),
                vertex_id(0, i + 1, j),
            ]);
        }
    }
    (verts, quads)
}

fn project_to_sphere(verts: Vec<[f64; 3]>, radius: f64) -> Vec<[f64; 3]> {
    verts
        .into_iter()
        .map(|p| scale3(normalize3(p), radius))
        .collect()
}

fn push_quadball_grid_lines<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    verts: &[[f64; 3]],
    quads: &[[usize; 4]],
    radius: f64,
    to_world: F,
) {
    let mut seen = BTreeMap::<(usize, usize), ()>::new();
    let grid_r = radius * 1.004;
    let half_w = (radius * 0.008).clamp(0.015, 0.05);
    let segments = 4usize;
    for q in quads {
        for k in 0..4 {
            let key = ordered(q[k], q[(k + 1) % 4]);
            if seen.insert(key, ()).is_some() {
                continue;
            }
            let va = verts[key.0];
            let vb = verts[key.1];
            for s in 0..segments {
                let t0 = s as f64 / segments as f64;
                let t1 = (s + 1) as f64 / segments as f64;
                let p0 = to_world(lerp_on_sphere(va, vb, t0, grid_r));
                let p1 = to_world(lerp_on_sphere(va, vb, t1, grid_r));
                push_ribbon_segment(out, p0, p1, half_w, SUBDIVISION_LINE_COLOR);
            }
        }
    }
}

fn push_quadball_symmetry<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    spec: &FreeformQuadballSpec,
    radius: f64,
    to_world: F,
) {
    let ext = radius * 1.35;
    let ring_r = radius * 1.009;
    let edge_w = (radius * 0.016).clamp(0.025, 0.08);
    if spec.symmetry_x {
        push_world_quad(
            out,
            [
                to_world([0.0, -ext, -ext]),
                to_world([0.0, ext, -ext]),
                to_world([0.0, ext, ext]),
                to_world([0.0, -ext, ext]),
            ],
            QUADBALL_SYMMETRY_PLANE_BLUE,
        );
        push_great_circle(out, ring_r, edge_w, |a| {
            to_world([0.0, a.cos() * ring_r, a.sin() * ring_r])
        });
    }
    if spec.symmetry_y {
        push_world_quad(
            out,
            [
                to_world([-ext, 0.0, -ext]),
                to_world([ext, 0.0, -ext]),
                to_world([ext, 0.0, ext]),
                to_world([-ext, 0.0, ext]),
            ],
            QUADBALL_SYMMETRY_PLANE_BLUE,
        );
        push_great_circle(out, ring_r, edge_w, |a| {
            to_world([a.cos() * ring_r, 0.0, a.sin() * ring_r])
        });
    }
    if spec.symmetry_z {
        push_world_quad(
            out,
            [
                to_world([-ext, -ext, 0.0]),
                to_world([ext, -ext, 0.0]),
                to_world([ext, ext, 0.0]),
                to_world([-ext, ext, 0.0]),
            ],
            QUADBALL_SYMMETRY_PLANE_BLUE,
        );
        push_great_circle(out, ring_r, edge_w, |a| {
            to_world([a.cos() * ring_r, a.sin() * ring_r, 0.0])
        });
    }
}

fn push_great_circle<F: Fn(f64) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    _radius: f64,
    half_w: f64,
    point_at: F,
) {
    const STEPS: usize = 32;
    for i in 0..STEPS {
        let a0 = TAU * (i as f64 / STEPS as f64);
        let a1 = TAU * ((i + 1) as f64 / STEPS as f64);
        push_ribbon_segment(
            out,
            point_at(a0),
            point_at(a1),
            half_w,
            QUADBALL_SYMMETRY_EDGE_BLUE,
        );
    }
}

fn lerp_on_sphere(a: [f64; 3], b: [f64; 3], t: f64, radius: f64) -> [f64; 3] {
    let p = [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ];
    scale3(normalize3(p), radius)
}
