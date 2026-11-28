// SPDX-License-Identifier: GPL-2.0-only
//! Catmull-Clark rounded Freeform Box preview mesh, subdivision lines, and symmetry planes (#3918).
use oblikovati_model::{
    feature::freeform::{FreeformBoxDirection, FreeformBoxSpec},
    sketch::SketchPlane,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::BTreeMap;

/// Purple preview tint matching Freeform Box visual language.
pub(crate) const FREEFORM_PURPLE: [f32; 4] = [0.54, 0.34, 0.72, 0.88];
/// Dark-purple subdivision grid line tint on the rounded freeform surface.
pub(crate) const SUBDIVISION_LINE_COLOR: [f32; 4] = [0.22, 0.10, 0.36, 1.0];
/// Distinct teal/gold translucent symmetry plane indicator color.
pub(crate) const SYMMETRY_PLANE_COLOR: [f32; 4] = [0.16, 0.78, 0.62, 0.52];

/// Build triangles for a Freeform Box in either smooth (Catmull-Clark) or faceted (control-cage) view.
pub(crate) fn build_freeform_box_display_triangles(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    smooth: bool,
) -> Vec<ViewportTriangle> {
    if smooth {
        build_freeform_box_preview_triangles(plane, spec)
    } else {
        build_freeform_box_faceted_triangles(plane, spec)
    }
}

/// Build triangles for a faceted (un-subdivided control-cage) Freeform Box, its cage lines, and symmetry planes.
pub(crate) fn build_freeform_box_faceted_triangles(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
) -> Vec<ViewportTriangle> {
    let (cage_verts, cage_quads) = build_box_control_cage(spec);
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let world_verts: Vec<[f64; 3]> = cage_verts.iter().copied().map(to_world).collect();

    let mut triangles = Vec::with_capacity(cage_quads.len() * 6 + 12);
    for quad in &cage_quads {
        push_quad_triangles(&mut triangles, &world_verts, *quad, FREEFORM_PURPLE);
    }
    push_subdivision_grid_lines(&mut triangles, &cage_verts, &cage_quads, to_world);
    push_symmetry_planes(&mut triangles, spec, to_world);
    triangles
}

/// Build triangles for a rounded Catmull-Clark Freeform Box, its subdivision lines, and symmetry planes.
pub(crate) fn build_freeform_box_preview_triangles(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
) -> Vec<ViewportTriangle> {
    let (cage_verts, cage_quads) = build_box_control_cage(spec);
    let (v1, q1) = catmull_clark_step(&cage_verts, &cage_quads);
    let (v2, q2) = catmull_clark_step(&v1, &q1);

    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let world_verts: Vec<[f64; 3]> = v2.into_iter().map(to_world).collect();

    let mut triangles = Vec::with_capacity(q2.len() * 2 + cage_quads.len() * 16 + 12);
    for quad in &q2 {
        push_quad_triangles(&mut triangles, &world_verts, *quad, FREEFORM_PURPLE);
    }
    push_subdivision_grid_lines(&mut triangles, &v1, &q1, to_world);
    push_symmetry_planes(&mut triangles, spec, to_world);
    triangles
}

fn local_to_world(plane: &SketchPlane, center_cm: [f64; 2], local: [f64; 3]) -> [f64; 3] {
    let recipe = plane.recipe();
    let o = recipe.origin;
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    let lx = local[0] + center_cm[0];
    let ly = local[1] + center_cm[1];
    let lz = local[2];
    [
        o[0] + x[0] * lx + y[0] * ly + n[0] * lz,
        o[1] + x[1] * lx + y[1] * ly + n[1] * lz,
        o[2] + x[2] * lx + y[2] * ly + n[2] * lz,
    ]
}

fn build_box_control_cage(spec: &FreeformBoxSpec) -> (Vec<[f64; 3]>, Vec<[usize; 4]>) {
    let nx = spec.length_faces.clamp(1, 16) as usize;
    let ny = spec.width_faces.clamp(1, 16) as usize;
    let nz = spec.height_faces.clamp(1, 16) as usize;
    let hx = spec.length_cm * 0.5;
    let hy = spec.width_cm * 0.5;
    let (z0, z1) = match spec.direction {
        FreeformBoxDirection::OneSide => (0.0, spec.height_cm),
        FreeformBoxDirection::Symmetric => (-spec.height_cm * 0.5, spec.height_cm * 0.5),
    };

    let mut index_map: BTreeMap<(usize, usize, usize), usize> = BTreeMap::new();
    let mut verts = Vec::new();
    let mut vertex_id = |ix: usize, iy: usize, iz: usize| -> usize {
        if let Some(&id) = index_map.get(&(ix, iy, iz)) {
            return id;
        }
        let x = -hx + spec.length_cm * (ix as f64 / nx as f64);
        let y = -hy + spec.width_cm * (iy as f64 / ny as f64);
        let z = z0 + (z1 - z0) * (iz as f64 / nz as f64);
        let id = verts.len();
        verts.push([x, y, z]);
        index_map.insert((ix, iy, iz), id);
        id
    };

    let mut quads = Vec::new();
    // Top (iz = nz) and Bottom (iz = 0)
    for ix in 0..nx {
        for iy in 0..ny {
            quads.push([
                vertex_id(ix, iy, nz),
                vertex_id(ix + 1, iy, nz),
                vertex_id(ix + 1, iy + 1, nz),
                vertex_id(ix, iy + 1, nz),
            ]);
            quads.push([
                vertex_id(ix, iy, 0),
                vertex_id(ix, iy + 1, 0),
                vertex_id(ix + 1, iy + 1, 0),
                vertex_id(ix + 1, iy, 0),
            ]);
        }
    }
    // Front (iy = 0) and Back (iy = ny)
    for ix in 0..nx {
        for iz in 0..nz {
            quads.push([
                vertex_id(ix, 0, iz),
                vertex_id(ix + 1, 0, iz),
                vertex_id(ix + 1, 0, iz + 1),
                vertex_id(ix, 0, iz + 1),
            ]);
            quads.push([
                vertex_id(ix, ny, iz),
                vertex_id(ix, ny, iz + 1),
                vertex_id(ix + 1, ny, iz + 1),
                vertex_id(ix + 1, ny, iz),
            ]);
        }
    }
    // Left (ix = 0) and Right (ix = nx)
    for iy in 0..ny {
        for iz in 0..nz {
            quads.push([
                vertex_id(nx, iy, iz),
                vertex_id(nx, iy + 1, iz),
                vertex_id(nx, iy + 1, iz + 1),
                vertex_id(nx, iy, iz + 1),
            ]);
            quads.push([
                vertex_id(0, iy, iz),
                vertex_id(0, iy, iz + 1),
                vertex_id(0, iy + 1, iz + 1),
                vertex_id(0, iy + 1, iz),
            ]);
        }
    }
    (verts, quads)
}

fn catmull_clark_step(
    verts: &[[f64; 3]],
    quads: &[[usize; 4]],
) -> (Vec<[f64; 3]>, Vec<[usize; 4]>) {
    let mut face_pts = Vec::with_capacity(quads.len());
    let mut edge_faces: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    let mut vert_faces: Vec<Vec<usize>> = vec![Vec::new(); verts.len()];
    let mut vert_edges: Vec<Vec<(usize, usize)>> = vec![Vec::new(); verts.len()];

    for (fi, q) in quads.iter().enumerate() {
        let fp = scale3(
            add3(
                add3(verts[q[0]], verts[q[1]]),
                add3(verts[q[2]], verts[q[3]]),
            ),
            0.25,
        );
        face_pts.push(fp);
        for k in 0..4 {
            let a = q[k];
            let b = q[(k + 1) % 4];
            vert_faces[a].push(fi);
            let key = if a < b { (a, b) } else { (b, a) };
            let list = edge_faces.entry(key).or_default();
            if list.is_empty() {
                vert_edges[a].push(key);
                vert_edges[b].push(key);
            }
            list.push(fi);
        }
    }

    let mut new_verts = Vec::with_capacity(verts.len() + edge_faces.len() + quads.len());
    for (vi, &p) in verts.iter().enumerate() {
        let n = vert_faces[vi].len() as f64;
        if n < 1.0 {
            new_verts.push(p);
            continue;
        }
        let mut f_avg = [0.0; 3];
        for &fi in &vert_faces[vi] {
            f_avg = add3(f_avg, face_pts[fi]);
        }
        f_avg = scale3(f_avg, 1.0 / n);

        let mut r_avg = [0.0; 3];
        let e_count = vert_edges[vi].len().max(1) as f64;
        for &(a, b) in &vert_edges[vi] {
            r_avg = add3(r_avg, scale3(add3(verts[a], verts[b]), 0.5));
        }
        r_avg = scale3(r_avg, 1.0 / e_count);

        let updated = scale3(
            add3(
                add3(f_avg, scale3(r_avg, 2.0)),
                scale3(p, (n - 3.0).max(0.0)),
            ),
            1.0 / n,
        );
        new_verts.push(updated);
    }

    let mut edge_pt_idx: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (&(a, b), faces) in &edge_faces {
        let mut sum = add3(verts[a], verts[b]);
        let mut count = 2.0;
        for &fi in faces {
            sum = add3(sum, face_pts[fi]);
            count += 1.0;
        }
        let idx = new_verts.len();
        new_verts.push(scale3(sum, 1.0 / count));
        edge_pt_idx.insert((a, b), idx);
    }

    let face_base = new_verts.len();
    new_verts.extend(face_pts);

    let mut new_quads = Vec::with_capacity(quads.len() * 4);
    for (fi, q) in quads.iter().enumerate() {
        let fp = face_base + fi;
        let e = [
            edge_pt_idx[&ordered(q[0], q[1])],
            edge_pt_idx[&ordered(q[1], q[2])],
            edge_pt_idx[&ordered(q[2], q[3])],
            edge_pt_idx[&ordered(q[3], q[0])],
        ];
        new_quads.push([q[0], e[0], fp, e[3]]);
        new_quads.push([q[1], e[1], fp, e[0]]);
        new_quads.push([q[2], e[2], fp, e[1]]);
        new_quads.push([q[3], e[3], fp, e[2]]);
    }
    (new_verts, new_quads)
}

fn push_subdivision_grid_lines<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    verts: &[[f64; 3]],
    quads: &[[usize; 4]],
    to_world: F,
) {
    let mut seen = BTreeMap::<(usize, usize), ()>::new();
    let half_w = 0.025;
    for q in quads {
        for k in 0..4 {
            let key = ordered(q[k], q[(k + 1) % 4]);
            if seen.insert(key, ()).is_some() {
                continue;
            }
            let a = to_world(verts[key.0]);
            let b = to_world(verts[key.1]);
            push_ribbon_segment(out, a, b, half_w, SUBDIVISION_LINE_COLOR);
        }
    }
}

