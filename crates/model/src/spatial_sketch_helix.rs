// SPDX-License-Identifier: GPL-2.0-only
//! Parametric 3D helical curve geometry owned by a spatial sketch (#3918).
use crate::sketch::SketchEntityId;
use std::f64::consts::{FRAC_PI_2, TAU};

/// A 3D helical curve defined by an axis segment, start point, and Pitch-and-Revolution parameters.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchHelix {
    pub id: SketchEntityId,
    pub axis_start: [f64; 3],
    pub axis_end: [f64; 3],
    pub start_point: [f64; 3],
    /// Helix pitch diameter in document working length units (cm).
    pub diameter: f64,
    /// Axial pitch per revolution in document working length units (cm).
    pub pitch: f64,
    /// Number of full or fractional turns (must be strictly positive).
    pub revolutions: f64,
    /// Cone half-angle in radians (`0.0` for a cylindrical helix).
    #[serde(default)]
    pub taper_radians: f64,
    /// Whether the helical curve is toggled to construction geometry.
    #[serde(default)]
    pub construction: bool,
    /// Optional start and end point entity IDs owned by the parent spatial sketch.
    #[serde(default)]
    pub endpoints: Option<[SketchEntityId; 2]>,
}

/// Orthonormal frame `(foot, u, v, axis)` for evaluating a 3D helix.
#[derive(Clone, Copy, Debug)]
pub struct HelixFrame {
    pub foot: [f64; 3],
    pub u: [f64; 3],
    pub v: [f64; 3],
    pub axis: [f64; 3],
}

