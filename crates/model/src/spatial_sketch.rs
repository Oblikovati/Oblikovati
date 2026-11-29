// SPDX-License-Identifier: GPL-2.0-only
//! Document-owned spatial sketch points, lines, arcs, bends, and helical curves.
#[path = "spatial_sketch_arc.rs"]
mod arc;
pub use arc::SpatialSketchArc;
#[path = "spatial_sketch_bend.rs"]
mod bend;
pub use bend::{ComputedBend, compute_corner_bend, infer_line_axis};
#[path = "spatial_sketch_constraints.rs"]
mod constraints;
pub use constraints::{
    SpatialAxis, SpatialSketchAxisConstraint, SpatialSketchCoincident,
    SpatialSketchLengthAnnotation, SpatialSketchRadiusAnnotation,
};
#[path = "spatial_sketch_helix.rs"]
mod helix;
pub use helix::{HelixFrame, SpatialSketchHelix};
#[path = "spatial_sketch_validate.rs"]
mod validate;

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

/// Validated spatial point, line, arc, bend annotation, and helical curve geometry for one document sketch.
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
    axis_constraints: Vec<SpatialSketchAxisConstraint>,
    length_annotations: Vec<SpatialSketchLengthAnnotation>,
    radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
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
    pub axis_constraints: Vec<SpatialSketchAxisConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub length_annotations: Vec<SpatialSketchLengthAnnotation>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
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
        Self::with_all_geometry(
            id,
            name,
            points,
            lines,
            arcs,
            center_points,
            helices,
            constraints,
            Vec::new(),
            length_annotations,
            Vec::new(),
            visible,
        )
    }

    /// Validate a sketch including bend radius annotations and axis-alignment constraints.
    #[allow(clippy::too_many_arguments)]
    pub fn with_all_geometry(
        id: DocumentSketchId,
        name: Option<String>,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        arcs: Vec<SpatialSketchArc>,
        center_points: Vec<SketchEntityId>,
        helices: Vec<SpatialSketchHelix>,
        constraints: Vec<SpatialSketchCoincident>,
        axis_constraints: Vec<SpatialSketchAxisConstraint>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
        radius_annotations: Vec<SpatialSketchRadiusAnnotation>,
        visible: bool,
    ) -> Result<Self, String> {
        if id.0 == 0 {
            return Err(format!(
                "spatial sketch {id:?}: expected a nonzero identity"
            ));
        }
        validate::validate_geometry(
            &points,
            &lines,
            &arcs,
            &center_points,
            &helices,
            &constraints,
            &axis_constraints,
            &length_annotations,
            &radius_annotations,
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
            axis_constraints,
            length_annotations,
            radius_annotations,
            visible,
        })
    }

    /// Replace points, lines, constraints, and length annotations while preserving arcs, helices, and bend data.
    pub fn with_lines_and_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        constraints: Vec<SpatialSketchCoincident>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
    ) -> Result<Self, String> {
        Self::with_all_geometry(
            self.id,
            self.name,
            points,
            lines,
            self.arcs,
            self.center_points,
            self.helices,
            constraints,
            self.axis_constraints,
            length_annotations,
            self.radius_annotations,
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
        Self::with_all_geometry(
            self.id,
            self.name,
            points,
            self.lines,
            arcs,
            center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }

    /// Replace the sketch's axis-alignment constraints while preserving all other geometry.
    pub fn with_axis_constraints(
        self,
        axis_constraints: Vec<SpatialSketchAxisConstraint>,
    ) -> Result<Self, String> {
        Self::with_all_geometry(
            self.id,
            self.name,
            self.points,
            self.lines,
            self.arcs,
            self.center_points,
            self.helices,
            self.constraints,
            axis_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }

    /// Replace the sketch's helical curves after validating identities and parameters.
    pub fn with_helices(self, helices: Vec<SpatialSketchHelix>) -> Result<Self, String> {
        Self::with_all_geometry(
            self.id,
            self.name,
            self.points,
            self.lines,
            self.arcs,
            self.center_points,
            helices,
            self.constraints,
            self.axis_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }

    /// Rename the sketch without modifying geometry.
    pub fn with_name(mut self, name: Option<String>) -> Self {
        self.name = name;
        self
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
            && self.axis_constraints == other.axis_constraints
            && self.length_annotations.len() == other.length_annotations.len()
            && self
                .length_annotations
                .iter()
                .zip(&other.length_annotations)
                .all(|(a, b)| a.same_recipe(b))
            && self.radius_annotations.len() == other.radius_annotations.len()
            && self
                .radius_annotations
                .iter()
                .zip(&other.radius_annotations)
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
            axis_constraints: self.axis_constraints.clone(),
            length_annotations: self.length_annotations.clone(),
            radius_annotations: self.radius_annotations.clone(),
            visible: self.visible,
        }
    }

    /// Validate saved geometry; example: `SpatialSketch::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &SpatialSketchRecipe) -> Result<Self, String> {
        Self::with_all_geometry(
            recipe.id,
            recipe.name.clone(),
            recipe.points.clone(),
            recipe.lines.clone(),
            recipe.arcs.clone(),
            recipe.center_points.clone(),
            recipe.helices.clone(),
            recipe.constraints.clone(),
            recipe.axis_constraints.clone(),
            recipe.length_annotations.clone(),
            recipe.radius_annotations.clone(),
            recipe.visible,
        )
    }

    pub fn id(&self) -> DocumentSketchId {
        self.id
    }
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub fn points(&self) -> &[SpatialSketchPoint] {
        &self.points
    }
    pub fn lines(&self) -> &[SpatialSketchLine] {
        &self.lines
    }
    pub fn arcs(&self) -> &[SpatialSketchArc] {
        &self.arcs
    }
    pub fn center_points(&self) -> &[SketchEntityId] {
        &self.center_points
    }
    pub fn is_center_point(&self, id: SketchEntityId) -> bool {
        self.center_points.contains(&id)
    }
    pub fn arc(&self, id: SketchEntityId) -> Option<&SpatialSketchArc> {
        self.arcs.iter().find(|arc| arc.id == id)
    }
    pub fn arc_points(&self, arc: &SpatialSketchArc) -> Option<([f64; 3], [f64; 3], [f64; 3])> {
        let c = self.point(arc.center)?.position;
        let s = self.point(arc.start)?.position;
        let e = self.point(arc.end)?.position;
        Some((c, s, e))
    }
    pub fn helices(&self) -> &[SpatialSketchHelix] {
        &self.helices
    }
    pub fn point(&self, id: SketchEntityId) -> Option<&SpatialSketchPoint> {
        self.points.iter().find(|point| point.id == id)
    }
    pub fn line(&self, id: SketchEntityId) -> Option<&SpatialSketchLine> {
        self.lines.iter().find(|line| line.id == id)
    }
    pub fn line_endpoints(&self, line: &SpatialSketchLine) -> Option<([f64; 3], [f64; 3])> {
        let a = self.point(line.endpoints[0])?.position;
        let b = self.point(line.endpoints[1])?.position;
        Some((a, b))
    }
    pub fn constraints(&self) -> &[SpatialSketchCoincident] {
        &self.constraints
    }
    pub fn axis_constraints(&self) -> &[SpatialSketchAxisConstraint] {
        &self.axis_constraints
    }
    pub fn length_annotations(&self) -> &[SpatialSketchLengthAnnotation] {
        &self.length_annotations
    }
    pub fn radius_annotations(&self) -> &[SpatialSketchRadiusAnnotation] {
        &self.radius_annotations
    }
    pub fn radius_annotation(&self, id: SketchEntityId) -> Option<&SpatialSketchRadiusAnnotation> {
        self.radius_annotations.iter().find(|ann| ann.id == id)
    }
    pub fn helix(&self, id: SketchEntityId) -> Option<&SpatialSketchHelix> {
        self.helices.iter().find(|helix| helix.id == id)
    }
    pub fn visible(&self) -> bool {
        self.visible
    }
}