fn push_symmetry_planes<F: Fn([f64; 3]) -> [f64; 3]>(
    out: &mut Vec<ViewportTriangle>,
    spec: &FreeformBoxSpec,
    to_world: F,
) {
    let hx = spec.length_cm * 0.65;
    let hy = spec.width_cm * 0.65;
    let (z0, z1) = match spec.direction {
        FreeformBoxDirection::OneSide => (-spec.height_cm * 0.15, spec.height_cm * 1.15),
        FreeformBoxDirection::Symmetric => (-spec.height_cm * 0.65, spec.height_cm * 0.65),
    };
    let z_mid = (z0 + z1) * 0.5;
    if spec.symmetry_length {
        push_world_quad(
            out,
            [
                to_world([0.0, -hy, z0]),
                to_world([0.0, hy, z0]),
                to_world([0.0, hy, z1]),
                to_world([0.0, -hy, z1]),
            ],
            SYMMETRY_PLANE_COLOR,
        );
    }
    if spec.symmetry_width {
        push_world_quad(
            out,
            [
                to_world([-hx, 0.0, z0]),
                to_world([hx, 0.0, z0]),
                to_world([hx, 0.0, z1]),
                to_world([-hx, 0.0, z1]),
            ],
            SYMMETRY_PLANE_COLOR,
        );
    }
    if spec.symmetry_height {
        push_world_quad(
            out,
            [
                to_world([-hx, -hy, z_mid]),
                to_world([hx, -hy, z_mid]),
                to_world([hx, hy, z_mid]),
                to_world([-hx, hy, z_mid]),
            ],
            SYMMETRY_PLANE_COLOR,
        );
    }
}

