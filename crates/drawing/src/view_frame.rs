// SPDX-License-Identifier: GPL-2.0-only
//! The one frame of a drawing view: which model direction the sheet shows to the right and upward.
//!
//! The projection, the shaded facets, the sections, and the auxiliary views all read it. With a
//! table of its own in each of them, all views were mirror images of the model.
use crate::{
    model::{AuxiliaryProjectionFrame, DrawingBaseViewDefinition},
    tolerances::NORM_EPS,
};
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation,
};
use oblikovati_foundation::PlanarWindow;

/// A right-handed frame: `right` x `up` = `toward_viewer`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ViewFrame {
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub toward_viewer: [f64; 3],
}

impl ViewFrame {
    /// The frame as the sheet shows it, thus with the rotation of the view.
    pub(crate) fn of_view(view: &DrawingBaseViewDefinition) -> Result<Self, String> {
        let upright = match view.auxiliary_frame {
            Some(saved) => Self::from_saved(saved),
            None => Self::standard(view.orientation)?,
        };
        Ok(upright.turned(view.rotation_deg))
    }

    /// Turn the image counterclockwise; the frame itself turns clockwise under it.
    fn turned(self, deg: f64) -> Self {
        let (sin, cos) = exact_sin_cos(deg);
        Self {
            right: self.direction([cos, -sin]),
            up: self.direction([sin, cos]),
            ..self
        }
    }

    pub(crate) fn standard(orientation: BaseViewOrientation) -> Result<Self, String> {
        let (toward_viewer, right) = match orientation {
            BASE_VIEW_FRONT => ([0., -1., 0.], [1., 0., 0.]),
            BASE_VIEW_BACK => ([0., 1., 0.], [-1., 0., 0.]),
            BASE_VIEW_TOP => ([0., 0., 1.], [1., 0., 0.]),
            BASE_VIEW_BOTTOM => ([0., 0., -1.], [1., 0., 0.]),
            BASE_VIEW_RIGHT => ([1., 0., 0.], [0., 1., 0.]),
            BASE_VIEW_LEFT => ([-1., 0., 0.], [0., -1., 0.]),
            BASE_VIEW_ISO => ([1., -1., 1.], [1., 1., 0.]),
            other => {
                return Err(format!(
                    "view orientation {other:?}: expected a standard orientation"
                ));
            }
        };
        Ok(Self::new(toward_viewer, right))
    }

    pub(crate) fn new(toward_viewer: [f64; 3], right: [f64; 3]) -> Self {
        let toward_viewer = normalize(toward_viewer);
        let right = normalize(right);
        Self {
            right,
            up: normalize(cross(toward_viewer, right)),
            toward_viewer,
        }
    }

    /// Saved documents keep the direction that the sheet shows to the LEFT. A change of the sign in
    /// the file would turn the auxiliary views and the sections of existing drawings upside down.
    pub(crate) fn from_saved(saved: AuxiliaryProjectionFrame) -> Self {
        Self::new(saved.normal, saved.x_direction.map(|value| -value))
    }

    pub(crate) fn to_saved(self) -> AuxiliaryProjectionFrame {
        AuxiliaryProjectionFrame {
            normal: self.toward_viewer,
            // `0. -` and not a negation: a file must not contain `-0`.
            x_direction: self.right.map(|value| 0. - value),
        }
    }

    /// The model direction of a direction on the sheet.
    pub(crate) fn direction(&self, [x, y]: [f64; 2]) -> [f64; 3] {
        std::array::from_fn(|axis| x * self.right[axis] + y * self.up[axis])
    }

    /// The position of a model vector on the view plane, and its height toward the viewer.
    pub(crate) fn coordinates(&self, vector: [f64; 3]) -> [f64; 3] {
        [self.right, self.up, self.toward_viewer].map(|axis| dot(vector, axis))
    }
}

/// The map from the view plane (model centimetres, y up) to the sheet (millimetres, y up).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SheetPlacement {
    center_mm: [f64; 2],
    scale_mm: f64,
}

impl SheetPlacement {
    pub(crate) fn of_view(view: &DrawingBaseViewDefinition) -> Self {
        Self {
            center_mm: [view.center_x_mm, view.center_y_mm],
            scale_mm: view.scale * 10.0,
        }
    }

    pub(crate) fn place(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [
            self.center_mm[0] + x * self.scale_mm,
            self.center_mm[1] + y * self.scale_mm,
        ]
    }

    /// Sheet millimetres from the centre of the view to the view plane.
    pub(crate) fn point_at_center_offset(&self, offset: [f64; 2]) -> [f64; 2] {
        offset.map(|value| value / self.scale_mm)
    }

    pub(crate) fn window_point_at_center_offset(&self, window: PlanarWindow) -> PlanarWindow {
        window.scaled(1.0 / self.scale_mm, [0.0; 2])
    }
}

/// A quarter turn must keep horizontal and vertical lines exact.
fn exact_sin_cos(deg: f64) -> (f64, f64) {
    match deg.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        other => other.to_radians().sin_cos(),
    }
}

pub(crate) fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|axis| a[axis] - b[axis])
}

pub(crate) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A vector without a length has no direction; the result is +Z, as the facet code expects.
pub(crate) fn normalize(v: [f64; 3]) -> [f64; 3] {
    let length = dot(v, v).sqrt();
    if length <= NORM_EPS {
        return [0., 0., 1.];
    }
    v.map(|value| value / length)
}
