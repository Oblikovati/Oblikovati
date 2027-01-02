// SPDX-License-Identifier: GPL-2.0-only
//! Parametric 3D helical curve geometry owned by a spatial sketch (#3918).
use super::helix_variation::{HelixProfile, HelixSection, HelixVariation};
use crate::sketch::SketchEntityId;
use std::f64::consts::{FRAC_PI_2, TAU};

/// A 3D helical curve defined by an axis segment, start point, and Pitch-and-Revolution parameters.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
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
    /// When `true`, winds clockwise around `+axis` (left-handed); default `false` is CCW.
    #[serde(default)]
    pub clockwise: bool,
    /// Azimuth offset in radians around `+axis` from `start_point`'s radial direction.
    #[serde(default)]
    pub start_angle_radians: f64,
    /// Whether the helical curve is toggled to construction geometry.
    #[serde(default)]
    pub construction: bool,
    /// Optional start and end point entity IDs owned by the parent spatial sketch.
    #[serde(default)]
    pub endpoints: Option<[SketchEntityId; 2]>,
    /// The table of pitches and diameters, and the flat ends. With rows, `diameter` and `pitch` are
    /// the sizes of the first row, and `revolutions` is the place of the last row.
    #[serde(default, skip_serializing_if = "HelixVariation::is_constant")]
    pub variation: HelixVariation,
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
        let id = self.id;
        if id.0 == 0 {
            return Err(format!("spatial helix {id:?}: expected a nonzero identity"));
        }
        let coords = [self.axis_start, self.axis_end, self.start_point];
        if coords.iter().flatten().any(|v| !v.is_finite()) {
            return Err(format!(
                "spatial helix {id:?}: expected finite axis and start coordinates"
            ));
        }
        self.variation.validate(id)?;
        self.validate_dimensions()?;
        self.validate_angles()?;
        self.frame().map(|_| ())
    }

    fn validate_dimensions(&self) -> Result<(), String> {
        Self::require_pos_param(self.id, "diameter", self.diameter, "length")?;
        Self::require_pos_param(self.id, "pitch", self.pitch, "length")?;
        Self::require_pos_param(self.id, "revolutions", self.revolutions, "count")
    }

    fn require_pos_param(
        id: SketchEntityId,
        name: &str,
        val: f64,
        unit: &str,
    ) -> Result<(), String> {
        if !val.is_finite() || val <= 0.0 {
            return Err(format!(
                "spatial helix {id:?} {name} {val}: expected a finite positive {unit}"
            ));
        }
        Ok(())
    }

    fn validate_angles(&self) -> Result<(), String> {
        let id = self.id;
        if !self.taper_radians.is_finite() || self.taper_radians.abs() >= FRAC_PI_2 {
            let deg = self.taper_radians.to_degrees();
            return Err(format!(
                "spatial helix {id:?} taper {deg}: expected an angle strictly between -90 and 90 deg"
            ));
        }
        if self.taper_radians != 0.0 && !self.variation.rows.is_empty() {
            return Err(format!(
                "spatial helix {id:?}: got rows and a taper, expected one of them"
            ));
        }
        self.validate_end_radius()?;
        self.validate_start_angle()
    }

    fn validate_end_radius(&self) -> Result<(), String> {
        let profile = HelixProfile::of(self);
        let (id, end_r) = (self.id, profile.at(profile.turns()).radius);
        if !end_r.is_finite() || end_r <= crate::tolerances::CONFUSION_TOL {
            return Err(format!(
                "spatial helix {id:?}: taper collapses end radius to {end_r}"
            ));
        }
        Ok(())
    }

    fn validate_start_angle(&self) -> Result<(), String> {
        if !self.start_angle_radians.is_finite() {
            let (id, start) = (self.id, self.start_angle_radians);
            return Err(format!(
                "spatial helix {id:?} start_angle {start}: expected a finite angle in radians"
            ));
        }
        Ok(())
    }

    /// Compare authored fields by exact bit representation.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_sketch::spatial_sketch::SpatialSketchHelix;
    /// # fn cmp(a: &SpatialSketchHelix, b: &SpatialSketchHelix) -> bool { a.same_recipe(b) }
    /// ```
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && same_vec3(self.axis_start, other.axis_start)
            && same_vec3(self.axis_end, other.axis_end)
            && same_vec3(self.start_point, other.start_point)
            && self.diameter.to_bits() == other.diameter.to_bits()
            && self.pitch.to_bits() == other.pitch.to_bits()
            && self.revolutions.to_bits() == other.revolutions.to_bits()
            && self.taper_radians.to_bits() == other.taper_radians.to_bits()
            && self.clockwise == other.clockwise
            && self.start_angle_radians.to_bits() == other.start_angle_radians.to_bits()
            && self.construction == other.construction
            && self.endpoints == other.endpoints
            && self.variation == other.variation
    }

    /// Compute a default radial start point perpendicular to `[axis_start, axis_end]` at `diameter / 2`.
    pub fn default_start_point(
        axis_start: [f64; 3],
        axis_end: [f64; 3],
        diameter: f64,
    ) -> Option<[f64; 3]> {
        if !diameter.is_finite() || diameter <= 0.0 {
            return None;
        }
        let axis = Self::unit_vec3(sub3(axis_end, axis_start))?;
        let ref_vec = if axis[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let radial = Self::unit_vec3(cross3(axis, ref_vec))?;
        Some(add3(axis_start, scale3(radial, diameter * 0.5)))
    }

    /// Compute the orthonormal cylindrical frame anchored at the projection of `start_point`.
    /// Example: `let frame = helix.frame()?;`.
    pub fn frame(&self) -> Result<HelixFrame, String> {
        let id = self.id;
        let axis = Self::unit_vec3(sub3(self.axis_end, self.axis_start)).ok_or_else(|| {
            format!("spatial helix {id:?}: expected distinct axis start and end points")
        })?;
        let along = dot3(sub3(self.start_point, self.axis_start), axis);
        let foot = add3(self.axis_start, scale3(axis, along));
        let u = Self::unit_vec3(sub3(self.start_point, foot)).ok_or_else(|| {
            format!("spatial helix {id:?}: helix start point must not lie on the axis")
        })?;
        Ok(HelixFrame {
            foot,
            u,
            v: cross3(axis, u),
            axis,
        })
    }

    fn unit_vec3(v: [f64; 3]) -> Option<[f64; 3]> {
        let len = norm3(v);
        (len.is_finite() && len > crate::tolerances::DIRECTION_TOL).then(|| scale3(v, 1.0 / len))
    }

    /// The turns of the full curve, with the turns of its flat ends.
    /// Example: `helix.turns()` is `helix.revolutions` without a flat end.
    pub fn turns(&self) -> f64 {
        HelixProfile::of(self).turns()
    }

    /// The distance from the start to the place at `turn` along the axis, in cm.
    /// Example: `helix.rise_at(helix.turns())` is the height of the curve.
    pub fn rise_at(&self, turn: f64) -> f64 {
        HelixProfile::of(self).at(turn).rise
    }

    /// Evaluate a point on the helix at turn parameter `turn` in `0.0..=self.turns()`.
    /// Example: `let start = helix.point_at(0.0)?;`.
    pub fn point_at(&self, turn: f64) -> Result<[f64; 3], String> {
        let f = self.frame()?;
        Ok(point_in_frame(
            self,
            &f,
            turn,
            HelixProfile::of(self).at(turn),
        ))
    }

    /// Evaluate the unit tangent vector at turn parameter `turn`.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_sketch::spatial_sketch::SpatialSketchHelix;
    /// # fn tan(h: &SpatialSketchHelix) { let _ = h.tangent_at(0.0); }
    /// ```
    pub fn tangent_at(&self, turn: f64) -> Result<[f64; 3], String> {
        let f = self.frame()?;
        let raw = tangent_in_frame(self, &f, turn, HelixProfile::of(self).at(turn));
        let len = norm3(raw);
        if !len.is_finite() || len <= crate::tolerances::PARAMETRIC_TOL {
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
        let turn = if at_end { self.turns() } else { 0.0 };
        Ok((self.point_at(turn)?, self.tangent_at(turn)?))
    }

    /// Sample points uniformly along the helix for rendering or B-spline interpolation.
    /// Example: `let pts = helix.sample_points(12)?;`.
    pub fn sample_points(&self, steps_per_turn: usize) -> Result<Vec<[f64; 3]>, String> {
        let f = self.frame()?;
        let profile = HelixProfile::of(self);
        let turns = profile.turns();
        let steps = ((turns * steps_per_turn.max(4) as f64).ceil() as usize).clamp(12, 240);
        let mut points = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let turn = turns * (i as f64 / steps as f64);
            points.push(point_in_frame(self, &f, turn, profile.at(turn)));
        }
        Ok(points)
    }
}

