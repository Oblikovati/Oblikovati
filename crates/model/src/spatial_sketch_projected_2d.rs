// SPDX-License-Identifier: GPL-2.0-only
//! 3D sketch circles and associative links created by 2D Sketch `Project to 3D Sketch`.
use std::collections::BTreeSet;

use super::{SpatialProjectFacePlane, SpatialSketch, project_point_onto_plane_along_vector};
use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

fn is_false(value: &bool) -> bool {
    !*value
}

/// An exact circular curve stored inside a 3D sketch.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchCircle {
    pub id: SketchEntityId,
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub x_axis: [f64; 3],
    pub radius: f64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchCircle {
    /// Validate identity, finite frame vectors, and positive finite radius.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial circle {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if !self.center.iter().all(|v| v.is_finite())
            || !self.normal.iter().all(|v| v.is_finite())
            || !self.x_axis.iter().all(|v| v.is_finite())
        {
            return Err(format!(
                "spatial circle {:?}: center, normal, and x_axis must be finite",
                self.id
            ));
        }
        if !self.radius.is_finite() || self.radius <= 0.0 {
            return Err(format!(
                "spatial circle {:?}: expected positive finite radius, got {}",
                self.id, self.radius
            ));
        }
        if norm3(self.normal) <= 1.0e-9 || norm3(self.x_axis) <= 1.0e-9 {
            return Err(format!(
                "spatial circle {:?}: normal and x_axis must be nonzero",
                self.id
            ));
        }
        Ok(())
    }

    /// Sample a closed polyline around the circle for viewport display.
    pub fn sample_points(&self, segments: usize) -> Vec<[f64; 3]> {
        let count = segments.max(12);
        let u = normalize3(self.x_axis).unwrap_or([1.0, 0.0, 0.0]);
        let n = normalize3(self.normal).unwrap_or([0.0, 0.0, 1.0]);
        let v = normalize3(cross3(n, u)).unwrap_or([0.0, 1.0, 0.0]);
        let mut pts = Vec::with_capacity(count + 1);
        for i in 0..=count {
            let theta = std::f64::consts::TAU * (i as f64) / (count as f64);
            let (s, c) = theta.sin_cos();
            pts.push([
                self.center[0] + self.radius * (c * u[0] + s * v[0]),
                self.center[1] + self.radius * (c * u[1] + s * v[1]),
                self.center[2] + self.radius * (c * u[2] + s * v[2]),
            ]);
        }
        pts
    }

    /// Exact structural comparison for persistence and round-trip tests.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && same_vec3(self.center, other.center)
            && same_vec3(self.normal, other.normal)
            && same_vec3(self.x_axis, other.x_axis)
            && self.radius.to_bits() == other.radius.to_bits()
            && self.construction == other.construction
    }
}

/// Associative link recording geometry projected from a 2D sketch into a 3D sketch.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchProjectedFrom2d {
    pub id: SketchEntityId,
    pub source_sketch: DocumentSketchId,
    pub source_sketch_name: String,
    pub target_face: SpatialProjectFacePlane,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub circle_ids: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line_ids: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub point_ids: Vec<SketchEntityId>,
}

impl SpatialSketchProjectedFrom2d {
    /// Browser display label such as `"Project from Sketch3"`.
    pub fn display_name(&self) -> String {
        format!("Project from {}", self.source_sketch_name)
    }

    /// Validate identity, source sketch metadata, and linked entity references.
    pub fn validate(
        &self,
        circle_ids: &BTreeSet<SketchEntityId>,
        line_ids: &BTreeSet<SketchEntityId>,
        point_ids: &BTreeSet<SketchEntityId>,
    ) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "projected 2D sketch link {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if self.source_sketch.0 == 0 {
            return Err(format!(
                "projected 2D sketch link {:?}: expected a nonzero source sketch id",
                self.id
            ));
        }
        if self.source_sketch_name.trim().is_empty() {
            return Err(format!(
                "projected 2D sketch link {:?}: expected a non-empty source sketch name",
                self.id
            ));
        }
        for id in &self.circle_ids {
            if !circle_ids.contains(id) {
                return Err(format!(
                    "projected 2D sketch link {:?}: circle {id:?} not found in sketch",
                    self.id
                ));
            }
        }
        for id in &self.line_ids {
            if !line_ids.contains(id) {
                return Err(format!(
                    "projected 2D sketch link {:?}: line {id:?} not found in sketch",
                    self.id
                ));
            }
        }
        for id in &self.point_ids {
            if !point_ids.contains(id) {
                return Err(format!(
                    "projected 2D sketch link {:?}: point {id:?} not found in sketch",
                    self.id
                ));
            }
        }
        Ok(())
    }

    /// Exact structural comparison for persistence and round-trip tests.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.source_sketch == other.source_sketch
            && self.source_sketch_name == other.source_sketch_name
            && self.target_face.same_recipe(&other.target_face)
            && self.circle_ids == other.circle_ids
            && self.line_ids == other.line_ids
            && self.point_ids == other.point_ids
    }
}

