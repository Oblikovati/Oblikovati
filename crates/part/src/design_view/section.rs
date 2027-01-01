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
        let all_finite = self
            .origin
            .iter()
            .chain(&self.normal)
            .chain(&self.u_axis)
            .all(|value| value.is_finite());
        if !all_finite {
            return Err(format!(
                "section plane {self:?}: expected finite coordinates and axes"
            ));
        }
        self.validate_axes()
    }

    fn validate_axes(&self) -> Result<(), String> {
        let tol = crate::tolerances::DIRECTION_TOL;
        if vec_len(self.normal) < tol || vec_len(self.u_axis) < tol {
            return Err(format!(
                "section plane {self:?}: expected non-zero normal and tangent axes"
            ));
        }
        if vec_len(cross(self.normal, self.u_axis)) < tol {
            return Err(format!(
                "section plane {self:?}: expected independent normal and tangent axes"
            ));
        }
        Ok(())
    }

    /// Build a normalized plane from an origin and normal; example: `SectionPlaneSpec::from_origin_normal([0.; 3], [0., 0., 1.])?`.
    pub fn from_origin_normal(origin: [f64; 3], normal: [f64; 3]) -> Result<Self, String> {
        let len = vec_len(normal);
        if !len.is_finite() || len < crate::tolerances::DIRECTION_TOL {
            return Err(format!(
                "section plane normal {normal:?}: expected a finite non-zero vector"
            ));
        }
        let unit_n = [normal[0] / len, normal[1] / len, normal[2] / len];
        let spec = Self {
            origin,
            normal: unit_n,
            u_axis: tangent_for_normal(unit_n),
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
    /// A section view without its planes; example: `PartDesignViewSection::new(SectionViewMode::Half)`.
    pub fn new(mode: SectionViewMode) -> Self {
        Self {
            mode,
            planes: Vec::new(),
        }
    }

    /// The view with one more plane through `origin`. `normal` points toward the removed side, and
    /// `u_axis` is a direction on the plane; example: `section.with_plane(origin, normal, u_axis)`.
    #[must_use]
    pub fn with_plane(mut self, origin: [f64; 3], normal: [f64; 3], u_axis: [f64; 3]) -> Self {
        self.planes.push(SectionPlaneSpec {
            origin,
            normal,
            u_axis,
        });
        self
    }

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
    oblikovati_foundation::Vec3::norm(v)
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    oblikovati_foundation::Vec3::cross(a, b)
}

fn normalize(v: [f64; 3]) -> [f64; 3] {
    let len = vec_len(v);
    if len < crate::tolerances::SINGULARITY_TOL {
        return v;
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

fn tangent_for_normal(unit_n: [f64; 3]) -> [f64; 3] {
    let reference = if unit_n[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let raw_u = cross(reference, unit_n);
    let u_len = vec_len(raw_u);
    [raw_u[0] / u_len, raw_u[1] / u_len, raw_u[2] / u_len]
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
#[path = "section_tests.rs"]
mod tests;