fn winding_sign(helix: &SpatialSketchHelix) -> f64 {
    if helix.clockwise { -1.0 } else { 1.0 }
}

fn tangent_in_frame(
    helix: &SpatialSketchHelix,
    f: &HelixFrame,
    turn: f64,
    section: HelixSection,
) -> [f64; 3] {
    let sign = winding_sign(helix);
    let theta = helix.start_angle_radians + sign * TAU * turn;
    let (c, s) = (theta.cos(), theta.sin());
    let (dr_dt, r, pitch) = (section.growth, section.radius, section.pitch);
    let dtheta = sign * TAU;
    let cu = dr_dt * c - r * dtheta * s;
    let cv = dr_dt * s + r * dtheta * c;
    [
        cu * f.u[0] + cv * f.v[0] + pitch * f.axis[0],
        cu * f.u[1] + cv * f.v[1] + pitch * f.axis[1],
        cu * f.u[2] + cv * f.v[2] + pitch * f.axis[2],
    ]
}

fn point_in_frame(
    helix: &SpatialSketchHelix,
    f: &HelixFrame,
    turn: f64,
    section: HelixSection,
) -> [f64; 3] {
    let theta = helix.start_angle_radians + winding_sign(helix) * TAU * turn;
    let (c, s) = (theta.cos(), theta.sin());
    let (rise, r) = (section.rise, section.radius);
    [
        f.foot[0] + r * (c * f.u[0] + s * f.v[0]) + rise * f.axis[0],
        f.foot[1] + r * (c * f.u[1] + s * f.v[1]) + rise * f.axis[1],
        f.foot[2] + r * (c * f.u[2] + s * f.v[2]) + rise * f.axis[2],
    ]
}

fn same_vec3(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

use crate::vec3::add as add3;

use crate::vec3::sub as sub3;

use crate::vec3::scale as scale3;

use crate::vec3::dot as dot3;

use crate::vec3::norm as norm3;

use crate::vec3::cross as cross3;

#[cfg(test)]
#[path = "spatial_sketch_helix_tests.rs"]
mod tests;
