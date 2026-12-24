// SPDX-License-Identifier: GPL-2.0-only
//! The position on the screen of a point of a sketch, from the live camera (#4401).

use oblikovati_api::{
    types::{ORTHOGRAPHIC_PROJECTION, Point, Vector},
    wire::{CameraView, SketchCoordinateFrameView},
};

pub(super) type Pixel = [f64; 2];
type Space = [f64; 3];

/// The camera, the sketch plane, and the window of one click.
pub(super) struct SketchView {
    eye: Space,
    right: Space,
    up: Space,
    forward: Space,
    distance: f64,
    units_per_pixel: f64,
    perspective: bool,
    window: [f64; 4],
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
        let eye = point(&camera.eye);
        let line_of_sight = minus(point(&camera.target), eye);
        let distance = dot(line_of_sight, line_of_sight).sqrt();
        let forward = unit(line_of_sight, "view direction")?;
        let right = unit(cross(forward, vector(&camera.up)), "right of the camera")?;
        let window = window.map(f64::from);
        Ok(Self {
            eye,
            right,
            up: cross(right, forward),
            forward,
            distance,
            units_per_pixel: 2.0 * distance * (camera.fov * 0.5).tan() / window[3],
            perspective: camera.projection != ORTHOGRAPHIC_PROJECTION,
            window,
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
        let from_eye = minus(model, self.eye);
        let depth = dot(from_eye, self.forward);
        if self.perspective && depth <= 0.0 {
            return None;
        }
        let shrink = if self.perspective {
            self.distance / depth
        } else {
            1.0
        };
        let scale = shrink / self.units_per_pixel;
        let [left, top, width, height] = self.window;
        Some([
            left + width * 0.5 + dot(from_eye, self.right) * scale,
            top + height * 0.5 - dot(from_eye, self.up) * scale,
        ])
    }

    pub(super) fn window(&self) -> [f64; 4] {
        self.window
    }
}

fn point(at: &Point) -> Space {
    [at.x, at.y, at.z]
}

fn vector(along: &Vector) -> Space {
    [along.x, along.y, along.z]
}

fn triple(values: &Option<Vec<f64>>, name: &str) -> Result<Space, String> {
    let values = values.as_deref().unwrap_or_default();
    let count = values.len();
    <Space>::try_from(values).map_err(|_| format!("{name}: expected 3 numbers, got {count}"))
}

fn unit(value: Space, name: &str) -> Result<Space, String> {
    let length = dot(value, value).sqrt();
    if length > 0.0 && length.is_finite() {
        return Ok(value.map(|part| part / length));
    }
    Err(format!("{name}: expected a direction, got {value:?}"))
}

fn minus(a: Space, b: Space) -> Space {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: Space, b: Space) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn cross(a: Space, b: Space) -> Space {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
