// SPDX-License-Identifier: GPL-2.0-only
//! Freeform control-cage vertex extraction, ray picking, weld preview/deformed mesh, and markers (#3918).
use super::super::mesh::{
    FREEFORM_PURPLE, FREEFORM_PURPLE_TRANSLUCENT, SUBDIVISION_LINE_COLOR,
    TRANSLUCENT_MESH_LINE_COLOR, build_box_control_cage, catmull_clark_step, local_to_world,
    push_quad_triangles, push_ribbon_segment, push_subdivision_grid_lines,
};
use oblikovati_gui::GuiFreeformWeldMode;
use oblikovati_model::{feature::freeform::FreeformBoxSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;
use std::collections::BTreeMap;

/// Bright teal marker for selected freeform vertices during Weld Vertices (#3918).
pub(crate) const WELD_VERTEX_SELECTED_COLOR: [f32; 4] = [0.14, 0.86, 0.76, 1.0];
/// Warm amber marker for the converged weld target / preview line (#3918).
pub(crate) const WELD_TARGET_MARKER_COLOR: [f32; 4] = [0.96, 0.64, 0.16, 1.0];

/// Stable topology key for a control-cage vertex: `(primitive_index, vertex_index)`.
pub(crate) type FreeformVertexId = (usize, usize);

/// World and local coordinates for one control-cage vertex.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FreeformVertexSample {
    pub(crate) id: FreeformVertexId,
    pub(crate) local: [f64; 3],
    pub(crate) world: [f64; 3],
}

/// Extract control-cage vertices for a Freeform Box primitive, applying any committed overrides.
pub(crate) fn extract_box_control_vertices(
    primitive_index: usize,
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    overrides: &BTreeMap<FreeformVertexId, [f64; 3]>,
) -> Vec<FreeformVertexSample> {
    let (verts, _) = build_box_control_cage(spec);
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    verts
        .into_iter()
        .enumerate()
        .map(|(vi, base)| {
            let id = (primitive_index, vi);
            let local = overrides.get(&id).copied().unwrap_or(base);
            FreeformVertexSample {
                id,
                local,
                world: to_world(local),
            }
        })
        .collect()
}

/// Find the closest vertex to a 3D picking ray (`[origin, direction]`) within `max_dist`,
/// preferring the vertex nearest the camera when multiple vertices lie on the same ray.
pub(crate) fn pick_nearest_vertex(
    line: [[f64; 3]; 2],
    vertices: &[FreeformVertexSample],
    max_dist: f64,
) -> Option<FreeformVertexId> {
    let mut best: Option<(f64, f64, FreeformVertexId)> = None;
    for v in vertices {
        let (dist, depth) = ray_to_point_distance_and_depth(line, v.world);
        if dist <= max_dist {
            let better = best.is_none_or(|(b_dist, b_depth, _)| {
                dist + 1e-4 < b_dist || ((dist - b_dist).abs() <= 1e-4 && depth < b_depth)
            });
            if better {
                best = Some((dist, depth, v.id));
            }
        }
    }
    best.map(|(_, _, id)| id)
}

