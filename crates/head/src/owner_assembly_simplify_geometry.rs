// SPDX-License-Identifier: GPL-2.0-only
//! Bounding-box, green envelope mesh, and ray-hit helpers for Assembly Simplify previews.
use crate::runtime::gui_dto_bridge::ToGui;
use oblikovati_gui::{GuiAssemblySimplifyRequest, GuiSimplifyRequest};
use oblikovati_model::feature::simplify::{
    SimplifyBodyMode, SimplifyEnvelopeMode, SimplifyEnvelopeType, SimplifyFeatureRemoval,
    SimplifyPreset, SimplifyRemovalMode,
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};
use std::f64::consts::TAU;
use std::path::{Path, PathBuf};

pub(super) const ENVELOPE_GREEN: [f32; 4] = [0.18, 0.72, 0.30, 1.0];

/// Compute axis-aligned bounding box `(min, max)` in cm for a scene's triangles.
pub(super) fn scene_bounds(scene: &ViewportScene) -> Option<([f64; 3], [f64; 3])> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut any = false;
    for tri in &scene.triangles {
        for vertex in &tri.positions {
            any = true;
            for axis in 0..3 {
                let v = f64::from(vertex[axis]);
                if v < min[axis] {
                    min[axis] = v;
                }
                if v > max[axis] {
                    max[axis] = v;
                }
            }
        }
    }
    any.then_some((min, max))
}

/// Union two optional bounding boxes.
pub(super) fn merge_bounds(
    acc: Option<([f64; 3], [f64; 3])>,
    next: ([f64; 3], [f64; 3]),
) -> ([f64; 3], [f64; 3]) {
    match acc {
        None => next,
        Some((mut lo, mut hi)) => {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(next.0[axis]);
                hi[axis] = hi[axis].max(next.1[axis]);
            }
            (lo, hi)
        }
    }
}

