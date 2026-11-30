// SPDX-License-Identifier: GPL-2.0-only
//! Pure geometry, ray-point picking, and 3D dimension annotation mesh helpers for Freeform Add Distance (#3918).
use super::super::mesh::{normalize3, push_ribbon_segment, scale3};
use oblikovati_gui::GuiFreeformDistanceAnnotation;
use oblikovati_model::sketch::SketchPlane;
use oblikovati_viewport::ViewportTriangle;

/// Distinct bright teal tint matching the Freeform Add Distance visual language (`#2DD4BF`).
pub(crate) const DISTANCE_ANNOTATION_COLOR: [f32; 4] = [0.18, 0.83, 0.75, 1.0];

pub(super) fn compute_distance_annotation(
    point_world_cm: [f64; 3],
    plane: &SketchPlane,
    entity_label: &str,
    plane_label: &str,
) -> Result<GuiFreeformDistanceAnnotation, String> {
    let origin = plane.recipe().origin;
    let normal = normalize3(plane.normal());
    let rel = [
        point_world_cm[0] - origin[0],
        point_world_cm[1] - origin[1],
        point_world_cm[2] - origin[2],
    ];
    let signed = rel[0] * normal[0] + rel[1] * normal[1] + rel[2] * normal[2];
    let distance_cm = signed.abs();
    if !distance_cm.is_finite() || distance_cm <= 1.0e-6 {
        return Err("selected entity lies on the reference plane".into());
    }
    let plane_point_world_cm = [
        point_world_cm[0] - normal[0] * signed,
        point_world_cm[1] - normal[1] * signed,
        point_world_cm[2] - normal[2] * signed,
    ];
    Ok(GuiFreeformDistanceAnnotation {
        point_world_cm,
        plane_point_world_cm,
        distance_cm,
        entity_label: entity_label.to_string(),
        plane_label: plane_label.to_string(),
    })
}

pub(super) fn closest_point_to_ray(points: &[[f64; 3]], line: [[f64; 3]; 2]) -> Option<[f64; 3]> {
    let dir = normalize3(line[1]);
    let mut best: Option<(f64, f64, [f64; 3])> = None;
    for &pt in points {
        let v = [pt[0] - line[0][0], pt[1] - line[0][1], pt[2] - line[0][2]];
        let t = v[0] * dir[0] + v[1] * dir[1] + v[2] * dir[2];
        let proj = [
            line[0][0] + dir[0] * t,
            line[0][1] + dir[1] * t,
            line[0][2] + dir[2] * t,
        ];
        let dx = pt[0] - proj[0];
        let dy = pt[1] - proj[1];
        let dz = pt[2] - proj[2];
        let dist = (dx * dx + dy * dy + dz * dz).sqrt();
        let better = match best {
            None => true,
            Some((best_d, best_t, _)) => {
                if (dist - best_d).abs() <= 0.15 {
                    t < best_t
                } else {
                    dist < best_d
                }
            }
        };
        if better {
            best = Some((dist, t, pt));
        }
    }
    best.filter(|(d, _, _)| *d <= 3.0).map(|(_, _, pt)| pt)
}

pub(crate) fn build_distance_annotation_triangles(
    a: [f64; 3],
    b: [f64; 3],
) -> Vec<ViewportTriangle> {
    let mut tris = Vec::with_capacity(18);
    let diff = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len = (diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2]).sqrt();
    if len <= 1.0e-6 {
        return tris;
    }
    let dir = scale3(diff, 1.0 / len);
    let up = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let side = normalize3([
        dir[1] * up[2] - dir[2] * up[1],
        dir[2] * up[0] - dir[0] * up[2],
        dir[0] * up[1] - dir[1] * up[0],
    ]);
    let head = (len * 0.14).clamp(0.12, 0.45);
    let wing = head * 0.48;
    let stem_w = 0.045;
    push_ribbon_segment(&mut tris, a, b, stem_w, DISTANCE_ANNOTATION_COLOR);
    for (tip, inward) in [(a, dir), (b, scale3(dir, -1.0))] {
        let base = [
            tip[0] + inward[0] * head,
            tip[1] + inward[1] * head,
            tip[2] + inward[2] * head,
        ];
        let left = [
            base[0] + side[0] * wing,
            base[1] + side[1] * wing,
            base[2] + side[2] * wing,
        ];
        let right = [
            base[0] - side[0] * wing,
            base[1] - side[1] * wing,
            base[2] - side[2] * wing,
        ];
        push_ribbon_segment(&mut tris, tip, left, stem_w, DISTANCE_ANNOTATION_COLOR);
        push_ribbon_segment(&mut tris, tip, right, stem_w, DISTANCE_ANNOTATION_COLOR);
    }
    let tick = head * 0.65;
    let b0 = [
        b[0] - side[0] * tick,
        b[1] - side[1] * tick,
        b[2] - side[2] * tick,
    ];
    let b1 = [
        b[0] + side[0] * tick,
        b[1] + side[1] * tick,
        b[2] + side[2] * tick,
    ];
    push_ribbon_segment(&mut tris, b0, b1, stem_w, DISTANCE_ANNOTATION_COLOR);
    tris
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_model::feature::work_plane::WorkPlaneOrigin;

    #[test]
    fn point_to_yz_plane_distance_projects_orthogonally() {
        let yz = WorkPlaneOrigin::YZ.plane();
        let ann = compute_distance_annotation([3.75, 2.5, 2.5], &yz, "Point", "YZ Plane")
            .expect("expected valid distance annotation");
        assert!((ann.distance_cm - 3.75).abs() < 1.0e-9);
        assert!(ann.plane_point_world_cm[0].abs() < 1.0e-9);
        assert!((ann.plane_point_world_cm[1] - 2.5).abs() < 1.0e-9);
        assert!((ann.plane_point_world_cm[2] - 2.5).abs() < 1.0e-9);
        let tris =
            build_distance_annotation_triangles(ann.point_world_cm, ann.plane_point_world_cm);
        assert!(tris.len() >= 12);
    }

    #[test]
    fn point_on_reference_plane_is_rejected() {
        let yz = WorkPlaneOrigin::YZ.plane();
        let err = compute_distance_annotation([0.0, 2.5, 1.0], &yz, "Point", "YZ Plane")
            .expect_err("expected point on YZ plane to be rejected");
        assert!(err.contains("reference plane"));
    }
}