/// Project a 2D sketch circle onto a planar target face along `source_normal` (falling back to face normal).
pub fn project_2d_circle_onto_plane(
    id: SketchEntityId,
    center_3d: [f64; 3],
    source_normal: [f64; 3],
    radius: f64,
    face: &SpatialProjectFacePlane,
    construction: bool,
) -> Result<SpatialSketchCircle, String> {
    let projected_center =
        project_point_onto_plane_along_vector(center_3d, face.origin, face.normal, source_normal)
            .or_else(|| {
                project_point_onto_plane_along_vector(
                    center_3d,
                    face.origin,
                    face.normal,
                    face.normal,
                )
            })
            .ok_or_else(|| {
                "project to 3D sketch: target face plane has degenerate normal".to_owned()
            })?;
    let normal = normalize3(face.normal)
        .ok_or_else(|| "project to 3D sketch: target face normal is zero".to_owned())?;
    let x_axis = normalize3(face.x_axis).unwrap_or_else(|| orthogonal_axis(normal));
    let circle = SpatialSketchCircle {
        id,
        center: projected_center,
        normal,
        x_axis,
        radius,
        construction,
    };
    circle.validate()?;
    Ok(circle)
}

impl SpatialSketch {
    /// Return all 3D sketch circles in this sketch.
    pub fn circles(&self) -> &[SpatialSketchCircle] {
        &self.circles
    }

    /// Look up a 3D sketch circle by entity identity.
    pub fn circle(&self, id: SketchEntityId) -> Option<&SpatialSketchCircle> {
        self.circles.iter().find(|circle| circle.id == id)
    }

    /// Replace 3D circles while preserving all other sketch geometry.
    pub fn with_circles(mut self, circles: Vec<SpatialSketchCircle>) -> Result<Self, String> {
        self.set_validated_circles(circles)?;
        Ok(self)
    }

    pub(super) fn set_validated_circles(
        &mut self,
        circles: Vec<SpatialSketchCircle>,
    ) -> Result<(), String> {
        let mut ids = BTreeSet::new();
        for circle in &circles {
            if !ids.insert(circle.id) {
                return Err(format!(
                    "spatial circle {:?}: expected a unique identity",
                    circle.id
                ));
            }
            circle.validate()?;
        }
        self.circles = circles;
        Ok(())
    }

    /// Return all associative 2D-to-3D projection link entries in this sketch.
    pub fn projected_from_2d(&self) -> &[SpatialSketchProjectedFrom2d] {
        &self.projected_from_2d
    }

    /// Look up an associative 2D-to-3D projection link by entity identity.
    pub fn projected_from_2d_entry(
        &self,
        id: SketchEntityId,
    ) -> Option<&SpatialSketchProjectedFrom2d> {
        self.projected_from_2d.iter().find(|entry| entry.id == id)
    }

    /// Replace associative 2D-to-3D projection links while preserving all other sketch geometry.
    pub fn with_projected_from_2d(
        mut self,
        entries: Vec<SpatialSketchProjectedFrom2d>,
    ) -> Result<Self, String> {
        self.set_validated_projected_from_2d(entries)?;
        Ok(self)
    }

