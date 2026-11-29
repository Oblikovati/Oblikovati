// SPDX-License-Identifier: GPL-2.0-only
//! Document-owned spatial sketch points, lines, arcs, and helical curves.
#[path = "spatial_sketch_arc.rs"]
mod arc;
pub use arc::SpatialSketchArc;
#[path = "spatial_sketch_constraints.rs"]
mod constraints;
pub use constraints::{SpatialSketchCoincident, SpatialSketchLengthAnnotation};
#[path = "spatial_sketch_helix.rs"]
mod helix;
pub use helix::{HelixFrame, SpatialSketchHelix};

use std::collections::BTreeSet;

use crate::{document_sketch::DocumentSketchId, sketch::SketchEntityId};

fn default_visible() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

/// A spatial point in the document's working length unit.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchPoint {
    pub id: SketchEntityId,
    pub position: [f64; 3],
}

/// A spatial line references two points in the same sketch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchLine {
    pub id: SketchEntityId,
    pub endpoints: [SketchEntityId; 2],
}

/// Validated spatial point, line, arc, and helical curve geometry for one document sketch.
#[derive(Clone, Debug, PartialEq)]
pub struct SpatialSketch {
    id: DocumentSketchId,
    name: Option<String>,
    points: Vec<SpatialSketchPoint>,
    lines: Vec<SpatialSketchLine>,
    arcs: Vec<SpatialSketchArc>,
    center_points: Vec<SketchEntityId>,
    helices: Vec<SpatialSketchHelix>,
    constraints: Vec<SpatialSketchCoincident>,
    length_annotations: Vec<SpatialSketchLengthAnnotation>,
    visible: bool,
}

/// Serialized spatial geometry, validated when restored into a document.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchRecipe {
    pub id: DocumentSketchId,
    pub name: Option<String>,
    pub points: Vec<SpatialSketchPoint>,
    pub lines: Vec<SpatialSketchLine>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arcs: Vec<SpatialSketchArc>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub center_points: Vec<SketchEntityId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub helices: Vec<SpatialSketchHelix>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<SpatialSketchCoincident>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub length_annotations: Vec<SpatialSketchLengthAnnotation>,
    #[serde(default = "default_visible", skip_serializing_if = "is_true")]
    pub visible: bool,
}

impl SpatialSketch {
    /// Validate a sketch's identity, coordinates, and references.
    /// Example: `SpatialSketch::new(id, Some("Sketch1".into()), points, lines)?`.
    pub fn new(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
    ) -> Result<Self, String> {
        Self::with_geometry(id, name, points, lines, Vec::new(), true)
    }

