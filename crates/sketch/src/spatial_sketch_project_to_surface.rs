// SPDX-License-Identifier: GPL-2.0-only
//! Associative 3D Project Curve to Surface geometry, vector/closest-point projection, and validation.
use std::collections::BTreeSet;

use super::SpatialSketch;
use crate::sketch::SketchEntityId;

/// Output mode selected in the Project Curve to Surface dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpatialProjectOutputMode {
    #[default]
    AlongVector,
    ClosestPoint,
    WrapToSurface,
}

/// Direction axis reference for `AlongVector` projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpatialProjectDirection {
    OriginX,
    OriginY,
    OriginZ,
}

impl SpatialProjectDirection {
    /// Unit direction vector in document model coordinates.
    pub fn unit_vector(self) -> [f64; 3] {
        match self {
            Self::OriginX => [1.0, 0.0, 0.0],
            Self::OriginY => [0.0, 1.0, 0.0],
            Self::OriginZ => [0.0, 0.0, 1.0],
        }
    }

    /// Display label in the model browser.
    pub fn label(self) -> &'static str {
        match self {
            Self::OriginX => "X Axis",
            Self::OriginY => "Y Axis",
            Self::OriginZ => "Z Axis",
        }
    }
}

/// Target planar face geometry captured for a 3D Project to Surface feature.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialProjectFacePlane {
    pub face_index: usize,
    pub origin: [f64; 3],
    pub x_axis: [f64; 3],
    pub y_axis: [f64; 3],
    pub normal: [f64; 3],
}

impl SpatialProjectFacePlane {
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.face_index == other.face_index
            && same_vec3(self.origin, other.origin)
            && same_vec3(self.x_axis, other.x_axis)
            && same_vec3(self.y_axis, other.y_axis)
            && same_vec3(self.normal, other.normal)
    }
}

/// An associative 3D curve projected onto a solid face.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchProjectedCurve {
    pub id: SketchEntityId,
    pub ordinal: u64,
    pub face: SpatialProjectFacePlane,
    pub source_line: SketchEntityId,
    pub output_mode: SpatialProjectOutputMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<SpatialProjectDirection>,
    pub projected_points: Vec<[f64; 3]>,
}

impl SpatialSketchProjectedCurve {
    /// Validate identity, ordinal, source line reference, and projected polyline coordinates.
    pub fn validate(&self, lines: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial projected curve {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if self.ordinal == 0 {
            return Err(format!(
                "spatial projected curve {:?}: expected a nonzero ordinal",
                self.id
            ));
        }
        if !lines.contains(&self.source_line) {
            return Err(format!(
                "spatial projected curve {:?} source line {:?}: expected a line in the same sketch",
                self.id, self.source_line
            ));
        }
        if self.output_mode == SpatialProjectOutputMode::AlongVector && self.direction.is_none() {
            return Err(format!(
                "spatial projected curve {:?}: AlongVector mode requires a direction",
                self.id
            ));
        }
        if self.projected_points.len() < 2 {
            return Err(format!(
                "spatial projected curve {:?}: expected at least 2 projected points",
                self.id
            ));
        }
        for pt in &self.projected_points {
            if !pt.iter().all(|v| v.is_finite()) {
                return Err(format!(
                    "spatial projected curve {:?}: projected coordinates must be finite",
                    self.id
                ));
            }
        }
        Ok(())
    }

    /// Browser display label such as `"Project to Surface1"`.
    pub fn display_name(&self) -> String {
        format!("Project to Surface{}", self.ordinal)
    }

    /// Exact structural comparison for persistence and round-trip tests.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.ordinal == other.ordinal
            && self.face.same_recipe(&other.face)
            && self.source_line == other.source_line
            && self.output_mode == other.output_mode
            && self.direction == other.direction
            && self.projected_points.len() == other.projected_points.len()
            && self
                .projected_points
                .iter()
                .zip(&other.projected_points)
                .all(|(&a, &b)| same_vec3(a, b))
    }
}

/// Project `point` onto the plane `(plane_origin, plane_normal)` along `direction`.
pub fn project_point_onto_plane_along_vector(
    point: [f64; 3],
    plane_origin: [f64; 3],
    plane_normal: [f64; 3],
    direction: [f64; 3],
) -> Option<[f64; 3]> {
    let denom = dot3(direction, plane_normal);
    if denom.abs() <= crate::tolerances::DIRECTION_TOL {
        return None;
    }
    let delta = [
        plane_origin[0] - point[0],
        plane_origin[1] - point[1],
        plane_origin[2] - point[2],
    ];
    let t = dot3(delta, plane_normal) / denom;
    Some([
        point[0] + direction[0] * t,
        point[1] + direction[1] * t,
        point[2] + direction[2] * t,
    ])
}

/// Project straight segment `[a, b]` onto `face` according to `mode` and optional `direction`.
pub fn project_segment_onto_plane(
    a: [f64; 3],
    b: [f64; 3],
    face: &SpatialProjectFacePlane,
    mode: SpatialProjectOutputMode,
    direction: Option<SpatialProjectDirection>,
) -> Result<Vec<[f64; 3]>, String> {
    let dir = match mode {
        SpatialProjectOutputMode::AlongVector => direction
            .ok_or_else(|| "project to surface: AlongVector mode requires a direction".to_owned())?
            .unit_vector(),
        SpatialProjectOutputMode::ClosestPoint | SpatialProjectOutputMode::WrapToSurface => {
            face.normal
        }
    };
    let pa = project_point_onto_plane_along_vector(a, face.origin, face.normal, dir)
        .ok_or_else(|| "project to surface: direction is parallel to target face".to_owned())?;
    let pb = project_point_onto_plane_along_vector(b, face.origin, face.normal, dir)
        .ok_or_else(|| "project to surface: direction is parallel to target face".to_owned())?;
    Ok(vec![pa, pb])
}

use crate::vec3::dot as dot3;

fn same_vec3(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

impl SpatialSketch {
    /// Return all 3D Project to Surface features in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.projected_curves(); }
    /// ```
    pub fn projected_curves(&self) -> &[SpatialSketchProjectedCurve] {
        &self.extended.projected_curves
    }

    /// Look up a 3D Project to Surface feature by entity identity.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.projected_curve(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn projected_curve(&self, id: SketchEntityId) -> Option<&SpatialSketchProjectedCurve> {
        self.extended.projected_curves.iter().find(|c| c.id == id)
    }

    /// Replace projected curves while preserving all other sketch geometry.
    pub fn with_projected_curves(
        mut self,
        projected_curves: Vec<SpatialSketchProjectedCurve>,
    ) -> Result<Self, String> {
        self.set_validated_projected_curves(projected_curves)?;
        Ok(self)
    }

    pub(super) fn set_validated_projected_curves(
        &mut self,
        projected_curves: Vec<SpatialSketchProjectedCurve>,
    ) -> Result<(), String> {
        let line_ids: BTreeSet<SketchEntityId> = self.lines.iter().map(|l| l.id).collect();
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for curve in &projected_curves {
            if !ids.insert(curve.id) {
                return Err(format!(
                    "spatial projected curve {:?}: expected a unique identity",
                    curve.id
                ));
            }
            curve.validate(&line_ids)?;
        }
        self.extended.projected_curves = projected_curves;
        Ok(())
    }
}

#[cfg(test)]
#[path = "spatial_sketch_project_to_surface_tests.rs"]
mod tests;
