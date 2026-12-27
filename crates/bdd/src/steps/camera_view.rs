// SPDX-License-Identifier: GPL-2.0-only
//! The position on the screen of a point of the model, from the live camera (#4401, #4432).

use oblikovati_api::{
    types::{ORTHOGRAPHIC_PROJECTION, Point, Vector},
    wire::CameraView,
};

pub(crate) type Pixel = [f64; 2];
pub(crate) type Space = [f64; 3];

/// The camera and the window of one click.
pub(crate) struct ScreenCamera {
    eye: Space,
    right: Space,
    up: Space,
    forward: Space,
    distance: f64,
    units_per_pixel: f64,
    perspective: bool,
    window: [f64; 4],
}

impl ScreenCamera {
    /// `window` is the left, the top, the width, and the height of the window on the screen.
    ///
    /// # Example
    /// `ScreenCamera::new(&camera, [0, 0, 1280, 720])?.pixel([1.0, 0.0, 0.0])`
    pub(crate) fn new(camera: &CameraView, window: [i16; 4]) -> Result<Self, String> {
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
        })
    }

    /// The screen position of a model point in centimetres. A point behind the camera has none.
    pub(crate) fn pixel(&self, model: Space) -> Option<Pixel> {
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

    /// The start and the direction of the line of sight through a model point. It starts well
    /// before the model, because an orthographic eye can be inside a body.
    pub(crate) fn sight(&self, model: Space) -> [Space; 2] {
        if self.perspective {
            return [self.eye, minus(model, self.eye)];
        }
        let back = 10.0 * self.distance;
        let start = std::array::from_fn(|i| model[i] - self.forward[i] * back);
        [start, self.forward]
    }

    pub(crate) fn window(&self) -> [f64; 4] {
        self.window
    }
}

fn point(at: &Point) -> Space {
    [at.x, at.y, at.z]
}

fn vector(along: &Vector) -> Space {
    [along.x, along.y, along.z]
}

pub(crate) fn unit(value: Space, name: &str) -> Result<Space, String> {
    let length = dot(value, value).sqrt();
    if length > 0.0 && length.is_finite() {
        return Ok(value.map(|part| part / length));
    }
    Err(format!("{name}: expected a direction, got {value:?}"))
}

fn minus(a: Space, b: Space) -> Space {
    std::array::from_fn(|i| a[i] - b[i])
}

pub(crate) fn dot(a: Space, b: Space) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

pub(crate) fn cross(a: Space, b: Space) -> Space {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
