// SPDX-License-Identifier: GPL-2.0-only
//! Pure 3D plane frame and ray-plane projection for `oblikovati-viewport` (#4308).

use oblikovati_foundation::Vec3;

/// Default unit and angular deviation limit matching `SketchPlaneOptions::default()`. // tol:angular
const DEFAULT_PLANE_DEVIATION: f64 = 1e-9;

/// Minimum view/normal cosine for UI ray-to-plane projection, matching Go aa8297d1. // tol:angular
pub const VIEWPORT_PROJECTION_MIN_NORMAL_COSINE: f64 = 1e-9;

/// Validated right-handed 3D plane frame used for viewport camera facing and projection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportPlaneFrame {
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub normal: [f64; 3],
}

impl ViewportPlaneFrame {
    /// Construct and validate a right-handed plane frame from origin and unit perpendicular axes.
    ///
    /// Example: `ViewportPlaneFrame::new([0.; 3], [1., 0., 0.], [0., 1., 0.])?`
    pub fn new(origin: [f64; 3], x_axis: [f64; 3], y_axis: [f64; 3]) -> Result<Self, String> {
        require_finite(&origin, "origin")?;
        require_unit_axis(x_axis)?;
        require_unit_axis(y_axis)?;
        require_perpendicular(x_axis, y_axis)?;
        let normal = unit_normal(x_axis, y_axis)?;
        Ok(Self {
            origin,
            x_axis,
            y_axis,
            normal,
        })
    }

    /// Construct a plane frame from already-validated axes and normal (e.g. from `SketchPlane`).
    ///
    /// Example: `ViewportPlaneFrame::from_axes([0.; 3], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.])`
    pub const fn from_axes(
        origin: [f64; 3],
        x_axis: [f64; 3],
        y_axis: [f64; 3],
        normal: [f64; 3],
    ) -> Self {
        Self {
            origin,
            x_axis,
            y_axis,
            normal,
        }
    }