impl SpatialSketchHelix {
    /// Validate finiteness, axis length, radial separation, and positive parameters.
    /// Example: `helix.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial helix {:?}: expected a nonzero identity",
                self.id
            ));
        }
        let coords = [self.axis_start, self.axis_end, self.start_point];
        if coords.iter().flatten().any(|v| !v.is_finite()) {
            return Err(format!(
                "spatial helix {:?}: expected finite axis and start coordinates",
                self.id
            ));
        }
        if !self.diameter.is_finite() || self.diameter <= 0.0 {
            return Err(format!(
                "spatial helix {:?} diameter {}: expected a finite positive length",
                self.id, self.diameter
            ));
        }
        if !self.pitch.is_finite() || self.pitch <= 0.0 {
            return Err(format!(
                "spatial helix {:?} pitch {}: expected a finite positive length",
                self.id, self.pitch
            ));
        }
        if !self.revolutions.is_finite() || self.revolutions <= 0.0 {
            return Err(format!(
                "spatial helix {:?} revolutions {}: expected a finite positive count",
                self.id, self.revolutions
            ));
        }
        if !self.taper_radians.is_finite() || self.taper_radians.abs() >= FRAC_PI_2 {
            return Err(format!(
                "spatial helix {:?} taper {}: expected an angle strictly between -90 and 90 deg",
                self.id,
                self.taper_radians.to_degrees()
            ));
        }
        let end_radius =
            self.diameter * 0.5 + self.pitch * self.revolutions * self.taper_radians.tan();
        if !end_radius.is_finite() || end_radius <= 1e-7 {
            return Err(format!(
                "spatial helix {:?}: taper collapses end radius to {end_radius}",
                self.id
            ));
        }
        self.frame().map(|_| ())
    }

    /// Compare authored fields by exact bit representation; example: `a.same_recipe(&b)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && same_vec3(self.axis_start, other.axis_start)
            && same_vec3(self.axis_end, other.axis_end)
            && same_vec3(self.start_point, other.start_point)
            && self.diameter.to_bits() == other.diameter.to_bits()
            && self.pitch.to_bits() == other.pitch.to_bits()
            && self.revolutions.to_bits() == other.revolutions.to_bits()
            && self.taper_radians.to_bits() == other.taper_radians.to_bits()
            && self.construction == other.construction
            && self.endpoints == other.endpoints
    }

    /// Compute a default radial start point perpendicular to `[axis_start, axis_end]` at `diameter / 2`.
    pub fn default_start_point(
        axis_start: [f64; 3],
        axis_end: [f64; 3],
        diameter: f64,
    ) -> Option<[f64; 3]> {
        let axis_vec = sub3(axis_end, axis_start);
        let axis_len = norm3(axis_vec);
        if !axis_len.is_finite() || axis_len <= 1e-9 || !diameter.is_finite() || diameter <= 0.0 {
            return None;
        }
        let axis = scale3(axis_vec, 1.0 / axis_len);
        let ref_vec = if axis[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let radial = cross3(axis, ref_vec);
        let r_len = norm3(radial);
        if !r_len.is_finite() || r_len <= 1e-9 {
            return None;
        }
        Some(add3(axis_start, scale3(radial, (diameter * 0.5) / r_len)))
    }

    /// 3D anchor position for the helix diameter annotation text.
    pub fn diameter_annotation_position(&self) -> Option<[f64; 3]> {
        let f = self.frame().ok()?;
        let r = self.diameter * 0.5;
        let mid_rise = self.pitch * self.revolutions * 0.5;
        Some(add3(
            add3(f.foot, scale3(f.axis, mid_rise)),
            scale3(f.u, r + 0.45),
        ))
    }

    /// Display label for the helix diameter annotation in millimeters.
    pub fn diameter_display_label(&self) -> String {
        let mm = self.diameter * 10.0;
        let rounded = (mm * 1000.0).round() / 1000.0;
        if (rounded - rounded.round()).abs() < 1e-6 {
            format!("Ø{} mm", rounded.round() as i64)
        } else {
            format!("Ø{rounded:.3} mm")
        }
    }

    /// Compute the orthonormal cylindrical frame anchored at the projection of `start_point`.
    /// Example: `let frame = helix.frame()?;`.
    pub fn frame(&self) -> Result<HelixFrame, String> {
        let axis_vec = sub3(self.axis_end, self.axis_start);
        let axis_len = norm3(axis_vec);
        if !axis_len.is_finite() || axis_len <= 1e-9 {
            return Err(format!(
                "spatial helix {:?}: expected distinct axis start and end points",
                self.id
            ));
        }
        let axis = scale3(axis_vec, 1.0 / axis_len);
        let rel = sub3(self.start_point, self.axis_start);
        let along = dot3(rel, axis);
        let foot = add3(self.axis_start, scale3(axis, along));
        let radial = sub3(self.start_point, foot);
        let r_len = norm3(radial);
        if !r_len.is_finite() || r_len <= 1e-9 {
            return Err(format!(
                "spatial helix {:?}: helix start point must not lie on the axis",
                self.id
            ));
        }
        let u = scale3(radial, 1.0 / r_len);
        let v = cross3(axis, u);
        Ok(HelixFrame { foot, u, v, axis })
    }

    /// Evaluate a point on the helix at turn parameter `turn` in `0.0..=self.revolutions`.
    /// Example: `let start = helix.point_at(0.0)?;`.
    pub fn point_at(&self, turn: f64) -> Result<[f64; 3], String> {
        let f = self.frame()?;
        Ok(point_in_frame(self, &f, turn))
    }

    /// Evaluate the unit tangent vector at turn parameter `turn`.
    /// Example: `let tangent = helix.tangent_at(0.0)?;`.
    pub fn tangent_at(&self, turn: f64) -> Result<[f64; 3], String> {
        let f = self.frame()?;
        let theta = TAU * turn;
        let (c, s) = (theta.cos(), theta.sin());
        let rise = self.pitch * turn;
        let dr_dt = self.pitch * self.taper_radians.tan();
        let r = self.diameter * 0.5 + rise * self.taper_radians.tan();
        let cu = dr_dt * c - r * TAU * s;
        let cv = dr_dt * s + r * TAU * c;
        let raw = [
            cu * f.u[0] + cv * f.v[0] + self.pitch * f.axis[0],
            cu * f.u[1] + cv * f.v[1] + self.pitch * f.axis[1],
            cu * f.u[2] + cv * f.v[2] + self.pitch * f.axis[2],
        ];
        let len = norm3(raw);
        if !len.is_finite() || len <= 1e-12 {
            return Err(format!(
                "spatial helix {:?}: degenerate tangent at turn {turn}",
                self.id
            ));
        }
        Ok(scale3(raw, 1.0 / len))
    }

    /// Return `(position, unit_tangent)` at the start (`at_end = false`) or end (`at_end = true`).
    /// Example: `let (origin, normal) = helix.endpoint(false)?;`.
    pub fn endpoint(&self, at_end: bool) -> Result<([f64; 3], [f64; 3]), String> {
        let turn = if at_end { self.revolutions } else { 0.0 };
        Ok((self.point_at(turn)?, self.tangent_at(turn)?))
    }

    /// Sample points uniformly along the helix for rendering or B-spline interpolation.
    /// Example: `let pts = helix.sample_points(12)?;`.
    pub fn sample_points(&self, steps_per_turn: usize) -> Result<Vec<[f64; 3]>, String> {
        let f = self.frame()?;
        let steps =
            ((self.revolutions * steps_per_turn.max(4) as f64).ceil() as usize).clamp(12, 240);
        let mut points = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let turn = self.revolutions * (i as f64 / steps as f64);
            points.push(point_in_frame(self, &f, turn));
        }
        Ok(points)
    }
}

