// SPDX-License-Identifier: GPL-2.0-only
//! Geometry validation helpers for `SpatialSketch`.
use std::collections::BTreeSet;

use super::{
    SpatialSketch, SpatialSketchArc, SpatialSketchAxisConstraint, SpatialSketchCoincident,
    SpatialSketchColinearConstraint, SpatialSketchControlVertexSpline,
    SpatialSketchEqualConstraint, SpatialSketchFixConstraint, SpatialSketchHelix,
    SpatialSketchLengthAnnotation, SpatialSketchLine, SpatialSketchParallelConstraint,
    SpatialSketchPerpendicularConstraint, SpatialSketchPoint, SpatialSketchRadiusAnnotation,
    SpatialSketchRecipe, SpatialSketchTangentConstraint, constraints, equal, parallel,
    perpendicular, tangent,
};
use crate::sketch::SketchEntityId;

#[allow(clippy::too_many_arguments)]
pub(super) fn validate_geometry(
    points: &[SpatialSketchPoint],
    lines: &[SpatialSketchLine],
    arcs: &[SpatialSketchArc],
    splines: &[SpatialSketchControlVertexSpline],
    center_points: &[SketchEntityId],
    helices: &[SpatialSketchHelix],
    constraints_list: &[SpatialSketchCoincident],
    axis_constraints: &[SpatialSketchAxisConstraint],
    fix_constraints: &[SpatialSketchFixConstraint],
    colinear_constraints: &[SpatialSketchColinearConstraint],
    equal_constraints: &[SpatialSketchEqualConstraint],
    parallel_constraints: &[SpatialSketchParallelConstraint],
    perpendicular_constraints: &[SpatialSketchPerpendicularConstraint],
    tangent_constraints: &[SpatialSketchTangentConstraint],
    annotations: &[SpatialSketchLengthAnnotation],
    radius_annotations: &[SpatialSketchRadiusAnnotation],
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
    let mut arc_ids = BTreeSet::new();
    for arc in arcs {
        validate_identity(&mut identities, arc.id)?;
        arc.validate(&point_ids)?;
        arc_ids.insert(arc.id);
    }
    let mut spline_ids = BTreeSet::new();
    for spline in splines {
        validate_identity(&mut identities, spline.id)?;
        spline.validate(&point_ids)?;
        spline_ids.insert(spline.id);
    }
    for helix in helices {
        validate_identity(&mut identities, helix.id)?;
        helix.validate()?;
    }
    constraints::validate_constraints(
        constraints_list,
        axis_constraints,
        fix_constraints,
        colinear_constraints,
        annotations,
        radius_annotations,
        &point_ids,
        &line_ids,
        &arc_ids,
        &mut identities,
    )?;
    equal::validate_equal_constraints(equal_constraints, &line_ids, &arc_ids, &mut identities)?;
    parallel::validate_parallel_constraints(parallel_constraints, &line_ids, &mut identities)?;
    perpendicular::validate_perpendicular_constraints(
        perpendicular_constraints,
        &line_ids,
        &mut identities,
    )?;
    tangent::validate_tangent_constraints(
        tangent_constraints,
        &line_ids,
        &arc_ids,
        &spline_ids,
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
    let [start, end] = line.endpoints;
    if start == end {
        return Err(format!(
            "spatial line {:?} repeats endpoint {start:?}: expected two distinct points",
            line.id
        ));
    }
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

impl SpatialSketch {
    /// Compare authored coordinates by their exact bits; example: `first.same_recipe(&second)`.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name == other.name
            && self.visible == other.visible
            && self.lines == other.lines
            && self.splines == other.splines
            && self.curves_on_face == other.curves_on_face
            && self.included_curves.len() == other.included_curves.len()
            && self
                .included_curves
                .iter()
                .zip(&other.included_curves)
                .all(|(a, b)| a.same_recipe(b))
            && self.intersection_curves == other.intersection_curves
            && self.projected_curves.len() == other.projected_curves.len()
            && self
                .projected_curves
                .iter()
                .zip(&other.projected_curves)
                .all(|(a, b)| a.same_recipe(b))
            && self.same_projected_2d_recipe(other)
            && self.silhouette_curves == other.silhouette_curves
            && self.equation_curves.len() == other.equation_curves.len()
            && self
                .equation_curves
                .iter()
                .zip(&other.equation_curves)
                .all(|(a, b)| a.same_recipe(b))
            && self.center_points == other.center_points
            && self.arcs.len() == other.arcs.len()
            && self
                .arcs
                .iter()
                .zip(&other.arcs)
                .all(|(a, b)| a.same_recipe(b))
            && self.constraints == other.constraints
            && self.axis_constraints == other.axis_constraints
            && self.fix_constraints == other.fix_constraints
            && self.colinear_constraints == other.colinear_constraints
            && self.equal_constraints == other.equal_constraints
            && self.parallel_constraints == other.parallel_constraints
            && self.perpendicular_constraints == other.perpendicular_constraints
            && self.tangent_constraints == other.tangent_constraints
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
            && self.on_face_constraints == other.on_face_constraints
            && self.smooth_constraints == other.smooth_constraints
            && self.dimensions.len() == other.dimensions.len()
            && self
                .dimensions
                .iter()
                .zip(&other.dimensions)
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
            splines: self.splines.clone(),
            curves_on_face: self.curves_on_face.clone(),
            included_curves: self.included_curves.clone(),
            intersection_curves: self.intersection_curves.clone(),
            projected_curves: self.projected_curves.clone(),
            circles: self.circles.clone(),
            projected_from_2d: self.projected_from_2d.clone(),
            silhouette_curves: self.silhouette_curves.clone(),
            equation_curves: self.equation_curves.clone(),
            center_points: self.center_points.clone(),
            helices: self.helices.clone(),
            constraints: self.constraints.clone(),
            axis_constraints: self.axis_constraints.clone(),
            fix_constraints: self.fix_constraints.clone(),
            colinear_constraints: self.colinear_constraints.clone(),
            equal_constraints: self.equal_constraints.clone(),
            parallel_constraints: self.parallel_constraints.clone(),
            perpendicular_constraints: self.perpendicular_constraints.clone(),
            tangent_constraints: self.tangent_constraints.clone(),
            on_face_constraints: self.on_face_constraints.clone(),
            smooth_constraints: self.smooth_constraints.clone(),
            length_annotations: self.length_annotations.clone(),
            radius_annotations: self.radius_annotations.clone(),
            dimensions: self.dimensions.clone(),
            visible: self.visible,
        }
    }

    /// Validate saved geometry; example: `SpatialSketch::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &SpatialSketchRecipe) -> Result<Self, String> {
        let mut built = Self::build_validated(
            recipe.id,
            recipe.name.clone(),
            recipe.points.clone(),
            recipe.lines.clone(),
            recipe.arcs.clone(),
            recipe.splines.clone(),
            recipe.center_points.clone(),
            recipe.helices.clone(),
            recipe.constraints.clone(),
            recipe.axis_constraints.clone(),
            recipe.fix_constraints.clone(),
            recipe.colinear_constraints.clone(),
            recipe.equal_constraints.clone(),
            recipe.parallel_constraints.clone(),
            recipe.perpendicular_constraints.clone(),
            recipe.tangent_constraints.clone(),
            recipe.length_annotations.clone(),
            recipe.radius_annotations.clone(),
            recipe.visible,
        )?;
        built.set_validated_dimensions(recipe.dimensions.clone())?;
        built.set_validated_on_face_constraints(recipe.on_face_constraints.clone())?;
        built.set_validated_smooth_constraints(recipe.smooth_constraints.clone())?;
        built.set_validated_curves_on_face(recipe.curves_on_face.clone())?;
        built.set_validated_included_curves(recipe.included_curves.clone())?;
        built.set_validated_intersection_curves(recipe.intersection_curves.clone())?;
        built.set_validated_projected_curves(recipe.projected_curves.clone())?;
        built.set_validated_circles(recipe.circles.clone())?;
        built.set_validated_projected_from_2d(recipe.projected_from_2d.clone())?;
        built.set_validated_silhouette_curves(recipe.silhouette_curves.clone())?;
        built.set_validated_equation_curves(recipe.equation_curves.clone())?;
        Ok(built)
    }

    pub fn fix_constraints(&self) -> &[SpatialSketchFixConstraint] {
        &self.fix_constraints
    }

    /// Return whether `entity` (point, line, or arc) has an active 3D Fix constraint.
    /// Example: `sketch.is_entity_fixed(line.id)`.
    pub fn is_entity_fixed(&self, entity: SketchEntityId) -> bool {
        self.fix_constraints.iter().any(|fix| fix.entity == entity)
    }

    pub fn colinear_constraints(&self) -> &[SpatialSketchColinearConstraint] {
        &self.colinear_constraints
    }

    pub fn equal_constraints(&self) -> &[SpatialSketchEqualConstraint] {
        &self.equal_constraints
    }

    pub fn parallel_constraints(&self) -> &[SpatialSketchParallelConstraint] {
        &self.parallel_constraints
    }

    pub fn perpendicular_constraints(&self) -> &[SpatialSketchPerpendicularConstraint] {
        &self.perpendicular_constraints
    }

    /// Replace the sketch's axis-alignment constraints while preserving all other geometry.
    pub fn with_axis_constraints(
        self,
        axis_constraints: Vec<SpatialSketchAxisConstraint>,
    ) -> Result<Self, String> {
        let mut built = Self::build_validated(
            self.id,
            self.name,
            self.points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )?;
        built.set_validated_dimensions(self.dimensions)?;
        Ok(built)
    }

    /// Replace the sketch's helical curves after validating identities and parameters.
    pub fn with_helices(self, helices: Vec<SpatialSketchHelix>) -> Result<Self, String> {
        Self::build_validated(
            self.id,
            self.name,
            self.points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            helices,
            self.constraints,
            self.axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }

    /// Replace the sketch's fix constraints while preserving all other geometry.
    pub fn with_fix_constraints(
        self,
        fix_constraints: Vec<SpatialSketchFixConstraint>,
    ) -> Result<Self, String> {
        Self::build_validated(
            self.id,
            self.name,
            self.points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }

    /// Replace points and colinear constraints while preserving all other sketch geometry.
    pub fn with_points_and_colinear_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        colinear_constraints: Vec<SpatialSketchColinearConstraint>,
    ) -> Result<Self, String> {
        Self::build_validated(
            self.id,
            self.name,
            points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            self.fix_constraints,
            colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }

    /// Replace points, arcs, and equal constraints while preserving all other sketch geometry.
    pub fn with_points_arcs_and_equal_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        arcs: Vec<SpatialSketchArc>,
        equal_constraints: Vec<SpatialSketchEqualConstraint>,
    ) -> Result<Self, String> {
        Self::build_validated(
            self.id,
            self.name,
            points,
            self.lines,
            arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }

    /// Replace points and parallel constraints while preserving all other sketch geometry.
    pub fn with_points_and_parallel_constraints(
        self,
        points: Vec<SpatialSketchPoint>,
        parallel_constraints: Vec<SpatialSketchParallelConstraint>,
    ) -> Result<Self, String> {
        Self::build_validated(
            self.id,
            self.name,
            points,
            self.lines,
            self.arcs,
            self.splines,
            self.center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )
    }
}
