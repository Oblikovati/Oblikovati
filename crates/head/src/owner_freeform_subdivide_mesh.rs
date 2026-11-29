// SPDX-License-Identifier: GPL-2.0-only
//! Freeform control-cage face subdivision (Simple & Exact), ray picking, and display mesh (#3918).
use super::mesh::{
    FREEFORM_PURPLE, FREEFORM_PURPLE_TRANSLUCENT, SUBDIVISION_LINE_COLOR,
    TRANSLUCENT_MESH_LINE_COLOR, build_box_control_cage, catmull_clark_step, local_to_world,
    ordered, push_quad_triangles, push_subdivision_grid_lines, push_symmetry_planes,
};
use oblikovati_gui::GuiFreeformSubdivideMode;
use oblikovati_model::{feature::freeform::FreeformBoxSpec, sketch::SketchPlane};
use oblikovati_viewport::ViewportTriangle;
use std::collections::{BTreeMap, BTreeSet};

/// Distinct cyan-teal highlight color for the active Subdivide preview grid lines.
pub(crate) const SUBDIVIDE_PREVIEW_LINE_COLOR: [f32; 4] = [0.18, 0.83, 0.75, 1.0];

/// Editable quad control cage for an active Freeform primitive.
#[derive(Clone, Debug)]
pub(in crate::owner) struct FreeformControlCage {
    pub(super) verts: Vec<[f64; 3]>,
    pub(super) quads: Vec<[usize; 4]>,
}

impl FreeformControlCage {
    pub(super) fn from_box(spec: &FreeformBoxSpec) -> Self {
        let (verts, quads) = build_box_control_cage(spec);
        Self { verts, quads }
    }
}

/// Subdivide the selected quad faces into `width × length` sub-quads.
/// In `Exact` mode, edge splits are propagated across edge-adjacent neighbor quads.
pub(super) fn subdivide_control_cage(
    cage: &FreeformControlCage,
    selected_faces: &[usize],
    width: u32,
    length: u32,
    mode: GuiFreeformSubdivideMode,
) -> (FreeformControlCage, Vec<usize>) {
    let w = width.clamp(1, 16) as usize;
    let l = length.clamp(1, 16) as usize;
    let selected: BTreeSet<usize> = selected_faces
        .iter()
        .copied()
        .filter(|&i| i < cage.quads.len())
        .collect();
    if selected.is_empty() {
        return (cage.clone(), Vec::new());
    }

    let mut verts = cage.verts.clone();
    let mut edge_cache: BTreeMap<(usize, usize, usize, usize), usize> = BTreeMap::new();
    let mut edge_splits: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut quads = Vec::with_capacity(cage.quads.len() + selected.len() * w * l);
    let mut highlight_quads = Vec::new();

    for &fi in &selected {
        let q = cage.quads[fi];
        edge_splits.insert(ordered(q[0], q[1]), w);
        edge_splits.insert(ordered(q[2], q[3]), w);
        edge_splits.insert(ordered(q[1], q[2]), l);
        edge_splits.insert(ordered(q[3], q[0]), l);
    }

    for (fi, &q) in cage.quads.iter().enumerate() {
        if selected.contains(&fi) {
            let start = quads.len();
            subdivide_single_quad(&mut verts, &mut edge_cache, q, w, l, &mut quads);
            highlight_quads.extend(start..quads.len());
            continue;
        }
        if mode == GuiFreeformSubdivideMode::Exact {
            let u_split = edge_splits
                .get(&ordered(q[0], q[1]))
                .or_else(|| edge_splits.get(&ordered(q[2], q[3])))
                .copied()
                .unwrap_or(1);
            let v_split = edge_splits
                .get(&ordered(q[1], q[2]))
                .or_else(|| edge_splits.get(&ordered(q[3], q[0])))
                .copied()
                .unwrap_or(1);
            if u_split > 1 || v_split > 1 {
                let start = quads.len();
                subdivide_single_quad(&mut verts, &mut edge_cache, q, u_split, v_split, &mut quads);
                highlight_quads.extend(start..quads.len());
                continue;
            }
        }
        quads.push(q);
    }

    (FreeformControlCage { verts, quads }, highlight_quads)
}

