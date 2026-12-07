// SPDX-License-Identifier: GPL-2.0-only
//! Nonuniform/uniform control-cage knot spacing, body picking, and highlight rendering for Freeform Make Uniform (#3918).
use super::mesh::{
    FREEFORM_PURPLE, FREEFORM_PURPLE_TRANSLUCENT, SUBDIVISION_LINE_COLOR,
    TRANSLUCENT_MESH_LINE_COLOR, catmull_clark_step, local_to_world, push_quad_triangles,
    push_subdivision_grid_lines,
};
use oblikovati_model::{
    feature::freeform::{FreeformBoxDirection, FreeformBoxSpec},
    sketch::SketchPlane,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::BTreeMap;

/// Bright teal highlight color when a freeform body is selected in Make Uniform (#3918).
pub(crate) const MAKE_UNIFORM_HIGHLIGHT_COLOR: [f32; 4] = [0.18, 0.83, 0.75, 1.0];

/// Normalized `[0.0, 1.0]` control-mesh knot vectors along a box primitive's local X, Y, Z axes.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::owner) struct FreeformBoxKnots {
    pub(super) u: Vec<f64>,
    pub(super) v: Vec<f64>,
    pub(super) w: Vec<f64>,
}

impl FreeformBoxKnots {
    /// Construct uniformly spaced knots matching a `FreeformBoxSpec`'s face counts.
    pub(crate) fn uniform_from_spec(spec: &FreeformBoxSpec) -> Self {
        Self {
            u: uniform_knots(spec.length_faces.clamp(1, 16) as usize),
            v: uniform_knots(spec.width_faces.clamp(1, 16) as usize),
            w: uniform_knots(spec.height_faces.clamp(1, 16) as usize),
        }
    }

    /// Insert a nonuniform edge loop along the vertical (W) axis at normalized `location` in `(0, 1)`.
    #[cfg(any(test, feature = "test-support"))]
    #[cfg(any(test, all(feature = "test-support", target_os = "linux")))]
    pub(crate) fn insert_edge_location(&mut self, location: f64) {
        let clamped = location.clamp(0.05, 0.95);
        if self.w.iter().any(|&k| (k - clamped).abs() < 1e-4) {
            return;
        }
        self.w.push(clamped);
        self.w.sort_by(f64::total_cmp);
    }

    /// Redistribute all axes to strictly uniform intervals while preserving each axis's span count.
    /// Returns `true` if any knot moved.
    pub(crate) fn make_uniform(&mut self) -> bool {
        let mut changed = false;
        for axis in [&mut self.u, &mut self.v, &mut self.w] {
            let spans = axis.len().saturating_sub(1).max(1);
            let target = uniform_knots(spans);
            let moved = axis.len() != target.len()
                || axis
                    .iter()
                    .zip(target.iter())
                    .any(|(a, b)| (a - b).abs() > 1e-9);
            if moved {
                *axis = target;
                changed = true;
            }
        }
        changed
    }
}

fn uniform_knots(spans: usize) -> Vec<f64> {
    let n = spans.max(1);
    (0..=n).map(|i| i as f64 / n as f64).collect()
}

/// Build a box control cage using arbitrary monotonic `[0, 1]` knots on each axis.
pub(crate) fn build_box_control_cage_with_knots(
    spec: &FreeformBoxSpec,
    knots: &FreeformBoxKnots,
) -> (Vec<[f64; 3]>, Vec<[usize; 4]>) {
    let nx = knots.u.len().saturating_sub(1).max(1);
    let ny = knots.v.len().saturating_sub(1).max(1);
    let nz = knots.w.len().saturating_sub(1).max(1);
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
        let x = -hx + spec.length_cm * knots.u[ix];
        let y = -hy + spec.width_cm * knots.v[iy];
        let z = z0 + (z1 - z0) * knots.w[iz];
        let id = verts.len();
        verts.push([x, y, z]);
        index_map.insert((ix, iy, iz), id);
        id
    };

    let mut quads = Vec::new();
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

/// Build smooth or faceted display triangles for a Freeform Box with explicit knot spacing.
pub(crate) fn build_freeform_box_knots_display_triangles(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    knots: &FreeformBoxKnots,
    smooth: bool,
    translucent: bool,
) -> Vec<ViewportTriangle> {
    let (cage_verts, cage_quads) = build_box_control_cage_with_knots(spec, knots);
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let surface_color = if translucent {
        FREEFORM_PURPLE_TRANSLUCENT
    } else {
        FREEFORM_PURPLE
    };
    if !smooth {
        let world_verts: Vec<[f64; 3]> = cage_verts.iter().copied().map(to_world).collect();
        let mut tris = Vec::with_capacity(cage_quads.len() * 6);
        for quad in &cage_quads {
            push_quad_triangles(&mut tris, &world_verts, *quad, surface_color);
        }
        push_subdivision_grid_lines(
            &mut tris,
            &cage_verts,
            &cage_quads,
            0.025,
            SUBDIVISION_LINE_COLOR,
            to_world,
        );
        return tris;
    }

    let (v1, q1) = catmull_clark_step(&cage_verts, &cage_quads);
    let (v2, q2) = catmull_clark_step(&v1, &q1);
    let world_verts: Vec<[f64; 3]> = v2.iter().copied().map(to_world).collect();
    let mut tris = Vec::with_capacity(q2.len() * 2 + cage_quads.len() * 16);
    for quad in &q2 {
        push_quad_triangles(&mut tris, &world_verts, *quad, surface_color);
    }
    push_subdivision_grid_lines(&mut tris, &v1, &q1, 0.025, SUBDIVISION_LINE_COLOR, to_world);
    if translucent {
        push_subdivision_grid_lines(
            &mut tris,
            &v2,
            &q2,
            0.015,
            TRANSLUCENT_MESH_LINE_COLOR,
            to_world,
        );
    }
    tris
}

