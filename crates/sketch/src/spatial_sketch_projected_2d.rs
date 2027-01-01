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
    /// Construct a validated 3D sketch circle with an optional in-plane `x_axis` orthonormalized
    /// against `normal`.
    pub(crate) fn from_center_normal_x_axis_radius(
        id: SketchEntityId,
        center: [f64; 3],
        normal: [f64; 3],
        x_axis: Option<[f64; 3]>,
        radius: f64,
        construction: bool,
    ) -> Result<Self, String> {
        let unit_normal = normalize3(normal)
            .ok_or_else(|| format!("spatial circle {id:?}: normal {normal:?} must be nonzero"))?;
        let unit_x = resolve_circle_x_axis(id, unit_normal, x_axis)?;
        Self::new_validated(id, center, unit_normal, unit_x, radius, construction)
    }

    fn new_validated(
        id: SketchEntityId,
        center: [f64; 3],
        normal: [f64; 3],
        x_axis: [f64; 3],
        radius: f64,
        construction: bool,
    ) -> Result<Self, String> {
        let circle = Self {
            id,
            center,
            normal,
            x_axis,
            radius,
            construction,
        };
        circle.validate()?;
        Ok(circle)
    }

    /// Validate identity, finite orthonormal frame vectors, and positive finite radius.
    pub fn validate(&self) -> Result<(), String> {
        if self.id.0 == 0 {
            return Err(format!(
                "spatial circle {:?}: expected a nonzero identity",
                self.id
            ));
        }
        if !self.radius.is_finite() || self.radius <= 0.0 {
            return Err(format!(
                "spatial circle {:?}: expected positive finite radius, got {}",
                self.id, self.radius
            ));
        }
        validate_circle_frame(self.id, self.center, self.normal, self.x_axis)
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

    /// Project a 3D point onto this circle's circumference in its supporting plane.
    pub(crate) fn project_point(&self, p: [f64; 3]) -> [f64; 3] {
        let d = [
            p[0] - self.center[0],
            p[1] - self.center[1],
            p[2] - self.center[2],
        ];
        let n = normalize3(self.normal).unwrap_or([0.0, 0.0, 1.0]);
        let h = dot3(d, n);
        let in_plane = [d[0] - h * n[0], d[1] - h * n[1], d[2] - h * n[2]];
        let dir = normalize3(in_plane).unwrap_or(self.x_axis);
        [
            self.center[0] + dir[0] * self.radius,
            self.center[1] + dir[1] * self.radius,
            self.center[2] + dir[2] * self.radius,
        ]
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
    pub arc_ids: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub point_ids: Vec<SketchEntityId>,
}

impl SpatialSketchProjectedFrom2d {
    /// Browser display label such as `"Project from Sketch3"`.
    pub fn display_name(&self) -> String {
        format!("Project from {}", self.source_sketch_name)
    }

    /// The curves and the points of the projection; example: `link.entity_ids().count()`.
    pub fn entity_ids(&self) -> impl Iterator<Item = SketchEntityId> + '_ {
        let curves = self.circle_ids.iter().chain(&self.line_ids);
        curves.chain(&self.arc_ids).chain(&self.point_ids).copied()
    }

    /// Validate identity, source sketch metadata, and linked entity references.
    pub fn validate(
        &self,
        circle_ids: &BTreeSet<SketchEntityId>,
        (line_ids, arc_ids): (&BTreeSet<SketchEntityId>, &BTreeSet<SketchEntityId>),
        point_ids: &BTreeSet<SketchEntityId>,
    ) -> Result<(), String> {
        self.validate_header()?;
        validate_linked_ids(self.id, "circle", &self.circle_ids, circle_ids)?;
        validate_linked_ids(self.id, "line", &self.line_ids, line_ids)?;
        validate_linked_ids(self.id, "arc", &self.arc_ids, arc_ids)?;
        validate_linked_ids(self.id, "point", &self.point_ids, point_ids)
    }

    fn validate_header(&self) -> Result<(), String> {
        let id = self.id;
        if id.0 == 0 {
            return Err(format!(
                "projected 2D sketch link {id:?}: expected a nonzero identity"
            ));
        }
        if self.source_sketch.0 == 0 {
            return Err(format!(
                "projected 2D sketch link {id:?}: expected a nonzero source sketch id"
            ));
        }
        if self.source_sketch_name.trim().is_empty() {
            return Err(format!(
                "projected 2D sketch link {id:?}: expected a non-empty source sketch name"
            ));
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
            && self.arc_ids == other.arc_ids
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
    let center = project_center_onto_face(center_3d, source_normal, face)?;
    let normal = normalize3(face.normal)
        .ok_or_else(|| "project to 3D sketch: target face normal is zero".to_owned())?;
    let x_axis =
        orthonormalize_x_axis(normal, face.x_axis).unwrap_or_else(|| orthogonal_axis(normal));
    SpatialSketchCircle::new_validated(id, center, normal, x_axis, radius, construction)
}

fn project_center_onto_face(
    center_3d: [f64; 3],
    source_normal: [f64; 3],
    face: &SpatialProjectFacePlane,
) -> Result<[f64; 3], String> {
    project_point_onto_plane_along_vector(center_3d, face.origin, face.normal, source_normal)
        .or_else(|| {
            project_point_onto_plane_along_vector(center_3d, face.origin, face.normal, face.normal)
        })
        .ok_or_else(|| "project to 3D sketch: target face plane has degenerate normal".to_owned())
}

fn require_unique_links(entries: &[SpatialSketchProjectedFrom2d]) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    let twice = entries.iter().find(|entry| !ids.insert(entry.id));
    twice.map_or(Ok(()), |entry| {
        Err(format!(
            "projected 2D sketch link {:?}: expected a unique identity",
            entry.id
        ))
    })
}

impl SpatialSketch {
    /// Return all 3D sketch circles in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.circles(); }
    /// ```
    pub fn circles(&self) -> &[SpatialSketchCircle] {
        &self.extended.circles
    }

    /// Look up a 3D sketch circle by entity identity.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.circle(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn circle(&self, id: SketchEntityId) -> Option<&SpatialSketchCircle> {
        self.extended.circles.iter().find(|c| c.id == id)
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
        self.extended.circles = circles;
        Ok(())
    }

    /// Return all associative 2D-to-3D projection link entries in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.projected_from_2d(); }
    /// ```
    pub fn projected_from_2d(&self) -> &[SpatialSketchProjectedFrom2d] {
        &self.extended.projected_from_2d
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
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.without_projected_from_2d(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn without_projected_from_2d(mut self, id: SketchEntityId) -> Result<Self, String> {
        let links = &mut self.extended.projected_from_2d;
        let before = links.len();
        links.retain(|entry| entry.id != id);
        if links.len() == before {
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
        let circle_ids: BTreeSet<_> = self.extended.circles.iter().map(|c| c.id).collect();
        let line_ids: BTreeSet<_> = self.lines.iter().map(|l| l.id).collect();
        let arc_ids: BTreeSet<_> = self.arcs().iter().map(|a| a.id).collect();
        let point_ids: BTreeSet<_> = self.points.iter().map(|p| p.id).collect();
        require_unique_links(&entries)?;
        for entry in &entries {
            entry.validate(&circle_ids, (&line_ids, &arc_ids), &point_ids)?;
        }
        self.extended.projected_from_2d = entries;
        Ok(())
    }

    pub(super) fn same_projected_2d_recipe(&self, other: &Self) -> bool {
        let (lhs, rhs) = (&self.extended, &other.extended);
        lhs.circles.len() == rhs.circles.len()
            && lhs
                .circles
                .iter()
                .zip(&rhs.circles)
                .all(|(a, b)| a.same_recipe(b))
            && lhs.projected_from_2d.len() == rhs.projected_from_2d.len()
            && lhs
                .projected_from_2d
                .iter()
                .zip(&rhs.projected_from_2d)
                .all(|(a, b)| a.same_recipe(b))
    }
}

use crate::vec3::{cross as cross3, dot as dot3, norm as norm3};

fn resolve_circle_x_axis(
    id: SketchEntityId,
    unit_normal: [f64; 3],
    x_axis: Option<[f64; 3]>,
) -> Result<[f64; 3], String> {
    let Some(raw_x) = x_axis else {
        return Ok(orthogonal_axis(unit_normal));
    };
    orthonormalize_x_axis(unit_normal, raw_x).ok_or_else(|| {
        format!(
            "spatial circle {id:?}: major_axis {raw_x:?} is degenerate or parallel to normal {unit_normal:?}"
        )
    })
}

fn validate_linked_ids(
    owner: SketchEntityId,
    kind: &str,
    ids: &[SketchEntityId],
    valid: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for id in ids {
        if !valid.contains(id) {
            return Err(format!(
                "projected 2D sketch link {owner:?}: {kind} {id:?} not found in sketch"
            ));
        }
    }
    Ok(())
}

fn validate_circle_frame(
    id: SketchEntityId,
    center: [f64; 3],
    normal: [f64; 3],
    x_axis: [f64; 3],
) -> Result<(), String> {
    require_finite_circle_frame(id, [center, normal, x_axis])?;
    let (Some(n), Some(x)) = (normalize3(normal), normalize3(x_axis)) else {
        return Err(format!(
            "spatial circle {id:?}: normal {normal:?} and x_axis {x_axis:?} must be nonzero"
        ));
    };
    require_orthogonal_circle_axes(id, normal, x_axis, dot3(n, x).abs())
}

fn require_finite_circle_frame(id: SketchEntityId, vecs: [[f64; 3]; 3]) -> Result<(), String> {
    if vecs.iter().flatten().any(|v| !v.is_finite()) {
        return Err(format!(
            "spatial circle {id:?}: center, normal, and x_axis must be finite"
        ));
    }
    Ok(())
}

fn require_orthogonal_circle_axes(
    id: SketchEntityId,
    normal: [f64; 3],
    x_axis: [f64; 3],
    ortho: f64,
) -> Result<(), String> {
    if ortho > crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "spatial circle {id:?}: x_axis {x_axis:?} not orthogonal to normal {normal:?} (|dot|={ortho:.3e})"
        ));
    }
    Ok(())
}

fn normalize3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = norm3(v);
    (len.is_finite() && len > crate::tolerances::DIRECTION_TOL).then_some([
        v[0] / len,
        v[1] / len,
        v[2] / len,
    ])
}

fn orthonormalize_x_axis(unit_normal: [f64; 3], raw_x: [f64; 3]) -> Option<[f64; 3]> {
    if !raw_x.iter().all(|v| v.is_finite()) {
        return None;
    }
    let d = dot3(raw_x, unit_normal);
    normalize3([
        raw_x[0] - d * unit_normal[0],
        raw_x[1] - d * unit_normal[1],
        raw_x[2] - d * unit_normal[2],
    ])
}

pub(super) fn orthogonal_axis(normal: [f64; 3]) -> [f64; 3] {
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
#[path = "spatial_sketch_projected_2d_tests.rs"]
mod tests;