fn subdivide_single_quad(
    verts: &mut Vec<[f64; 3]>,
    edge_cache: &mut BTreeMap<(usize, usize, usize, usize), usize>,
    q: [usize; 4],
    w: usize,
    l: usize,
    out: &mut Vec<[usize; 4]>,
) {
    let p = [verts[q[0]], verts[q[1]], verts[q[2]], verts[q[3]]];
    let mut grid = vec![vec![0usize; l + 1]; w + 1];
    for (iu, col) in grid.iter_mut().enumerate() {
        for (iv, slot) in col.iter_mut().enumerate() {
            *slot = if iu == 0 && iv == 0 {
                q[0]
            } else if iu == w && iv == 0 {
                q[1]
            } else if iu == w && iv == l {
                q[2]
            } else if iu == 0 && iv == l {
                q[3]
            } else if iv == 0 {
                edge_vertex(verts, edge_cache, q[0], q[1], iu, w)
            } else if iv == l {
                edge_vertex(verts, edge_cache, q[3], q[2], iu, w)
            } else if iu == 0 {
                edge_vertex(verts, edge_cache, q[0], q[3], iv, l)
            } else if iu == w {
                edge_vertex(verts, edge_cache, q[1], q[2], iv, l)
            } else {
                let u = iu as f64 / w as f64;
                let v = iv as f64 / l as f64;
                let pt = bilinear_quad(p, u, v);
                let id = verts.len();
                verts.push(pt);
                id
            };
        }
    }
    for iu in 0..w {
        for iv in 0..l {
            out.push([
                grid[iu][iv],
                grid[iu + 1][iv],
                grid[iu + 1][iv + 1],
                grid[iu][iv + 1],
            ]);
        }
    }
}

fn edge_vertex(
    verts: &mut Vec<[f64; 3]>,
    cache: &mut BTreeMap<(usize, usize, usize, usize), usize>,
    a: usize,
    b: usize,
    step: usize,
    total: usize,
) -> usize {
    let (lo, hi, k) = if a < b {
        (a, b, step)
    } else {
        (b, a, total - step)
    };
    if let Some(&id) = cache.get(&(lo, hi, k, total)) {
        return id;
    }
    let t = k as f64 / total as f64;
    let pa = verts[lo];
    let pb = verts[hi];
    let pt = [
        pa[0] + (pb[0] - pa[0]) * t,
        pa[1] + (pb[1] - pa[1]) * t,
        pa[2] + (pb[2] - pa[2]) * t,
    ];
    let id = verts.len();
    verts.push(pt);
    cache.insert((lo, hi, k, total), id);
    id
}

fn bilinear_quad(p: [[f64; 3]; 4], u: f64, v: f64) -> [f64; 3] {
    let w0 = (1.0 - u) * (1.0 - v);
    let w1 = u * (1.0 - v);
    let w2 = u * v;
    let w3 = (1.0 - u) * v;
    [
        p[0][0] * w0 + p[1][0] * w1 + p[2][0] * w2 + p[3][0] * w3,
        p[0][1] * w0 + p[1][1] * w1 + p[2][1] * w2 + p[3][1] * w3,
        p[0][2] * w0 + p[1][2] * w1 + p[2][2] * w2 + p[3][2] * w3,
    ]
}

/// Build display triangles for an edited Freeform Box control cage, with optional preview highlight.
pub(super) fn build_cage_display_triangles(
    plane: &SketchPlane,
    spec: &FreeformBoxSpec,
    cage: &FreeformControlCage,
    smooth: bool,
    translucent: bool,
    preview_highlight_quads: &[usize],
) -> Vec<ViewportTriangle> {
    let to_world = |p: [f64; 3]| local_to_world(plane, spec.center_cm, p);
    let surface_color = if translucent {
        FREEFORM_PURPLE_TRANSLUCENT
    } else {
        FREEFORM_PURPLE
    };
    let mut triangles = Vec::new();
    if smooth {
        let (v1, q1) = catmull_clark_step(&cage.verts, &cage.quads);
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
        if !preview_highlight_quads.is_empty() {
            let mut hi_q1 = Vec::with_capacity(preview_highlight_quads.len() * 4);
            for &fi in preview_highlight_quads {
                let base = fi * 4;
                if base + 4 <= q1.len() {
                    hi_q1.extend_from_slice(&q1[base..base + 4]);
                }
            }
            push_subdivision_grid_lines(
                &mut triangles,
                &v1,
                &hi_q1,
                0.032,
                SUBDIVIDE_PREVIEW_LINE_COLOR,
                to_world,
            );
        }
    } else {
        let world_verts: Vec<[f64; 3]> = cage.verts.iter().copied().map(to_world).collect();
        for quad in &cage.quads {
            push_quad_triangles(&mut triangles, &world_verts, *quad, surface_color);
        }
        push_subdivision_grid_lines(
            &mut triangles,
            &cage.verts,
            &cage.quads,
            0.025,
            SUBDIVISION_LINE_COLOR,
            to_world,
        );
        if !preview_highlight_quads.is_empty() {
            let hi_quads: Vec<[usize; 4]> = preview_highlight_quads
                .iter()
                .filter_map(|&fi| cage.quads.get(fi).copied())
                .collect();
            push_subdivision_grid_lines(
                &mut triangles,
                &cage.verts,
                &hi_quads,
                0.032,
                SUBDIVIDE_PREVIEW_LINE_COLOR,
                to_world,
            );
        }
    }
    push_symmetry_planes(&mut triangles, spec, to_world);
    triangles
}

