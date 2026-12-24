// SPDX-License-Identifier: GPL-2.0-only
//! The position on the screen of a point of a sketch, from the live camera (#4401).

pub(super) use crate::steps::camera_view::Pixel;
use crate::steps::camera_view::{ScreenCamera, Space};
use oblikovati_api::wire::{CameraView, SketchCoordinateFrameView};

/// The camera and the sketch plane of one click.
pub(super) struct SketchView {
    camera: ScreenCamera,
    origin: Space,
    axes: [Space; 2],
}

impl SketchView {
    /// `window` is the left, the top, the width, and the height of the window on the screen.
    ///
    /// # Example
    /// `SketchView::new(&camera, &frame, [0, 0, 1280, 720])?.pixel([1.0, 0.0])`
    pub(super) fn new(
        camera: &CameraView,
        frame: &SketchCoordinateFrameView,
        window: [i16; 4],
    ) -> Result<Self, String> {
        Ok(Self {
            camera: ScreenCamera::new(camera, window)?,
            origin: triple(&frame.origin, "sketch origin")?,
            axes: [
                triple(&frame.x_axis, "sketch X axis")?,
                triple(&frame.y_axis, "sketch Y axis")?,
            ],
        })
    }

    /// The screen position of the sketch point `at`, in centimetres of the sketch plane.
    /// A point behind the camera has none.
    pub(super) fn pixel(&self, at: [f64; 2]) -> Option<Pixel> {
        let [x, y] = self.axes;
        let model: Space = std::array::from_fn(|i| self.origin[i] + x[i] * at[0] + y[i] * at[1]);
        self.camera.pixel(model)
    }

    pub(super) fn window(&self) -> [f64; 4] {
        self.camera.window()
    }
}

fn triple(values: &Option<Vec<f64>>, name: &str) -> Result<Space, String> {
    let values = values.as_deref().unwrap_or_default();
    let count = values.len();
    <Space>::try_from(values).map_err(|_| format!("{name}: expected 3 numbers, got {count}"))
}
