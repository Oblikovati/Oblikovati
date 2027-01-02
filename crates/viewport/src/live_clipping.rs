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
    let mut triangles = keep_inside_all(&scene.triangles, planes);
    let defects = if cap_visible {
        append_plane_caps(&scene.triangles, planes, &mut triangles)
    } else {
        Vec::new()
    };
    let scene = ViewportScene {
        background: scene.background,
        dotted_faces: scene.dotted_faces.clone(),
        edge_colors: scene.edge_colors.clone(),
        triangles,
    };
    ClippedScene { scene, defects }
}

fn keep_inside_all(
    triangles: &[crate::ViewportTriangle],
    planes: &[SectionClipPlane],
) -> Vec<crate::ViewportTriangle> {
    planes
        .iter()
        .fold(triangles.to_vec(), |kept, plane| keep_inside(&kept, *plane))
}

fn append_plane_caps(
    whole: &[crate::ViewportTriangle],
    planes: &[SectionClipPlane],
    out: &mut Vec<crate::ViewportTriangle>,
) -> Vec<oblikovati_foundation::Defect> {
    let mut defects = Vec::new();
    for (index, plane) in planes.iter().enumerate() {
        let (caps, missing) = build_cap_triangles(whole, *plane);
        let caps = keep_inside_all(&caps, &planes[..index]);
        out.extend(keep_inside_all(&caps, &planes[index + 1..]));
        defects.extend(missing);
    }
    defects
}

#[cfg(test)]
#[path = "live_clipping_tests.rs"]
mod tests;