/// Ray-pick the closest quad face on a Freeform control cage in world coordinates.
pub(super) fn pick_cage_face(
    line: [[f64; 3]; 2],
    plane: &SketchPlane,
    center_cm: [f64; 2],
    cage: &FreeformControlCage,
) -> Option<usize> {
    let origin = line[0];
    let dir = [
        line[1][0] - line[0][0],
        line[1][1] - line[0][1],
        line[1][2] - line[0][2],
    ];
    let mut best: Option<(f64, usize)> = None;
    for (fi, &q) in cage.quads.iter().enumerate() {
        let p = q.map(|i| local_to_world(plane, center_cm, cage.verts[i]));
        for tri in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
            if let Some(t) = intersect_ray_triangle(origin, dir, tri)
                && best.is_none_or(|(bt, _)| t < bt)
            {
                best = Some((t, fi));
            }
        }
    }
    best.map(|(_, fi)| fi)
}

fn intersect_ray_triangle(orig: [f64; 3], dir: [f64; 3], tri: [[f64; 3]; 3]) -> Option<f64> {
    let e1 = sub3(tri[1], tri[0]);
    let e2 = sub3(tri[2], tri[0]);
    let h = cross3(dir, e2);
    let a = dot3(e1, h);
    if a.abs() <= 1e-9 {
        return None;
    }
    let f = 1.0 / a;
    let s = sub3(orig, tri[0]);
    let u = f * dot3(s, h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross3(s, e1);
    let v = f * dot3(dir, q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = f * dot3(e2, q);
    (t > 1e-6 && t.is_finite()).then_some(t)
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::{
        freeform::FreeformBoxDirection,
        work_plane::{WorkPlaneOrigin, WorkPlaneReference},
    };

    fn default_box() -> FreeformBoxSpec {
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
    fn simple_and_exact_subdivision_increase_quad_and_line_density() {
        let spec = default_box();
        let base = FreeformControlCage::from_box(&spec);
        assert_eq!(base.quads.len(), 24);

        let (simple_2x2, hi_2x2) =
            subdivide_control_cage(&base, &[0], 2, 2, GuiFreeformSubdivideMode::Simple);
        assert_eq!(simple_2x2.quads.len(), 27);
        assert_eq!(hi_2x2.len(), 4);

        let (simple_3x2, hi_3x2) =
            subdivide_control_cage(&base, &[0], 3, 2, GuiFreeformSubdivideMode::Simple);
        assert_eq!(simple_3x2.quads.len(), 29);
        assert_eq!(hi_3x2.len(), 6);

        let (exact_3x2, hi_exact) =
            subdivide_control_cage(&base, &[0], 3, 2, GuiFreeformSubdivideMode::Exact);
        assert!(
            exact_3x2.quads.len() > simple_3x2.quads.len(),
            "expected Exact mode to split adjacent strips ({} > {})",
            exact_3x2.quads.len(),
            simple_3x2.quads.len()
        );
        assert!(hi_exact.len() > hi_3x2.len());
    }

    #[test]
    fn ray_pick_hits_distinct_top_faces_of_default_box() {
        let spec = default_box();
        let cage = FreeformControlCage::from_box(&spec);
        let plane = SketchPlane::xy();
        let f1 = pick_cage_face(
            [[-1.875, -1.25, 10.0], [-1.875, -1.25, -10.0]],
            &plane,
            spec.center_cm,
            &cage,
        )
        .expect("expected hit on top-left face");
        let f2 = pick_cage_face(
            [[1.875, 1.25, 10.0], [1.875, 1.25, -10.0]],
            &plane,
            spec.center_cm,
            &cage,
        )
        .expect("expected hit on top-right face");
        assert_ne!(f1, f2);
    }
}
