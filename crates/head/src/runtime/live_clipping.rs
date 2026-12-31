// SPDX-License-Identifier: GPL-2.0-only
//! Apply the live clipping planes of `view.setClippingPlanes` to the display scene.

use super::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::{
    types::{Point, SectionPlane, Vector},
    wire::{METHOD_VIEW_SET_CLIPPING_PLANES, SetClippingPlanesArgs},
};
use oblikovati_viewport::{ClippedScene, SectionClipPlane, clip_scene_with_planes};
use oblikovati_workspace::DocumentFiles;

pub(super) const SLICE_GRAPHICS: &str = "View.SliceGraphics";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Slice Graphics hides the part of the model between the user and the plane of the open sketch.
    /// The same command shows it again.
    pub(super) fn toggle_slice_graphics(&mut self) -> Result<(), String> {
        if self.frame.slices_graphics {
            self.end_slice_graphics()?;
        } else {
            let plane = self.slice_plane()?;
            self.set_clipping(Some(vec![plane]))?;
            self.frame.slices_graphics = true;
        }
        self.sync_display_from_workspace()?;
        self.status_message = "Ready".into();
        Ok(())
    }

    /// The slice is only for the time that the sketch is open.
    pub(super) fn end_slice_graphics(&mut self) -> Result<(), String> {
        if std::mem::take(&mut self.frame.slices_graphics) {
            self.set_clipping(None)?;
        }
        Ok(())
    }

    pub(super) fn set_clipping(&mut self, planes: Option<Vec<SectionPlane>>) -> Result<(), String> {
        let args = SetClippingPlanesArgs {
            planes,
            cap_visible: true,
        };
        let request = WireRequest::new(METHOD_VIEW_SET_CLIPPING_PLANES, &args)?;
        self.request_reply(&request).map(|_| ())
    }

    /// The plane of the open sketch, with its normal to the side of the user.
    fn slice_plane(&mut self) -> Result<SectionPlane, String> {
        let axes = self.workspace.edited_sketch_axes();
        let axes = axes.map_err(|_| "Slice Graphics: expected an open 2D sketch".to_owned());
        let [origin, x_axis, y_axis] = axes?;
        let eye = self.current_camera.eye;
        let normal = facing_normal([x_axis, y_axis], [0, 1, 2].map(|i| eye[i] - origin[i]));
        Ok(SectionPlane {
            origin: Point {
                x: origin[0],
                y: origin[1],
                z: origin[2],
            },
            normal: Vector {
                x: normal[0],
                y: normal[1],
                z: normal[2],
            },
            flipped: false,
        })
    }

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

fn facing_normal([a, b]: [[f64; 3]; 2], to_eye: [f64; 3]) -> [f64; 3] {
    let normal = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let toward: f64 = normal.iter().zip(to_eye).map(|(n, e)| n * e).sum();
    if toward < 0.0 {
        normal.map(|part| -part)
    } else {
        normal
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