fn push_quad_triangles(
    out: &mut Vec<ViewportTriangle>,
    verts: &[[f64; 3]],
    q: [usize; 4],
    color: [f32; 4],
) {
    push_world_quad(
        out,
        [verts[q[0]], verts[q[1]], verts[q[2]], verts[q[3]]],
        color,
    );
}

fn push_world_quad(out: &mut Vec<ViewportTriangle>, pts: [[f64; 3]; 4], color: [f32; 4]) {
    let p = pts.map(|v| [v[0] as f32, v[1] as f32, v[2] as f32]);
    out.push(ViewportTriangle {
        positions: [p[0], p[1], p[2]],
        normals: None,
        color,
        face_index: None,
    });
    out.push(ViewportTriangle {
        positions: [p[0], p[2], p[3]],
        normals: None,
        color,
        face_index: None,
    });
}

fn push_ribbon_segment(
    out: &mut Vec<ViewportTriangle>,
    a: [f64; 3],
    b: [f64; 3],
    half_w: f64,
    color: [f32; 4],
) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let up = if d[2].abs() < 0.9 * (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9) {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let side = normalize3(cross3(d, up));
    let off = scale3(side, half_w);
    push_world_quad(
        out,
        [add3(a, off), add3(b, off), sub3(b, off), sub3(a, off)],
        color,
    );
}