/// Compute local-space vertex position overrides for the active weld mode and selected vertices.
pub(crate) fn compute_weld_overrides(
    mode: GuiFreeformWeldMode,
    tolerance_cm: f64,
    vertices: &[FreeformVertexSample],
    selected: &[FreeformVertexId],
) -> BTreeMap<FreeformVertexId, [f64; 3]> {
    let mut out = BTreeMap::new();
    if selected.len() < 2 {
        return out;
    }
    let by_id: BTreeMap<FreeformVertexId, [f64; 3]> =
        vertices.iter().map(|v| (v.id, v.local)).collect();
    match mode {
        GuiFreeformWeldMode::VertexToVertex => {
            let (a, b) = (selected[0], selected[1]);
            if a.0 == b.0
                && let Some(&pb) = by_id.get(&b)
            {
                out.insert(a, pb);
            }
        }
        GuiFreeformWeldMode::VertexToMidpoint => {
            let (a, b) = (selected[0], selected[1]);
            if a.0 == b.0
                && let (Some(&pa), Some(&pb)) = (by_id.get(&a), by_id.get(&b))
            {
                let mid = midpoint(pa, pb);
                out.insert(a, mid);
                out.insert(b, mid);
            }
        }
        GuiFreeformWeldMode::WeldToTolerance => {
            for i in 0..selected.len() {
                for j in (i + 1)..selected.len() {
                    let (a, b) = (selected[i], selected[j]);
                    if a.0 == b.0
                        && let (Some(&pa), Some(&pb)) = (by_id.get(&a), by_id.get(&b))
                        && distance(pa, pb) <= tolerance_cm
                    {
                        let mid = midpoint(pa, pb);
                        out.insert(a, mid);
                        out.insert(b, mid);
                    }
                }
            }
        }
    }
    out
}

/// Build display triangles for a Freeform Box with vertex position overrides applied.
pub(crate) fn build_freeform_box_welded_display_triangles(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    smooth: bool,
    translucent: bool,
    primitive_index: usize,
    overrides: &BTreeMap<FreeformVertexId, [f64; 3]>,
) -> Vec<ViewportTriangle> {
    let (mut cage_verts, cage_quads) = build_box_control_cage(spec);
    for (vi, v) in cage_verts.iter_mut().enumerate() {
        if let Some(&pos) = overrides.get(&(primitive_index, vi)) {
            *v = pos;
        }
    }
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let surface_color = if translucent {
        FREEFORM_PURPLE_TRANSLUCENT
    } else {
        FREEFORM_PURPLE
    };
    let mut triangles = Vec::new();
    if smooth {
        let (v1, q1) = catmull_clark_step(&cage_verts, &cage_quads);
        let (v2, q2) = catmull_clark_step(&v1, &q1);
        let world_verts: Vec<[f64; 3]> = v2.iter().copied().map(to_world).collect();
        for quad in &q2 {
            push_quad_triangles(&mut triangles, &world_verts, *quad, surface_color);
        }
        push_subdivision_grid_lines(
            &mut triangles,
            &v1,
            &q1,
            0.025,
            SUBDIVISION_LINE_COLOR,
            to_world,
        );
        if translucent {
            push_subdivision_grid_lines(
                &mut triangles,
                &v2,
                &q2,
                0.015,
                TRANSLUCENT_MESH_LINE_COLOR,
                to_world,
            );
        }
    } else {
        let world_verts: Vec<[f64; 3]> = cage_verts.iter().copied().map(to_world).collect();
        for quad in &cage_quads {
            push_quad_triangles(&mut triangles, &world_verts, *quad, surface_color);
        }
        push_subdivision_grid_lines(
            &mut triangles,
            &cage_verts,
            &cage_quads,
            0.025,
            SUBDIVISION_LINE_COLOR,
            to_world,
        );
    }
    triangles
}

/// Emit 3D markers for selected vertices and the weld convergence preview line/midpoint.
pub(crate) fn push_weld_overlay_markers(
    out: &mut Vec<ViewportTriangle>,
    vertices: &[FreeformVertexSample],
    selected: &[FreeformVertexId],
    mode: GuiFreeformWeldMode,
) {
    let by_id: BTreeMap<FreeformVertexId, [f64; 3]> =
        vertices.iter().map(|v| (v.id, v.world)).collect();
    for id in selected {
        if let Some(&p) = by_id.get(id) {
            push_vertex_marker(out, p, 0.16, WELD_VERTEX_SELECTED_COLOR);
        }
    }
    if selected.len() >= 2
        && let (Some(&pa), Some(&pb)) = (by_id.get(&selected[0]), by_id.get(&selected[1]))
    {
        push_ribbon_segment(out, pa, pb, 0.05, WELD_TARGET_MARKER_COLOR);
        let target = match mode {
            GuiFreeformWeldMode::VertexToVertex => pb,
            GuiFreeformWeldMode::VertexToMidpoint | GuiFreeformWeldMode::WeldToTolerance => {
                midpoint(pa, pb)
            }
        };
        push_vertex_marker(out, target, 0.22, WELD_TARGET_MARKER_COLOR);
    }
}

