// SPDX-License-Identifier: GPL-2.0-only
//! Live viewport clipping by up to six independent planes (`view.setClippingPlanes`).
//!
//! Section View (`section_clip`) combines at most two planes by mode and always draws caps. Here
//! each plane removes its own side, the caps are optional, and no plane is moved off a face.
use crate::ViewportScene;
use crate::section_clip::{ClippedScene, SectionClipPlane, build_cap_triangles, keep_inside};

/// Remove the part of `scene` on the normal side of each plane, and close the cuts when
/// `cap_visible` is true. Example: `clip_scene_with_planes(&scene, &[plane], true).scene`.
pub fn clip_scene_with_planes(
    scene: &ViewportScene,
    planes: &[SectionClipPlane],
    cap_visible: bool,
) -> ClippedScene {
    let inside = |triangles: &[_], planes: &[SectionClipPlane]| {
        planes
            .iter()
            .fold(triangles.to_vec(), |kept, plane| keep_inside(&kept, *plane))
    };
    let mut triangles = inside(&scene.triangles, planes);
    let mut defects = Vec::new();
    let capped = if cap_visible { planes } else { &[] };
    for (index, plane) in capped.iter().enumerate() {
        let (caps, missing) = build_cap_triangles(&scene.triangles, *plane);
        let caps = inside(&caps, &planes[..index]);
        triangles.extend(inside(&caps, &planes[index + 1..]));
        defects.extend(missing);
    }
    ClippedScene {
        scene: ViewportScene {
            background: scene.background,
            triangles,
        },
        defects,
    }
}

#[cfg(test)]
#[path = "live_clipping_tests.rs"]
mod tests;