/// Bounding diagonal length in cm for `(min, max)`.
pub(super) fn bounds_diagonal(min: [f64; 3], max: [f64; 3]) -> f64 {
    let dx = (max[0] - min[0]).max(0.0);
    let dy = (max[1] - min[1]).max(0.0);
    let dz = (max[2] - min[2]).max(0.0);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Edge lengths `[Edge A, Edge B, Edge C]` in cm and volume in cm^3.
pub(super) fn bounds_edges_and_volume(min: [f64; 3], max: [f64; 3]) -> ([f64; 3], f64) {
    let a = (max[0] - min[0]).max(0.0);
    let b = (max[1] - min[1]).max(0.0);
    let c = (max[2] - min[2]).max(0.0);
    ([a, b, c], a * b * c)
}

/// Slab test between ray `line[0] -> line[1]` and AABB `(min, max)`.
pub(super) fn ray_hits_bounds(line: [[f64; 3]; 2], min: [f64; 3], max: [f64; 3]) -> Option<f64> {
    let origin = line[0];
    let dir = [
        line[1][0] - origin[0],
        line[1][1] - origin[1],
        line[1][2] - origin[2],
    ];
    let mut t_min = f64::NEG_INFINITY;
    let mut t_max = f64::INFINITY;
    for axis in 0..3 {
        if dir[axis].abs() < 1e-12 {
            if origin[axis] < min[axis] || origin[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / dir[axis];
        let mut t1 = (min[axis] - origin[axis]) * inv;
        let mut t2 = (max[axis] - origin[axis]) * inv;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        t_min = t_min.max(t1);
        t_max = t_max.min(t2);
        if t_min > t_max {
            return None;
        }
    }
    (t_max >= 0.0).then_some(t_min.max(0.0))
}

/// Tessellate an axis-aligned green box envelope for `(min, max)`.
pub(super) fn green_box_triangles(min: [f64; 3], max: [f64; 3]) -> Vec<ViewportTriangle> {
    let [x0, y0, z0] = min.map(|v| v as f32);
    let [x1, y1, z1] = max.map(|v| v as f32);
    let corners = [
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y1, z0],
        [x0, y1, z0],
        [x0, y0, z1],
        [x1, y0, z1],
        [x1, y1, z1],
        [x0, y1, z1],
    ];
    let faces = [
        ([0, 3, 2, 1], [0.0, 0.0, -1.0]),
        ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
        ([2, 3, 7, 6], [0.0, 1.0, 0.0]),
        ([0, 4, 7, 3], [-1.0, 0.0, 0.0]),
        ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
    ];
    let mut out = Vec::with_capacity(12);
    for (face_idx, (quad, normal)) in faces.into_iter().enumerate() {
        let [a, b, c, d] = quad.map(|i| corners[i]);
        let normals = Some([normal, normal, normal]);
        out.push(ViewportTriangle {
            positions: [a, b, c],
            normals,
            color: ENVELOPE_GREEN,
            face_index: Some(face_idx),
        });
        out.push(ViewportTriangle {
            positions: [a, c, d],
            normals,
            color: ENVELOPE_GREEN,
            face_index: Some(face_idx),
        });
    }
    out
}

/// Tessellate a green bounding cylinder enclosing `(min, max)` along Z.
pub(super) fn green_cylinder_triangles(
    min: [f64; 3],
    max: [f64; 3],
    segments: usize,
) -> Vec<ViewportTriangle> {
    let segs = segments.max(12);
    let cx = 0.5 * (min[0] + max[0]);
    let cy = 0.5 * (min[1] + max[1]);
    let rx = 0.5 * (max[0] - min[0]).max(1e-4);
    let ry = 0.5 * (max[1] - min[1]).max(1e-4);
    let radius = (rx * rx + ry * ry).sqrt();
    let z0 = min[2] as f32;
    let z1 = max[2] as f32;
    let c0 = [cx as f32, cy as f32, z0];
    let c1 = [cx as f32, cy as f32, z1];
    let mut out = Vec::with_capacity(segs * 4);
    for i in 0..segs {
        let a0 = TAU * (i as f64) / (segs as f64);
        let a1 = TAU * ((i + 1) as f64) / (segs as f64);
        let (s0, c_0) = a0.sin_cos();
        let (s1, c_1) = a1.sin_cos();
        let p00 = [(cx + radius * c_0) as f32, (cy + radius * s0) as f32, z0];
        let p10 = [(cx + radius * c_1) as f32, (cy + radius * s1) as f32, z0];
        let p01 = [p00[0], p00[1], z1];
        let p11 = [p10[0], p10[1], z1];
        let n0 = [c_0 as f32, s0 as f32, 0.0];
        let n1 = [c_1 as f32, s1 as f32, 0.0];
        out.push(ViewportTriangle {
            positions: [p00, p10, p11],
            normals: Some([n0, n1, n1]),
            color: ENVELOPE_GREEN,
            face_index: Some(0),
        });
        out.push(ViewportTriangle {
            positions: [p00, p11, p01],
            normals: Some([n0, n1, n0]),
            color: ENVELOPE_GREEN,
            face_index: Some(0),
        });
        out.push(ViewportTriangle {
            positions: [c0, p10, p00],
            normals: Some([[0.0, 0.0, -1.0]; 3]),
            color: ENVELOPE_GREEN,
            face_index: Some(1),
        });
        out.push(ViewportTriangle {
            positions: [c1, p01, p11],
            normals: Some([[0.0, 0.0, 1.0]; 3]),
            color: ENVELOPE_GREEN,
            face_index: Some(2),
        });
    }
    out
}

pub(super) fn resolve_output_path(
    request: &GuiAssemblySimplifyRequest,
    source_path: &Path,
) -> PathBuf {
    let dir = if request.output_location.trim().is_empty() {
        source_path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default()
    } else {
        PathBuf::from(request.output_location.trim())
    };
    let raw_name = request.output_name.trim();
    let name = if raw_name.is_empty() {
        let stem = source_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Assembly");
        format!("{stem}_Simplified.opd")
    } else if raw_name.ends_with(".opd") {
        raw_name.to_string()
    } else {
        format!("{raw_name}.opd")
    };
    dir.join(name)
}

pub(super) fn placeholder_part_request(document: u64, generation: u64) -> GuiSimplifyRequest {
    GuiSimplifyRequest {
        document,
        generation,
        feature: None,
        preset: SimplifyPreset::ModerateDetail.to_gui(),
        body_mode: SimplifyBodyMode::Exclude.to_gui(),
        selected_bodies: Vec::new(),
        exclude_by_size: false,
        max_diagonal_cm: 20.0,
        envelope_mode: SimplifyEnvelopeMode::None.to_gui(),
        envelope_type: SimplifyEnvelopeType::OrthogonalBoundingBox.to_gui(),
        envelope_bodies: Vec::new(),
        remove_holes: SimplifyFeatureRemoval::default().to_gui(),
        remove_fillets: SimplifyFeatureRemoval::default().to_gui(),
        remove_chamfers: SimplifyFeatureRemoval::default().to_gui(),
        remove_pockets: SimplifyFeatureRemoval::default().to_gui(),
        remove_embosses: SimplifyFeatureRemoval::default().to_gui(),
        remove_tunnels: SimplifyRemovalMode::None.to_gui(),
        fill_internal_voids: false,
        remove_internal_bodies: false,
        preview_hidden: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_and_envelopes_produce_expected_metrics_and_green_meshes() {
        let box_tris = green_box_triangles([0.0, 0.0, 0.0], [2.0, 3.0, 6.0]);
        assert_eq!(box_tris.len(), 12);
        assert!(box_tris.iter().all(|t| t.color == ENVELOPE_GREEN));
        let scene = ViewportScene {
            background: [1.0; 3],
            triangles: box_tris,
        };
        let (min, max) = scene_bounds(&scene).expect("expected bounds");
        assert!((bounds_diagonal(min, max) - 7.0).abs() < 1e-6);
        let (edges, vol) = bounds_edges_and_volume(min, max);
        assert!((edges[0] - 2.0).abs() < 1e-6);
        assert!((vol - 36.0).abs() < 1e-6);
        assert!(ray_hits_bounds([[1.0, 1.5, -5.0], [1.0, 1.5, 10.0]], min, max).is_some());
        assert!(ray_hits_bounds([[9.0, 9.0, -5.0], [9.0, 9.0, 10.0]], min, max).is_none());
        let cyl = green_cylinder_triangles(min, max, 24);
        assert_eq!(cyl.len(), 96);
        assert!(cyl.iter().all(|t| t.color == ENVELOPE_GREEN));
    }
}