/// Highlight all control-cage edges of a selected freeform body in bright teal.
pub(crate) fn push_body_highlight_triangles(
    out: &mut Vec<ViewportTriangle>,
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    knots: &FreeformBoxKnots,
) {
    let (verts, quads) = build_box_control_cage_with_knots(spec, knots);
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    push_subdivision_grid_lines(
        out,
        &verts,
        &quads,
        0.045,
        MAKE_UNIFORM_HIGHLIGHT_COLOR,
        to_world,
    );
}

/// Ray-box intersection test in the Freeform Box primitive's local coordinate frame.
pub(crate) fn pick_box_body(
    line: [[f64; 3]; 2],
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
) -> bool {
    let p0 = world_to_local(plane, spec.center_cm, line[0]);
    let p1 = world_to_local(plane, spec.center_cm, line[1]);
    let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let hx = spec.length_cm * 0.5;
    let hy = spec.width_cm * 0.5;
    let (z0, z1) = match spec.direction {
        FreeformBoxDirection::OneSide => (0.0, spec.height_cm),
        FreeformBoxDirection::Symmetric => (-spec.height_cm * 0.5, spec.height_cm * 0.5),
    };
    let min = [-hx, -hy, z0];
    let max = [hx, hy, z1];
    let mut t_min = f64::NEG_INFINITY;
    let mut t_max = f64::INFINITY;
    for axis in 0..3 {
        if d[axis].abs() < 1e-12 {
            if p0[axis] < min[axis] || p0[axis] > max[axis] {
                return false;
            }
        } else {
            let inv = 1.0 / d[axis];
            let mut t1 = (min[axis] - p0[axis]) * inv;
            let mut t2 = (max[axis] - p0[axis]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            t_min = t_min.max(t1);
            t_max = t_max.min(t2);
            if t_min > t_max {
                return false;
            }
        }
    }
    true
}

fn world_to_local(plane: &SketchPlane, center_cm: [f64; 2], world: [f64; 3]) -> [f64; 3] {
    let recipe = plane.recipe();
    let o = recipe.origin;
    let x = recipe.x_axis;
    let y = recipe.y_axis;
    let n = plane.normal();
    let rel = [world[0] - o[0], world[1] - o[1], world[2] - o[2]];
    let lx = rel[0] * x[0] + rel[1] * x[1] + rel[2] * x[2] - center_cm[0];
    let ly = rel[0] * y[0] + rel[1] * y[1] + rel[2] * y[2] - center_cm[1];
    let lz = rel[0] * n[0] + rel[1] * n[1] + rel[2] * n[2];
    [lx, ly, lz]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_edge_and_make_uniform_change_control_mesh_knots_and_triangles() {
        let spec = FreeformBoxSpec::default();
        let plane = SketchPlane::xy();
        let mut knots = FreeformBoxKnots::uniform_from_spec(&spec);
        assert_eq!(knots.w, vec![0.0, 0.5, 1.0]);

        knots.insert_edge_location(0.3);
        assert_eq!(knots.w, vec![0.0, 0.3, 0.5, 1.0]);
        let before = build_freeform_box_knots_display_triangles(&plane, &spec, &knots, true, false);

        assert!(knots.make_uniform());
        assert_eq!(knots.w.len(), 4);
        assert!((knots.w[1] - (1.0 / 3.0)).abs() < 1e-9);
        assert!((knots.w[2] - (2.0 / 3.0)).abs() < 1e-9);
        assert!(!knots.make_uniform(), "second uniformize is a no-op");

        let after = build_freeform_box_knots_display_triangles(&plane, &spec, &knots, true, false);
        assert_eq!(before.len(), after.len());
        let moved = before.iter().zip(after.iter()).any(|(a, b)| {
            (0..3).any(|vi| {
                (0..3).any(|axis| (a.positions[vi][axis] - b.positions[vi][axis]).abs() > 1e-3)
            })
        });
        assert!(
            moved,
            "expected Make Uniform to visibly move control mesh vertices"
        );
    }

    #[test]
    fn ray_picking_hits_box_body_and_highlight_emits_teal_ribbons() {
        let spec = FreeformBoxSpec::default();
        let plane = SketchPlane::xy();
        assert!(pick_box_body(
            [[0.0, 0.0, 10.0], [0.0, 0.0, -10.0]],
            &plane,
            &spec
        ));
        assert!(!pick_box_body(
            [[25.0, 25.0, 10.0], [25.0, 25.0, -10.0]],
            &plane,
            &spec
        ));

        let knots = FreeformBoxKnots::uniform_from_spec(&spec);
        let mut out = Vec::new();
        push_body_highlight_triangles(&mut out, &plane, &spec, &knots);
        assert!(!out.is_empty());
        assert_eq!(out[0].color, MAKE_UNIFORM_HIGHLIGHT_COLOR);
    }
}
