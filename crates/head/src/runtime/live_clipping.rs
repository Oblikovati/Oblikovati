// SPDX-License-Identifier: GPL-2.0-only
//! Apply the live clipping planes of `view.setClippingPlanes` to the display scene.

use super::DesktopRuntime;
use oblikovati_api::types::SectionPlane;
use oblikovati_viewport::{ClippedScene, SectionClipPlane, clip_scene_with_planes};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Clip the scene that the stored Section View leaves.
    pub(super) fn clip_scene_for_live_planes(&self, sectioned: ClippedScene) -> ClippedScene {
        let (view, _) = self.workspace.live_clipping();
        clip_again(sectioned, &self.live_clip_planes(), view.cap_visible)
    }

    /// Cut the scene with the section planes of the active design view of the assembly (#4428).
    pub(super) fn clip_scene_for_design_view(&self, sectioned: ClippedScene) -> ClippedScene {
        clip_again(sectioned, &self.design_view_planes(), true)
    }

    pub(super) fn design_view_planes(&self) -> Vec<SectionClipPlane> {
        let sections = self.workspace.design_view_sections();
        sections.iter().filter_map(clip_plane).collect()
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

/// Cut a scene that has a cut already; the defects of both cuts stay.
fn clip_again(before: ClippedScene, planes: &[SectionClipPlane], caps: bool) -> ClippedScene {
    if planes.is_empty() {
        return before;
    }
    let mut clipped = clip_scene_with_planes(&before.scene, planes, caps);
    clipped.defects.extend(before.defects);
    clipped
}
