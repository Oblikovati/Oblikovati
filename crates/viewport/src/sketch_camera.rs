// SPDX-License-Identifier: GPL-2.0-only
use crate::ViewportCamera;
use oblikovati_model::sketch::SketchPlane;

// Go scene.Camera.Facing at aa8297d1 uses a unit standoff below minDistance.
const MIN_STANDOFF_DISTANCE: f64 = 1e-3; // tol:camera-standoff minimum eye-target distance

impl ViewportCamera {
    /// Return a camera with the same target and scale from the isometric corner of the model axes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_viewport::ViewportCamera;
    /// let iso = ViewportCamera::default().isometric();
    /// assert_eq!(iso.up, [0., 1., 0.]);
    /// ```
    pub fn isometric(self) -> Self {
        let delta: [f64; 3] = std::array::from_fn(|axis| self.eye[axis] - self.target[axis]);
        let distance = delta.iter().map(|value| value * value).sum::<f64>().sqrt();
        let along = distance / 3f64.sqrt();
        Self {
            eye: self.target.map(|value| value + along),
            up: [0., 1., 0.],
            ..self
        }
    }

    /// Face a sketch from the viewer's current side, preserving scale and standoff.
    ///
    /// # Example
    /// ```
    /// use oblikovati_model::sketch::SketchPlane;
    /// use oblikovati_viewport::ViewportCamera;
    /// let facing = ViewportCamera::default().facing_sketch(SketchPlane::xy()).unwrap();
    /// assert_eq!(facing.up, [0., 1., 0.]);
    /// ```
    pub fn facing_sketch(self, plane: SketchPlane) -> Result<Self, String> {
        let frame = plane.recipe();
        let zero_negative = dominant_normal_component(plane.normal()) < 0.;
        facing_plane(
            self,
            plane,
            normalized_up(sketch_up(frame.x_axis, frame.y_axis)),
            zero_negative,
        )
    }

    /// Face a selected planar reference with its Y axis up.
    ///
    /// # Example
    /// ```
    /// use oblikovati_model::sketch::SketchPlane;
    /// use oblikovati_viewport::ViewportCamera;
    /// let facing = ViewportCamera::default().facing_planar_reference(SketchPlane::xy()).unwrap();
    /// assert_eq!(facing.up, [0., 1., 0.]);
    /// ```
    pub fn facing_planar_reference(self, plane: SketchPlane) -> Result<Self, String> {
        facing_plane(self, plane, plane.recipe().y_axis, false)
    }
}

fn facing_plane(
    camera: ViewportCamera,
    plane: SketchPlane,
    up: [f64; 3],
    zero_negative: bool,
) -> Result<ViewportCamera, String> {
    camera.validate()?;
    let origin = plane.recipe().origin;
    let normal = plane.normal();
    let standoff = plane_standoff(camera, origin, normal, zero_negative)?;
    let eye = std::array::from_fn(|axis| origin[axis] + normal[axis] * standoff);
    let facing = ViewportCamera {
        eye,
        target: origin,
        up,
        ..camera
    };
    facing.validate()?;
    Ok(facing)
}

/// Model Y stays up when the plane holds it, so a sketch on YZ reads as the Right view.
fn sketch_up(x_axis: [f64; 3], y_axis: [f64; 3]) -> [f64; 3] {
    const MODEL_Y: [f64; 3] = [0., 1., 0.];
    if x_axis == MODEL_Y { MODEL_Y } else { y_axis }
}

fn plane_standoff(
    camera: ViewportCamera,
    origin: [f64; 3],
    normal: [f64; 3],
    zero_negative: bool,
) -> Result<f64, String> {
    let dist = eye_distance(camera.eye, camera.target);
    let standoff = if dist < MIN_STANDOFF_DISTANCE {
        1.
    } else {
        dist
    };
    let side: f64 = (0..3)
        .map(|i| (camera.eye[i] - origin[i]) * normal[i])
        .sum();
    if !side.is_finite() {
        return Err(format!(
            "sketch camera side {side}: expected finite projection"
        ));
    }
    let negative = side < 0. || (side == 0. && zero_negative);
    Ok(if negative { -standoff } else { standoff })
}

fn eye_distance(eye: [f64; 3], target: [f64; 3]) -> f64 {
    (0..3)
        .map(|i| (eye[i] - target[i]).powi(2))
        .sum::<f64>()
        .sqrt()
}

// When the eye lies in the plane, choose the positive model-axis side for a stable view.
fn dominant_normal_component(normal: [f64; 3]) -> f64 {
    normal.into_iter().fold(0_f64, |largest, value| {
        if value.abs() > largest.abs() {
            value
        } else {
            largest
        }
    })
}

fn normalized_up(axis: [f64; 3]) -> [f64; 3] {
    let magnitude = axis.iter().map(|value| value * value).sum::<f64>().sqrt();
    axis.map(|value| value / magnitude)
}

#[cfg(test)]
#[path = "sketch_camera_tests.rs"]
mod tests;