fn point_in_frame(helix: &SpatialSketchHelix, f: &HelixFrame, turn: f64) -> [f64; 3] {
    let theta = TAU * turn;
    let (c, s) = (theta.cos(), theta.sin());
    let rise = helix.pitch * turn;
    let r = helix.diameter * 0.5 + rise * helix.taper_radians.tan();
    [
        f.foot[0] + r * (c * f.u[0] + s * f.v[0]) + rise * f.axis[0],
        f.foot[1] + r * (c * f.u[1] + s * f.v[1]) + rise * f.axis[1],
        f.foot[2] + r * (c * f.u[2] + s * f.v[2]) + rise * f.axis[2],
    ]
}

fn same_vec3(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_helix() -> SpatialSketchHelix {
        SpatialSketchHelix {
            id: SketchEntityId(10),
            axis_start: [0.0, 0.0, 0.0],
            axis_end: [0.0, 0.0, 3.0],
            start_point: [1.0, 0.0, 0.0],
            diameter: 2.0,
            pitch: 0.6,
            revolutions: 5.0,
            taper_radians: 0.0,
            construction: false,
            endpoints: None,
        }
    }

    #[test]
    fn evaluates_endpoints_and_unit_tangent_for_five_turn_helix() {
        let helix = sample_helix();
        helix.validate().unwrap();
        let (p0, t0) = helix.endpoint(false).unwrap();
        assert!((p0[0] - 1.0).abs() < 1e-12);
        assert!(p0[1].abs() < 1e-12 && p0[2].abs() < 1e-12);
        let expected_len = (TAU * 1.0_f64).hypot(0.6);
        assert!(t0[0].abs() < 1e-12);
        assert!((t0[1] - TAU / expected_len).abs() < 1e-12);
        assert!((t0[2] - 0.6 / expected_len).abs() < 1e-12);

        let (p1, _) = helix.endpoint(true).unwrap();
        assert!((p1[0] - 1.0).abs() < 1e-9);
        assert!(p1[1].abs() < 1e-9);
        assert!((p1[2] - 3.0).abs() < 1e-9);
    }

    #[test]
    fn rejects_invalid_axis_radius_or_taper() {
        let mut bad = sample_helix();
        bad.axis_end = bad.axis_start;
        assert!(bad.validate().is_err());
        let mut bad = sample_helix();
        bad.start_point = [0.0, 0.0, 1.0];
        assert!(bad.validate().is_err());
        let mut bad = sample_helix();
        bad.diameter = 0.0;
        assert!(bad.validate().is_err());
        let mut bad = sample_helix();
        bad.taper_radians = FRAC_PI_2;
        assert!(bad.validate().is_err());
    }
}
