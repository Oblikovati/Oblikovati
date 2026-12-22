// SPDX-License-Identifier: GPL-2.0-only
//! Live viewport clipping by up to six independent planes (`view.setClippingPlanes`).
//!
//! Section View (`section_clip`) combines at most two planes by mode and always draws caps. Here
//! each plane removes its own side, the caps are optional, and no plane is moved off a face.
use crate::section_clip::{SectionClipPlane, build_cap_triangles, split_triangle};
use crate::{ViewportScene, ViewportTriangle};

/// Remove the part of `scene` on the normal side of each plane, and close the cuts when
/// `cap_visible` is true. Example: `clip_scene_with_planes(&scene, &[plane], true)`.
pub fn clip_scene_with_planes(
    scene: &ViewportScene,
    planes: &[SectionClipPlane],
    cap_visible: bool,
) -> ViewportScene {
    let mut triangles = keep_inside(scene.triangles.clone(), planes);
    if cap_visible {
        for (index, plane) in planes.iter().enumerate() {
            let cap = build_cap_triangles(&scene.triangles, *plane);
            let cap = keep_inside(cap, &planes[..index]);
            triangles.extend(keep_inside(cap, &planes[index + 1..]));
        }
    }
    ViewportScene {
        background: scene.background,
        triangles,
    }
}

fn keep_inside(
    triangles: Vec<ViewportTriangle>,
    planes: &[SectionClipPlane],
) -> Vec<ViewportTriangle> {
    planes.iter().fold(triangles, |kept, plane| {
        kept.into_iter()
            .flat_map(|triangle| split_triangle(triangle, *plane).0)
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::section_clip::{SECTION_CAP_COLOR, unit_box_scene};

    fn plane(normal: [f64; 3], offset: f64) -> SectionClipPlane {
        SectionClipPlane::new(normal.map(|n| n * offset), normal).unwrap()
    }

    fn six_planes(half: f64) -> Vec<SectionClipPlane> {
        (0..6)
            .map(|side| {
                let mut normal = [0.0; 3];
                normal[side / 2] = if side % 2 == 0 { 1.0 } else { -1.0 };
                plane(normal, half)
            })
            .collect()
    }

    fn cap_area(scene: &ViewportScene) -> f64 {
        let caps = scene
            .triangles
            .iter()
            .filter(|t| t.color == SECTION_CAP_COLOR);
        caps.map(|t| {
            let [a, b, c] = t.positions.map(|p| p.map(f64::from));
            let (u, v) = (
                [0, 1, 2].map(|i| b[i] - a[i]),
                [0, 1, 2].map(|i| c[i] - a[i]),
            );
            let n = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            n.iter().map(|x| x * x).sum::<f64>().sqrt() / 2.0
        })
        .sum()
    }

    #[test]
    fn each_plane_removes_its_normal_side() {
        let planes = [plane([1.0, 0.0, 0.0], 0.0), plane([0.0, -1.0, 0.0], 0.5)];
        let clipped = clip_scene_with_planes(&unit_box_scene(), &planes, false);
        let mut points = clipped.triangles.iter().flat_map(|t| t.positions);
        assert!(points.all(|p| p[0] <= 1e-6 && p[1] >= -0.5 - 1e-6));
        assert!(cap_area(&clipped).abs() < 1e-9, "caps were not requested");
    }

    #[test]
    fn six_planes_inside_the_box_leave_only_a_closed_capped_cube() {
        let clipped = clip_scene_with_planes(&unit_box_scene(), &six_planes(0.5), true);
        // Each of the six caps is a 1 x 1 square after the other five planes trim it.
        assert!(
            (cap_area(&clipped) - 6.0).abs() < 1e-5,
            "{}",
            cap_area(&clipped)
        );
        assert!(
            clipped
                .triangles
                .iter()
                .all(|t| t.color == SECTION_CAP_COLOR)
        );
    }

    #[test]
    fn plane_on_a_face_keeps_the_face_and_no_plane_keeps_the_scene() {
        let scene = unit_box_scene();
        let on_top = clip_scene_with_planes(&scene, &[plane([0.0, 0.0, 1.0], 1.0)], true);
        assert_eq!(on_top.triangles.len(), scene.triangles.len());
        let unclipped = clip_scene_with_planes(&scene, &[], true);
        assert_eq!(unclipped.triangles.len(), scene.triangles.len());
    }

    #[test]
    fn plane_constructor_builds_a_unit_frame_and_refuses_a_zero_normal() {
        let tilted = SectionClipPlane::new([0.0; 3], [0.0, 3.0, 4.0]).unwrap();
        assert!((tilted.normal[1] - 0.6).abs() < 1e-12);
        let along: f64 = (0..3).map(|i| tilted.u_axis[i] * tilted.normal[i]).sum();
        assert!(along.abs() < 1e-12);
        assert!(SectionClipPlane::new([0.0; 3], [0.0; 3]).is_none());
        assert!(SectionClipPlane::new([f64::NAN; 3], [1.0, 0.0, 0.0]).is_none());
    }
}
