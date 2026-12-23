// SPDX-License-Identifier: GPL-2.0-only
//! Apply the live clipping planes of `view.setClippingPlanes` to the display scene.

use super::DesktopRuntime;
use oblikovati_api::types::SectionPlane;
use oblikovati_viewport::{SectionClipPlane, ViewportScene, clip_scene_with_planes};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Clip the scene after the stored Section View, so that both can be active together.
    pub(super) fn clip_scene_for_live_planes(&self, scene: ViewportScene) -> ViewportScene {
        let planes = self.live_clip_planes();
        if planes.is_empty() {
            return scene;
        }
        let (view, _) = self.workspace.live_clipping();
        clip_scene_with_planes(&scene, &planes, view.cap_visible)
    }

    /// Cut the scene with the section planes of the active design view of the assembly (#4428).
    pub(super) fn clip_scene_for_design_view(&self, scene: ViewportScene) -> ViewportScene {
        let planes = self.design_view_planes();
        if planes.is_empty() {
            return scene;
        }
        clip_scene_with_planes(&scene, &planes, true)
    }

    pub(super) fn design_view_planes(&self) -> Vec<SectionClipPlane> {
        let sections = self.workspace.design_view_sections().iter();
        sections.filter_map(clip_plane).collect()
    }

    /// The active planes with `flipped` applied; `dot(p - origin, normal) > 0` is removed.
    pub(super) fn live_clip_planes(&self) -> Vec<SectionClipPlane> {
        let (view, _) = self.workspace.live_clipping();
        let planes = view.planes.iter().flatten();
        planes.filter_map(clip_plane).collect()
    }
}

/// The wire handlers already refused each plane without a unit normal.
fn clip_plane(plane: &SectionPlane) -> Option<SectionClipPlane> {
    let side = if plane.flipped { -1.0 } else { 1.0 };
    let (o, n) = (&plane.origin, &plane.normal);
    SectionClipPlane::new([o.x, o.y, o.z], [side * n.x, side * n.y, side * n.z])
}