fn ordered(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(a: [f64; 3]) -> [f64; 3] {
    let len = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if len <= 1e-12 {
        [1.0, 0.0, 0.0]
    } else {
        scale3(a, 1.0 / len)
    }
}

pub(crate) fn intersect_ray_with_plane(
    line: [[f64; 3]; 2],
    plane: &SketchPlane,
) -> Option<[f64; 2]> {
    let p0 = line[0];
    let dir = sub3(line[1], line[0]);
    let n = plane.normal();
    let denom = dir[0] * n[0] + dir[1] * n[1] + dir[2] * n[2];
    if denom.abs() <= 1.0e-9 {
        return None;
    }
    let recipe = plane.recipe();
    let o = recipe.origin;
    let t = ((o[0] - p0[0]) * n[0] + (o[1] - p0[1]) * n[1] + (o[2] - p0[2]) * n[2]) / denom;
    let hit = add3(p0, scale3(dir, t));
    let rel = sub3(hit, o);
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let u = rel[0] * x[0] + rel[1] * x[1] + rel[2] * x[2];
    let v = rel[0] * y[0] + rel[1] * y[1] + rel[2] * y[2];
    (u.is_finite() && v.is_finite()).then_some([u, v])
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::work_plane::{WorkPlaneOrigin, WorkPlaneReference};

    fn default_spec() -> FreeformBoxSpec {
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
    fn smooth_and_faceted_meshes_distinguish_subdivided_and_control_cage_geometry() {
        let plane = SketchPlane::xy();
        let spec = default_spec();
        let smooth = build_freeform_box_display_triangles(&plane, &spec, true);
        let faceted = build_freeform_box_display_triangles(&plane, &spec, false);

        let smooth_surface: Vec<_> = smooth
            .iter()
            .filter(|t| t.color == FREEFORM_PURPLE)
            .collect();
        let faceted_surface: Vec<_> = faceted
            .iter()
            .filter(|t| t.color == FREEFORM_PURPLE)
            .collect();
        // 2x2x2 cage: 24 quads = 48 faceted tris; 2x Catmull-Clark: 384 quads = 768 smooth tris.
        assert_eq!(faceted_surface.len(), 48);
        assert_eq!(smooth_surface.len(), 768);

        let max_corner_radius = |tris: &[&ViewportTriangle]| {
            tris.iter()
                .flat_map(|t| {
                    t.positions.iter().map(|p| {
                        let dx = p[0];
                        let dy = p[1];
                        let dz = p[2] - 1.25;
                        (dx * dx + dy * dy + dz * dz).sqrt()
                    })
                })
                .fold(0.0_f32, f32::max)
        };
        let box_corner_r = (3.75_f32.powi(2) + 2.5_f32.powi(2) + 1.25_f32.powi(2)).sqrt();
        // Faceted cage reaches exact sharp box corners; Catmull-Clark rounds corners inward.
        assert!((max_corner_radius(&faceted_surface) - box_corner_r).abs() < 1e-4);
        assert!(max_corner_radius(&smooth_surface) < box_corner_r - 0.25);
    }
}