    /// Remove a 2D-to-3D projection link while retaining all projected circles, lines, and points.
    pub fn without_projected_from_2d(mut self, id: SketchEntityId) -> Result<Self, String> {
        let before = self.projected_from_2d.len();
        self.projected_from_2d.retain(|entry| entry.id != id);
        if self.projected_from_2d.len() == before {
            return Err(format!(
                "projected 2D sketch link {id:?}: not found in spatial sketch {:?}",
                self.id
            ));
        }
        Ok(self)
    }

    pub(super) fn set_validated_projected_from_2d(
        &mut self,
        entries: Vec<SpatialSketchProjectedFrom2d>,
    ) -> Result<(), String> {
        let circle_ids: BTreeSet<SketchEntityId> = self.circles.iter().map(|c| c.id).collect();
        let line_ids: BTreeSet<SketchEntityId> = self.lines.iter().map(|l| l.id).collect();
        let point_ids: BTreeSet<SketchEntityId> = self.points.iter().map(|p| p.id).collect();
        let mut ids = BTreeSet::new();
        for entry in &entries {
            if !ids.insert(entry.id) {
                return Err(format!(
                    "projected 2D sketch link {:?}: expected a unique identity",
                    entry.id
                ));
            }
            entry.validate(&circle_ids, &line_ids, &point_ids)?;
        }
        self.projected_from_2d = entries;
        Ok(())
    }

    pub(super) fn same_projected_2d_recipe(&self, other: &Self) -> bool {
        self.circles.len() == other.circles.len()
            && self
                .circles
                .iter()
                .zip(&other.circles)
                .all(|(a, b)| a.same_recipe(b))
            && self.projected_from_2d.len() == other.projected_from_2d.len()
            && self
                .projected_from_2d
                .iter()
                .zip(&other.projected_from_2d)
                .all(|(a, b)| a.same_recipe(b))
    }
}

fn norm3(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = norm3(v);
    (len.is_finite() && len > 1.0e-9).then_some([v[0] / len, v[1] / len, v[2] / len])
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn orthogonal_axis(normal: [f64; 3]) -> [f64; 3] {
    let ref_axis = if normal[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    normalize3(cross3(normal, ref_axis)).unwrap_or([1.0, 0.0, 0.0])
}

fn same_vec3(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_concentric_circles_and_breaks_link_preserving_curves() {
        let face = SpatialProjectFacePlane {
            face_index: 1,
            origin: [0.5, 0.62, -0.9617],
            x_axis: [1.0, 0.0, 0.0],
            y_axis: [0.0, 1.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        };
        let outer = project_2d_circle_onto_plane(
            SketchEntityId(10),
            [0.5, 0.62, 0.0],
            [0.0, 0.0, 1.0],
            0.4,
            &face,
            false,
        )
        .expect("outer circle");
        let inner = project_2d_circle_onto_plane(
            SketchEntityId(11),
            [0.5, 0.62, 0.0],
            [0.0, 0.0, 1.0],
            0.2,
            &face,
            false,
        )
        .expect("inner circle");
        assert!((outer.center[2] - (-0.9617)).abs() < 1e-9);
        assert!((inner.center[2] - (-0.9617)).abs() < 1e-9);

        let link = SpatialSketchProjectedFrom2d {
            id: SketchEntityId(12),
            source_sketch: DocumentSketchId(3),
            source_sketch_name: "Sketch3".into(),
            target_face: face,
            circle_ids: vec![SketchEntityId(10), SketchEntityId(11)],
            line_ids: Vec::new(),
            point_ids: Vec::new(),
        };
        assert_eq!(link.display_name(), "Project from Sketch3");

        let sketch = SpatialSketch::new(
            DocumentSketchId(4),
            Some("3D Sketch2".into()),
            Vec::new(),
            Vec::new(),
        )
        .expect("sketch")
        .with_circles(vec![outer, inner])
        .expect("circles")
        .with_projected_from_2d(vec![link])
        .expect("link");

        let restored = SpatialSketch::from_recipe(&sketch.recipe()).expect("round trip");
        assert!(restored.same_recipe(&sketch));
        assert_eq!(restored.circles().len(), 2);
        assert_eq!(restored.projected_from_2d().len(), 1);

        let broken = restored
            .without_projected_from_2d(SketchEntityId(12))
            .expect("break link");
        assert!(broken.projected_from_2d().is_empty());
        assert_eq!(broken.circles().len(), 2);
    }
}
