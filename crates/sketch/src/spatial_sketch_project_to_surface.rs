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
    /// Compare two target face plane recipes for exact bit-level equality.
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
    /// The plane of the target face; `None` for a curved face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<SpatialProjectFacePlane>,
    /// The projected curve of the same sketch. A plane takes lines, and a curved face all curves.
    pub source_line: SketchEntityId,
    pub output_mode: SpatialProjectOutputMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<SpatialProjectDirection>,
    pub projected_points: Vec<[f64; 3]>,
}

impl SpatialSketchProjectedCurve {
    /// Validate identity, ordinal, source curve reference, and projected polyline coordinates.
    /// Example: a curve whose `source_line` is not in `curves` is refused with the name of that line.
    pub fn validate(&self, curves: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        let id = self.id;
        if id.0 == 0 {
            return Err(format!(
                "spatial projected curve {id:?}: expected a nonzero identity"
            ));
        }
        if self.ordinal == 0 {
            return Err(format!(
                "spatial projected curve {id:?}: expected a nonzero ordinal"
            ));
        }
        if !curves.contains(&self.source_line) {
            return Err(format!(
                "spatial projected curve {id:?} source {:?}: expected a curve in the same sketch",
                self.source_line
            ));
        }
        self.validate_projection_geometry()
    }

    fn validate_projection_geometry(&self) -> Result<(), String> {
        let id = self.id;
        if self.output_mode == SpatialProjectOutputMode::AlongVector && self.direction.is_none() {
            return Err(format!(
                "spatial projected curve {id:?}: AlongVector mode requires a direction"
            ));
        }
        self.validate_projected_points()
    }

    fn validate_projected_points(&self) -> Result<(), String> {
        let id = self.id;
        if self.projected_points.len() < 2 {
            return Err(format!(
                "spatial projected curve {id:?}: expected at least 2 projected points"
            ));
        }
        if self
            .projected_points
            .iter()
            .flatten()
            .any(|v| !v.is_finite())
        {
            return Err(format!(
                "spatial projected curve {id:?}: projected coordinates must be finite"
            ));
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
            && match (&self.face, &other.face) {
                (Some(face), Some(other)) => face.same_recipe(other),
                (face, other) => face.is_none() && other.is_none(),
            }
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
    let t = dot3(crate::vec3::sub(plane_origin, point), plane_normal) / denom;
    Some(crate::vec3::add(point, crate::vec3::scale(direction, t)))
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

    /// Replace projected curves while preserving all other sketch geometry.
    pub fn with_projected_curves(
        mut self,
        projected_curves: Vec<SpatialSketchProjectedCurve>,
    ) -> Result<Self, String> {
        self.set_validated_projected_curves(projected_curves)?;
        Ok(self)
    }

    /// The curves that a projection can take.
    fn source_curve_ids(&self) -> BTreeSet<SketchEntityId> {
        let core = (self.lines.iter().map(|it| it.id))
            .chain(self.arcs.iter().map(|it| it.id))
            .chain(self.circles().iter().map(|it| it.id))
            .chain(self.splines.iter().map(|it| it.id))
            .chain(self.helices.iter().map(|it| it.id));
        let extended = &self.extended;
        core.chain(extended.equation_curves.iter().map(|it| it.id))
            .chain(extended.included_curves.iter().map(|it| it.id))
            .chain(extended.intersection_curves.iter().map(|it| it.id))
            .chain(extended.curves_on_face.iter().map(|it| it.id))
            .collect()
    }

    pub(super) fn set_validated_projected_curves(
        &mut self,
        projected_curves: Vec<SpatialSketchProjectedCurve>,
    ) -> Result<(), String> {
        let sources = self.source_curve_ids();
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for curve in &projected_curves {
            if !ids.insert(curve.id) {
                return Err(format!(
                    "spatial projected curve {:?}: expected a unique identity",
                    curve.id
                ));
            }
            curve.validate(&sources)?;
        }
        self.extended.projected_curves = projected_curves;
        Ok(())
    }
}

#[cfg(test)]
#[path = "spatial_sketch_project_to_surface_tests.rs"]
mod tests;