    /// Validate a sketch including helical curves and visibility.
    /// Example: `SpatialSketch::with_geometry(id, Some("3D Sketch1".into()), pts, lines, helices, true)?`.
    pub fn with_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        helices: Vec<SpatialSketchHelix>,
        visible: bool,
    ) -> Result<Self, String> {
        Self::with_full_geometry(
            id,
            name,
            points,
            lines,
            helices,
            Vec::new(),
            Vec::new(),
            visible,
        )
    }

    /// Validate a sketch including constraints, length annotations, helices, and visibility.
    /// Example: `SpatialSketch::with_full_geometry(id, name, pts, lines, helices, cons, ann, true)?`.
    #[allow(clippy::too_many_arguments)]
    pub fn with_full_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        helices: Vec<SpatialSketchHelix>,
        constraints: Vec<SpatialSketchCoincident>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        Self::with_complete_geometry(
            id,
            name,
            points,
            lines,
            Vec::new(),
            Vec::new(),
            helices,
            constraints,
            length_annotations,
            visible,
        )
    }

    /// Validate a sketch including arcs, center-point flags, helices, constraints, and visibility.
    #[allow(clippy::too_many_arguments)]
    pub fn with_complete_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        arcs: Vec<SpatialSketchArc>,
        center_points: Vec<SketchEntityId>,
        helices: Vec<SpatialSketchHelix>,
        constraints: Vec<SpatialSketchCoincident>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        if id.0 == 0 {
            return Err(format!(
                "spatial sketch {id:?}: expected a nonzero identity"
            ));
        }
        validate_geometry(
            &points,
            &lines,
            &arcs,
            &center_points,
            &helices,
            &constraints,
            &length_annotations,
        )?;
        Ok(Self {
            id,
            name,
            points,
            lines,
            arcs,
            center_points,
            helices,
            constraints,
            length_annotations,
            visible,
        })
    }

    /// Replace points, lines, constraints, and length annotations while preserving arcs and helices.
    pub fn with_lines_and_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        constraints: Vec<SpatialSketchCoincident>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
    ) -> Result<Self, String> {
        Self::with_complete_geometry(
            self.id,
            self.name,
            points,
            lines,
            self.arcs,
            self.center_points,
            self.helices,
            constraints,
            length_annotations,
            self.visible,
        )
    }

    /// Replace points, arcs, and center-point flags while preserving lines, helices, and constraints.
    pub fn with_arcs_and_points(
        self,
        points: Vec<SpatialSketchPoint>,
        arcs: Vec<SpatialSketchArc>,
        center_points: Vec<SketchEntityId>,
    ) -> Result<Self, String> {
        Self::with_complete_geometry(
            self.id,
            self.name,
            points,
            self.lines,
            arcs,
            center_points,
            self.helices,
            self.constraints,
            self.length_annotations,
            self.visible,
        )
    }

    /// Replace the sketch's helical curves after validating identities and parameters.
    /// Example: `sketch.with_helices(vec![helix])?`.
    pub fn with_helices(self, helices: Vec<SpatialSketchHelix>) -> Result<Self, String> {
        Self::with_complete_geometry(
            self.id,
            self.name,
            self.points,
            self.lines,
            self.arcs,
            self.center_points,
            helices,
            self.constraints,
            self.length_annotations,
            self.visible,
        )
    }

    /// Set visibility without modifying geometry; example: `sketch.with_visible(false)`.
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Compare authored coordinates by their exact bits; example: `first.same_recipe(&second)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name == other.name
            && self.visible == other.visible
            && self.lines == other.lines
            && self.center_points == other.center_points
            && self.arcs.len() == other.arcs.len()
            && self
                .arcs
                .iter()
                .zip(&other.arcs)
                .all(|(a, b)| a.same_recipe(b))
            && self.constraints == other.constraints
            && self.length_annotations.len() == other.length_annotations.len()
            && self
                .length_annotations
                .iter()
                .zip(&other.length_annotations)
                .all(|(a, b)| a.same_recipe(b))
            && self.helices.len() == other.helices.len()
            && self
                .helices
                .iter()
                .zip(&other.helices)
                .all(|(a, b)| a.same_recipe(b))
            && self.points.len() == other.points.len()
            && self.points.iter().zip(&other.points).all(|(left, right)| {
                left.id == right.id
                    && left
                        .position
                        .iter()
                        .zip(right.position)
                        .all(|(a, b)| a.to_bits() == b.to_bits())
            })
    }

    /// Capture validated geometry; example: `sketch.recipe()`.
    pub fn recipe(&self) -> SpatialSketchRecipe {
        SpatialSketchRecipe {
            id: self.id,
            name: self.name.clone(),
            points: self.points.clone(),
            lines: self.lines.clone(),
            arcs: self.arcs.clone(),
            center_points: self.center_points.clone(),
            helices: self.helices.clone(),
            constraints: self.constraints.clone(),
            length_annotations: self.length_annotations.clone(),
            visible: self.visible,
        }
    }

    /// Validate saved geometry; example: `SpatialSketch::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &SpatialSketchRecipe) -> Result<Self, String> {
        Self::with_complete_geometry(
            recipe.id,
            recipe.name.clone(),
            recipe.points.clone(),
            recipe.lines.clone(),
            recipe.arcs.clone(),
            recipe.center_points.clone(),
            recipe.helices.clone(),
            recipe.constraints.clone(),
            recipe.length_annotations.clone(),
            recipe.visible,
        )
    }

    /// Return the document sketch identity; example: `sketch.id()`.
    pub fn id(&self) -> DocumentSketchId {
        self.id
    }

    /// Return the source name when known; example: `sketch.name()`.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Return points in source order; example: `sketch.points()`.
    pub fn points(&self) -> &[SpatialSketchPoint] {
        &self.points
    }

    /// Return lines in source order; example: `sketch.lines()`.
    pub fn lines(&self) -> &[SpatialSketchLine] {
        &self.lines
    }

    /// Return 3D arcs in creation order; example: `sketch.arcs()`.
    pub fn arcs(&self) -> &[SpatialSketchArc] {
        &self.arcs
    }

    /// Return point IDs marked as center points; example: `sketch.center_points()`.
    pub fn center_points(&self) -> &[SketchEntityId] {
        &self.center_points
    }

    /// Report whether a point is marked as a center point; example: `sketch.is_center_point(id)`.
    pub fn is_center_point(&self, id: SketchEntityId) -> bool {
        self.center_points.contains(&id)
    }

    /// Look up one 3D arc by entity identity; example: `sketch.arc(id)`.
    pub fn arc(&self, id: SketchEntityId) -> Option<&SpatialSketchArc> {
        self.arcs.iter().find(|arc| arc.id == id)
    }

    /// Return `(center, start, end)` 3D coordinates for an arc in this sketch.
    pub fn arc_points(&self, arc: &SpatialSketchArc) -> Option<([f64; 3], [f64; 3], [f64; 3])> {
        let c = self.point(arc.center)?.position;
        let s = self.point(arc.start)?.position;
        let e = self.point(arc.end)?.position;
        Some((c, s, e))
    }

    /// Return helical curves in source order; example: `sketch.helices()`.
    pub fn helices(&self) -> &[SpatialSketchHelix] {
        &self.helices
    }

    /// Look up one point by entity identity; example: `sketch.point(id)`.
    pub fn point(&self, id: SketchEntityId) -> Option<&SpatialSketchPoint> {
        self.points.iter().find(|point| point.id == id)
    }

    /// Look up one line by entity identity; example: `sketch.line(id)`.
    pub fn line(&self, id: SketchEntityId) -> Option<&SpatialSketchLine> {
        self.lines.iter().find(|line| line.id == id)
    }

    /// Return the 3D endpoint coordinates of a line in this sketch; example: `sketch.line_endpoints(line)`.
    pub fn line_endpoints(&self, line: &SpatialSketchLine) -> Option<([f64; 3], [f64; 3])> {
        let a = self.point(line.endpoints[0])?.position;
        let b = self.point(line.endpoints[1])?.position;
        Some((a, b))
    }

    /// Return 3D coincident constraints in creation order; example: `sketch.constraints()`.
    pub fn constraints(&self) -> &[SpatialSketchCoincident] {
        &self.constraints
    }

    /// Return length annotations in creation order; example: `sketch.length_annotations()`.
    pub fn length_annotations(&self) -> &[SpatialSketchLengthAnnotation] {
        &self.length_annotations
    }

    /// Look up one helical curve by entity identity; example: `sketch.helix(id)`.
    pub fn helix(&self, id: SketchEntityId) -> Option<&SpatialSketchHelix> {
        self.helices.iter().find(|helix| helix.id == id)
    }

    /// Report whether this spatial sketch is visible in the viewport; example: `sketch.visible()`.
    pub fn visible(&self) -> bool {
        self.visible
    }
}

