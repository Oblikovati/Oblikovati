// SPDX-License-Identifier: GPL-2.0-only
//! Apply the live clipping planes of `view.setClippingPlanes` to the display scene.

use super::DesktopRuntime;
use oblikovati_viewport::{ClippedScene, SectionClipPlane, clip_scene_with_planes};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Clip the scene that the stored Section View leaves.
    pub(super) fn clip_scene_for_live_planes(&self, sectioned: ClippedScene) -> ClippedScene {
        let planes = self.live_clip_planes();
        if planes.is_empty() {
            return sectioned;
        }
        let (view, _) = self.workspace.live_clipping();
        let mut clipped = clip_scene_with_planes(&sectioned.scene, &planes, view.cap_visible);
        clipped.defects.extend(sectioned.defects);
        clipped
    }

    /// The active planes with `flipped` applied; `dot(p - origin, normal) > 0` is removed.
    pub(super) fn live_clip_planes(&self) -> Vec<SectionClipPlane> {
        let (view, _) = self.workspace.live_clipping();
        let planes = view.planes.iter().flatten();
        planes
            .filter_map(|plane| {
                let side = if plane.flipped { -1.0 } else { 1.0 };
                let (o, n) = (&plane.origin, &plane.normal);
                // The wire handler already refused each plane without a unit normal.
                SectionClipPlane::new([o.x, o.y, o.z], [side * n.x, side * n.y, side * n.z])
            })
            .collect()
    }
}
