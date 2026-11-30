// SPDX-License-Identifier: GPL-2.0-only
//! Persisted section-view state stored per part design view (#4207).
use serde::{Deserialize, Serialize};

/// Active sectioning mode for a design view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionViewMode {
    Quarter,
    Half,
    ThreeQuarter,
}

impl SectionViewMode {
    /// Number of section planes required for this mode; example: `SectionViewMode::Half.plane_count()`.
    pub const fn plane_count(self) -> usize {
        match self {
            Self::Half => 1,
            Self::Quarter | Self::ThreeQuarter => 2,
        }
    }
}

/// One planar section cut stored in model coordinates (cm).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionPlaneSpec {
    pub origin: [f64; 3],
    /// Unit normal pointing toward the removed half-space.
    pub normal: [f64; 3],
    /// Unit tangent axis on the plane for display orientation and rotation.
    pub u_axis: [f64; 3],
}

impl SectionPlaneSpec {
    /// Reject non-finite or degenerate section planes; example: `plane.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        if self
            .origin
            .iter()
            .chain(&self.normal)
            .chain(&self.u_axis)
            .any(|value| !value.is_finite())
        {
            return Err(format!(
                "section plane {self:?}: expected finite coordinates and axes"
            ));
        }
        let n_len = vec_len(self.normal);
        let u_len = vec_len(self.u_axis);
        if n_len < 1e-9 || u_len < 1e-9 {
            return Err(format!(
                "section plane {self:?}: expected non-zero normal and tangent axes"
            ));
        }
        let cross_len = vec_len(cross(self.normal, self.u_axis));
        if cross_len < 1e-9 {
            return Err(format!(
                "section plane {self:?}: expected independent normal and tangent axes"
            ));
        }
        Ok(())
    }

    /// Build a normalized plane from an origin and normal; example: `SectionPlaneSpec::from_origin_normal([0.; 3], [0., 0., 1.])?`.
    pub fn from_origin_normal(origin: [f64; 3], normal: [f64; 3]) -> Result<Self, String> {
        let len = vec_len(normal);
        if !len.is_finite() || len < 1e-9 {
            return Err(format!(
                "section plane normal {normal:?}: expected a finite non-zero vector"
            ));
        }
        let unit_n = [normal[0] / len, normal[1] / len, normal[2] / len];
        let reference = if unit_n[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let raw_u = cross(reference, unit_n);
        let u_len = vec_len(raw_u);
        let u_axis = [raw_u[0] / u_len, raw_u[1] / u_len, raw_u[2] / u_len];
        let spec = Self {
            origin,
            normal: unit_n,
            u_axis,
        };
        spec.validate()?;
        Ok(spec)
    }

    /// Return a plane with its cut direction reversed; example: `plane.flipped()`.
    pub fn flipped(self) -> Self {
        Self {
            origin: self.origin,
            normal: [-self.normal[0], -self.normal[1], -self.normal[2]],
            u_axis: self.u_axis,
        }
    }

    /// Return a plane translated along its normal by `distance` (cm); example: `plane.offset(0.5)`.
    pub fn offset(self, distance: f64) -> Self {
        Self {
            origin: [
                self.origin[0] + self.normal[0] * distance,
                self.origin[1] + self.normal[1] * distance,
                self.origin[2] + self.normal[2] * distance,
            ],
            normal: self.normal,
            u_axis: self.u_axis,
        }
    }

    /// Return a plane rotated by `radians` around its `v_axis = normal x u_axis`; example: `plane.rotated(0.5)`.
    pub fn rotated(self, radians: f64) -> Self {
        let v_axis = normalize(cross(self.normal, self.u_axis));
        let normal = normalize(rodrigues(self.normal, v_axis, radians));
        let u_axis = normalize(rodrigues(self.u_axis, v_axis, radians));
        Self {
            origin: self.origin,
            normal,
            u_axis,
        }
    }
}

/// Persisted section view recipe owned by one `PartDesignView`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartDesignViewSection {
    pub mode: SectionViewMode,
    pub planes: Vec<SectionPlaneSpec>,
}

impl PartDesignViewSection {
    /// Validate mode and plane count; example: `section.validate()?`.
    pub fn validate(&self) -> Result<(), String> {
        if self.planes.len() != self.mode.plane_count() {
            return Err(format!(
                "section view {:?} with {} planes: expected {} planes",
                self.mode,
                self.planes.len(),
                self.mode.plane_count()
            ));
        }
        for plane in &self.planes {
            plane.validate()?;
        }
        Ok(())
    }
}

fn vec_len(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = vec_len(v);
    if len < 1e-12 {
        return v;
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

fn rodrigues(v: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (sin_a, cos_a) = angle.sin_cos();
    let dot = v[0] * axis[0] + v[1] * axis[1] + v[2] * axis[2];
    let c = cross(axis, v);
    [
        v[0] * cos_a + c[0] * sin_a + axis[0] * dot * (1.0 - cos_a),
        v[1] * cos_a + c[1] * sin_a + axis[1] * dot * (1.0 - cos_a),
        v[2] * cos_a + c[2] * sin_a + axis[2] * dot * (1.0 - cos_a),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_spec_validates_offsets_flips_and_rotates() {
        let plane = SectionPlaneSpec::from_origin_normal([0.0, 0.0, 0.8], [0.0, 0.0, 1.0]).unwrap();
        let moved = plane.offset(-0.5);
        assert!((moved.origin[2] - 0.3).abs() < 1e-9);
        let flipped = plane.flipped();
        assert!((flipped.normal[2] + 1.0).abs() < 1e-9);
        let rotated = plane.rotated(std::f64::consts::FRAC_PI_6);
        assert!((rotated.normal[2] - (30.0_f64.to_radians()).cos()).abs() < 1e-9);
        rotated.validate().unwrap();
    }

    #[test]
    fn section_validates_plane_count() {
        let p = SectionPlaneSpec::from_origin_normal([0.0; 3], [0.0, 0.0, 1.0]).unwrap();
        let half = PartDesignViewSection {
            mode: SectionViewMode::Half,
            planes: vec![p],
        };
        assert!(half.validate().is_ok());
        let bad_quarter = PartDesignViewSection {
            mode: SectionViewMode::Quarter,
            planes: vec![p],
        };
        assert!(bad_quarter.validate().is_err());
    }
}