fn validate_geometry(
    points: &[SpatialSketchPoint],
    lines: &[SpatialSketchLine],
    arcs: &[SpatialSketchArc],
    center_points: &[SketchEntityId],
    helices: &[SpatialSketchHelix],
    constraints: &[SpatialSketchCoincident],
    annotations: &[SpatialSketchLengthAnnotation],
) -> Result<(), String> {
    let mut identities = BTreeSet::new();
    for point in points {
        validate_identity(&mut identities, point.id)?;
        if !point.position.iter().all(|value| value.is_finite()) {
            return Err(format!(
                "spatial point {:?} position {:?}: expected three finite coordinates",
                point.id, point.position
            ));
        }
    }
    let point_ids = identities.clone();
    for &cp in center_points {
        if !point_ids.contains(&cp) {
            return Err(format!(
                "spatial center point {cp:?}: expected a point in the same sketch"
            ));
        }
    }
    let mut line_ids = BTreeSet::new();
    for line in lines {
        validate_identity(&mut identities, line.id)?;
        validate_line_endpoints(line, &point_ids)?;
        line_ids.insert(line.id);
    }
    for arc in arcs {
        validate_identity(&mut identities, arc.id)?;
        arc.validate(&point_ids)?;
    }
    for helix in helices {
        validate_identity(&mut identities, helix.id)?;
        helix.validate()?;
    }
    constraints::validate_constraints(
        constraints,
        annotations,
        &point_ids,
        &line_ids,
        &mut identities,
    )
}

fn validate_identity(
    seen: &mut BTreeSet<SketchEntityId>,
    id: SketchEntityId,
) -> Result<(), String> {
    if id.0 == 0 || !seen.insert(id) {
        return Err(format!(
            "spatial sketch entity {id:?}: expected a unique nonzero identity"
        ));
    }
    Ok(())
}

fn validate_line_endpoints(
    line: &SpatialSketchLine,
    points: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for endpoint in line.endpoints {
        if !points.contains(&endpoint) {
            return Err(format!(
                "spatial line {:?} endpoint {endpoint:?}: expected a point in the same sketch",
                line.id
            ));
        }
    }
    Ok(())
}