fn push_vertex_marker(
    out: &mut Vec<ViewportTriangle>,
    center: [f64; 3],
    half: f64,
    color: [f32; 4],
) {
    for axis in 0..3 {
        let mut a = center;
        let mut b = center;
        a[axis] -= half;
        b[axis] += half;
        push_ribbon_segment(out, a, b, half * 0.45, color);
    }
}

fn midpoint(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn ray_to_point_distance_and_depth(line: [[f64; 3]; 2], p: [f64; 3]) -> (f64, f64) {
    let u = line[1];
    let w = [p[0] - line[0][0], p[1] - line[0][1], p[2] - line[0][2]];
    let uu = u[0] * u[0] + u[1] * u[1] + u[2] * u[2];
    let t = if uu > 1e-12 {
        (u[0] * w[0] + u[1] * w[1] + u[2] * w[2]) / uu
    } else {
        0.0
    };
    let proj = [
        line[0][0] + u[0] * t,
        line[0][1] + u[1] * t,
        line[0][2] + u[2] * t,
    ];
    (distance(p, proj), t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midpoint_weld_moves_two_box_vertices_to_their_average_and_changes_mesh() {
        let spec = FreeformBoxSpec::default();
        let plane = SketchPlane::xy();
        let verts = extract_box_control_vertices(0, &plane, &spec, &BTreeMap::new());
        assert_eq!(verts.len(), 26);

        let a = verts[0];
        let b = verts[1];
        let overrides = compute_weld_overrides(
            GuiFreeformWeldMode::VertexToMidpoint,
            0.001,
            &verts,
            &[a.id, b.id],
        );
        assert_eq!(overrides.len(), 2);
        let expected_mid = midpoint(a.local, b.local);
        assert_eq!(overrides[&a.id], expected_mid);
        assert_eq!(overrides[&b.id], expected_mid);

        let base_tris = build_freeform_box_welded_display_triangles(
            &plane,
            &spec,
            true,
            false,
            0,
            &BTreeMap::new(),
        );
        let welded_tris =
            build_freeform_box_welded_display_triangles(&plane, &spec, true, false, 0, &overrides);
        assert_eq!(base_tris.len(), welded_tris.len());
        assert_ne!(
            base_tris.iter().map(|t| t.positions).collect::<Vec<_>>(),
            welded_tris.iter().map(|t| t.positions).collect::<Vec<_>>()
        );
    }

    #[test]
    fn ray_picking_finds_nearest_control_vertex_and_emits_markers() {
        let spec = FreeformBoxSpec::default();
        let verts = extract_box_control_vertices(0, &SketchPlane::xy(), &spec, &BTreeMap::new());
        let top = verts
            .iter()
            .find(|v| {
                (v.world[0] - 0.0).abs() < 1e-6
                    && (v.world[1] - 0.0).abs() < 1e-6
                    && (v.world[2] - 2.5).abs() < 1e-6
            })
            .expect("expected top-center vertex");
        let ray = [
            [top.world[0], top.world[1], top.world[2] + 10.0],
            [0.0, 0.0, -1.0],
        ];
        assert_eq!(pick_nearest_vertex(ray, &verts, 1.0), Some(top.id));

        let mut tris = Vec::new();
        push_weld_overlay_markers(
            &mut tris,
            &verts,
            &[verts[0].id, verts[1].id],
            GuiFreeformWeldMode::VertexToMidpoint,
        );
        assert!(!tris.is_empty());
    }
}