    /// Origin XY plane (`+X` right, `+Y` up, `+Z` normal); example: `ViewportPlaneFrame::xy()`.
    pub const fn xy() -> Self {
        Self::from_axes([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
    }

    /// Origin XZ plane (`+X` right, `-Z` up, `+Y` normal); example: `ViewportPlaneFrame::xz()`.
    pub const fn xz() -> Self {
        Self::from_axes([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0])
    }

    /// Origin YZ plane (`+Y` right, `+Z` up, `+X` normal); example: `ViewportPlaneFrame::yz()`.
    pub const fn yz() -> Self {
        Self::from_axes([0.0; 3], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
    }

    /// Compare exact binary64 bits of origin and axes for projection cache reuse.
    ///
    /// Example: `a.same_bits(b)`
    pub fn same_bits(self, other: Self) -> bool {
        same_vec_bits(self.origin, other.origin)
            && same_vec_bits(self.x_axis, other.x_axis)
            && same_vec_bits(self.y_axis, other.y_axis)
    }

    /// Map a 2D plane point into 3D model working units; example: `plane.to_model([2.0, 3.0])?`.
    pub fn to_model(self, point: [f64; 2]) -> Result<[f64; 3], String> {
        require_finite(&point, "sketch point")?;
        let result = std::array::from_fn(|axis| {
            (self.origin[axis] + point[0] * self.x_axis[axis]) + point[1] * self.y_axis[axis]
        });
        require_finite(&result, "model point result")?;
        Ok(result)
    }

    /// Orthogonally project a 3D model point into 2D plane coordinates; example: `plane.to_sketch([2.0, 3.0, 0.0])?`.
    pub fn to_sketch(self, point: [f64; 3]) -> Result<[f64; 2], String> {
        require_finite(&point, "model point")?;
        let offset = std::array::from_fn(|axis| point[axis] - self.origin[axis]);
        require_finite(&offset, "model displacement")?;
        let result = [
            Vec3::dot(offset, self.x_axis),
            Vec3::dot(offset, self.y_axis),
        ];
        require_finite(&result, "sketch point result")?;
        Ok(result)
    }

    /// Intersect an unbounded camera ray with this plane; edge-on rays return `Ok(None)`.
    ///
    /// Example: `ViewportPlaneFrame::xy().project_ray([0., 0., 20.], [0., 0., -1.], VIEWPORT_PROJECTION_MIN_NORMAL_COSINE)?`
    pub fn project_ray(
        self,
        ray_origin: [f64; 3],
        ray_direction: [f64; 3],
        min_normal_cosine: f64,
    ) -> Result<Option<[f64; 2]>, String> {
        validate_projection_inputs(ray_origin, ray_direction, min_normal_cosine)?;
        let n_hat = unit_direction(self.normal)?;
        let d_hat = unit_direction(ray_direction)?;
        let denom = Vec3::dot(d_hat, n_hat);
        if !denom.is_finite() || denom.abs() <= min_normal_cosine {
            return Ok(None);
        }
        let t = ray_intersection_t(self.origin, ray_origin, ray_direction, n_hat, denom)?;
        let hit = Vec3::add(ray_origin, Vec3::scale(d_hat, t));
        self.to_sketch(hit).map(Some)
    }
}

fn ray_intersection_t(
    plane_origin: [f64; 3],
    ray_origin: [f64; 3],
    ray_direction: [f64; 3],
    n_hat: [f64; 3],
    denom: f64,
) -> Result<f64, String> {
    let t = Vec3::dot(Vec3::sub(plane_origin, ray_origin), n_hat) / denom;
    if !t.is_finite() {
        return Err(format!(
            "sketch projection line {ray_origin:?}/{ray_direction:?}: non-finite ray intersection parameter {t}"
        ));
    }
    Ok(t)
}

fn validate_projection_inputs(
    origin: [f64; 3],
    direction: [f64; 3],
    cosine: f64,
) -> Result<(), String> {
    if origin.into_iter().chain(direction).any(|v| !v.is_finite())
        || !cosine.is_finite()
        || cosine <= 0.0
        || cosine > 1.0
    {
        return Err(format!(
            "sketch projection origin {origin:?}, direction {direction:?}, cosine {cosine}: expected finite coordinates and 0 < cosine <= 1"
        ));
    }
    Ok(())
}

fn require_finite<const N: usize>(values: &[f64; N], field: &str) -> Result<(), String> {
    if !values.iter().all(|value| value.is_finite()) {
        return Err(format!(
            "sketch plane {field} {values:?}: expected {N} finite working-unit components"
        ));
    }
    Ok(())
}

fn vector_length(v: [f64; 3]) -> f64 {
    v[0].hypot(v[1]).hypot(v[2])
}

fn require_unit_axis(axis: [f64; 3]) -> Result<(), String> {
    require_finite(&axis, "axis")?;
    let length = vector_length(axis);
    if (length - 1.0).abs() > DEFAULT_PLANE_DEVIATION {
        return Err(format!(
            "sketch plane axis {axis:?} length {length:?}: expected a unit axis with deviation at most {DEFAULT_PLANE_DEVIATION:?}"
        ));
    }
    Ok(())
}

fn require_perpendicular(x_axis: [f64; 3], y_axis: [f64; 3]) -> Result<(), String> {
    let x_len = vector_length(x_axis);
    let y_len = vector_length(y_axis);
    let dot = Vec3::dot(x_axis.map(|v| v / x_len), y_axis.map(|v| v / y_len));
    if dot.abs() > DEFAULT_PLANE_DEVIATION {
        return Err(format!(
            "sketch plane axes {x_axis:?}, {y_axis:?} dot {dot:?}: expected perpendicular unit axes"
        ));
    }
    Ok(())
}

fn unit_normal(x_axis: [f64; 3], y_axis: [f64; 3]) -> Result<[f64; 3], String> {
    let cross = Vec3::cross(x_axis, y_axis);
    let length = vector_length(cross);
    if !length.is_finite() || length == 0.0 {
        return Err(format!(
            "sketch plane axes {x_axis:?}, {y_axis:?} cross length {length:?}: expected a finite positive length"
        ));
    }
    Ok(cross.map(|v| if v == 0.0 { 0.0 } else { v / length }))
}

fn unit_direction(direction: [f64; 3]) -> Result<[f64; 3], String> {
    let length = vector_length(direction);
    if !length.is_finite() || length == 0.0 {
        return Err(format!(
            "sketch projection direction {direction:?}: expected a usable nonzero direction"
        ));
    }
    let unit = direction.map(|v| v / length);
    if unit.iter().any(|v| !v.is_finite()) || unit == [0.0; 3] {
        return Err(format!(
            "sketch projection direction {direction:?}: expected representable unit direction"
        ));
    }
    Ok(unit)
}

fn same_vec_bits(left: [f64; 3], right: [f64; 3]) -> bool {
    left.into_iter()
        .zip(right)
        .all(|(a, b)| a.to_bits() == b.to_bits())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_frame_round_trips_and_projects_rays() {
        let plane =
            ViewportPlaneFrame::new([1.0, 2.0, 3.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]).unwrap();
        let model = plane.to_model([4.0, -5.0]).unwrap();
        assert_eq!(model, [5.0, -3.0, 3.0]);
        assert_eq!(plane.to_sketch(model).unwrap(), [4.0, -5.0]);
        let hit = plane
            .project_ray(
                [5.0, -3.0, 20.0],
                [0.0, 0.0, -1.0],
                VIEWPORT_PROJECTION_MIN_NORMAL_COSINE,
            )
            .unwrap()
            .unwrap();
        assert!((hit[0] - 4.0).abs() < 1e-12);
        assert!((hit[1] + 5.0).abs() < 1e-12);
        let parallel = plane
            .project_ray(
                [0.0, 0.0, 5.0],
                [1.0, 0.0, 0.0],
                VIEWPORT_PROJECTION_MIN_NORMAL_COSINE,
            )
            .unwrap();
        assert!(parallel.is_none());
    }
}
