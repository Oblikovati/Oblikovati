// SPDX-License-Identifier: GPL-2.0-only

//! Origin planes, axes, and center point as window outlines (#4439).
//!
//! Start 2D Sketch offers these planes. Without them the window ends the plane selection at once.

use super::DesktopRuntime;
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_gui::{
    GuiAuthoringContext, GuiCommandState, GuiOriginAxis, GuiOriginPlane, GuiOriginPlaneKind,
};
use oblikovati_viewport::{ViewportCamera, ViewportPlaneFrame, ViewportScene};
use oblikovati_workspace::DocumentFiles;

/// Half the size of an origin item in an empty document, in centimeters.
const ORIGIN_REACH: f64 = 6.0;
/// An origin item goes past the model by this factor, so that its border stays visible.
const REACH_PAST_MODEL: f64 = 1.1;
/// Half the size of a plane choice, as a part of the model size in the same direction.
const CHOICE_HALF: f64 = 0.625;
/// A choice on a flat model is at least this part of the longest side, so that a click finds it.
const CHOICE_LEAST_SIDE: f64 = 0.15;

type Bounds = [[f64; 3]; 2];
type PixelOutline = [[i32; 2]; 4];

/// Lowest and highest corner of a scene; example: `scene_bounds(&scene)` is `None` without triangles.
pub(super) fn scene_bounds(scene: &ViewportScene) -> Option<Bounds> {
    let triangles = scene.triangles.iter();
    let points = triangles.flat_map(|triangle| triangle.positions.map(|p| p.map(f64::from)));
    points.fold(None, |found: Option<Bounds>, point| {
        let [low, high] = found.unwrap_or([point; 2]);
        Some([
            std::array::from_fn(|i| low[i].min(point[i])),
            std::array::from_fn(|i| high[i].max(point[i])),
        ])
    })
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Put the origin items of an open part or assembly into the state of this frame.
    pub(super) fn apply_origin_items(&self, commands: &mut GuiCommandState) {
        let has_origin = commands.authoring == GuiAuthoringContext::Part
            || commands.document_type == Some(DOCUMENT_ASSEMBLY);
        if commands.document.is_none() || !has_origin {
            return;
        }
        let screen = OriginScreen {
            camera: self.current_camera,
            extent: self.frame.pick.extent.unwrap_or_default(),
            bounds: self.frame.scene_bounds,
        };
        commands.origin_planes = screen.planes();
        commands.origin_axes = screen.axes();
        commands.origin_center = screen.pixel([0.0; 3]);
    }
}

/// The view through which the user sees the origin items.
struct OriginScreen {
    camera: ViewportCamera,
    extent: [u32; 2],
    bounds: Option<Bounds>,
}

impl OriginScreen {
    fn pixel(&self, point: [f64; 3]) -> Option<[i32; 2]> {
        self.camera.model_pixel(point, self.extent).ok().flatten()
    }

    /// The reach that covers the model on each side of the origin.
    fn automatic_reach(&self) -> f64 {
        let coordinates = self.bounds.iter().flatten().flatten();
        let farthest = coordinates.fold(0.0, |far: f64, value| far.max(value.abs()));
        (farthest * REACH_PAST_MODEL).max(ORIGIN_REACH)
    }

    fn planes(&self) -> Vec<GuiOriginPlane> {
        let frames = [
            (GuiOriginPlaneKind::Xy, ViewportPlaneFrame::xy()),
            (GuiOriginPlaneKind::Xz, ViewportPlaneFrame::xz()),
            (GuiOriginPlaneKind::Yz, ViewportPlaneFrame::yz()),
        ];
        let planes = frames.into_iter();
        planes
            .filter_map(|(kind, frame)| self.plane(kind, frame))
            .collect()
    }

    fn plane(&self, kind: GuiOriginPlaneKind, frame: ViewportPlaneFrame) -> Option<GuiOriginPlane> {
        let square = |reach: f64| self.outline(frame, [[-reach; 2], [reach; 2]]);
        let corners = square(ORIGIN_REACH)?;
        let around_model = self
            .bounds
            .and_then(|bounds| choice_rectangle(frame, bounds));
        let choice = around_model.and_then(|rectangle| self.outline(frame, rectangle));
        Some(GuiOriginPlane {
            kind,
            corners,
            automatic_corners: square(self.automatic_reach())?,
            picker_corners: choice.unwrap_or(corners),
        })
    }

    fn outline(
        &self,
        frame: ViewportPlaneFrame,
        [[left, bottom], [right, top]]: [[f64; 2]; 2],
    ) -> Option<PixelOutline> {
        let corner = |x: f64, y: f64| self.pixel(frame.to_model([x, y]).ok()?);
        Some([
            corner(left, bottom)?,
            corner(right, bottom)?,
            corner(right, top)?,
            corner(left, top)?,
        ])
    }

    fn axes(&self) -> Vec<GuiOriginAxis> {
        let reach = self.automatic_reach();
        let labels = ["X Axis", "Y Axis", "Z Axis"].into_iter().enumerate();
        labels
            .filter_map(|(axis, label)| {
                Some(GuiOriginAxis {
                    label,
                    ends: self.axis(axis, ORIGIN_REACH)?,
                    automatic_ends: self.axis(axis, reach)?,
                })
            })
            .collect()
    }

    fn axis(&self, axis: usize, reach: f64) -> Option<[[i32; 2]; 2]> {
        let end = |distance: f64| {
            let mut point = [0.0; 3];
            point[axis] = distance;
            self.pixel(point)
        };
        Some([end(-reach)?, end(reach)?])
    }
}

/// The rectangle around the model on a plane. A model that is only a point has none.
fn choice_rectangle(frame: ViewportPlaneFrame, [low, high]: Bounds) -> Option<[[f64; 2]; 2]> {
    // The up direction of XZ is -Z, thus the projected corners can change places.
    let [a, b] = [frame.to_sketch(low).ok()?, frame.to_sketch(high).ok()?];
    let size: [f64; 2] = std::array::from_fn(|i| (a[i] - b[i]).abs());
    let longest = size[0].max(size[1]);
    if longest <= 0.0 {
        return None;
    }
    let centre: [f64; 2] = std::array::from_fn(|i| f64::midpoint(a[i], b[i]));
    let half = size.map(|side| side.max(longest * CHOICE_LEAST_SIDE) * CHOICE_HALF);
    Some([
        std::array::from_fn(|i| centre[i] - half[i]),
        std::array::from_fn(|i| centre[i] + half[i]),
    ])
}
