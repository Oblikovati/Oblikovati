// SPDX-License-Identifier: GPL-2.0-only
//! Removal of points, curves, and dimensions of a 3D sketch with all that depends on them (#4430).

use super::{SpatialSketch, SpatialSketchDimensionKind as Measure, SpatialSketchRecipe};
use crate::{DocumentSketches, SketchError, sketch::SketchEntityId};
use std::collections::BTreeSet;

type Ids = BTreeSet<SketchEntityId>;

impl DocumentSketches {
    /// Delete the points, curves, and dimensions `ids` of the edited 3D sketch. A curve goes with
    /// each of its points, and a point goes when its last curve goes. The relations and the
    /// dimensions of deleted geometry go too.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let mut sketches = DocumentSketches::default();
    /// let refused = sketches.delete_spatial_entities(&[7].into());
    /// assert!(refused.is_err(), "no 3D sketch is open");
    /// ```
    pub fn delete_spatial_entities(&mut self, ids: &BTreeSet<u64>) -> Result<(), SketchError> {
        let open = self.spatial_sketches().iter().find(|it| it.editing());
        let open = open.ok_or_else(|| {
            SketchError::Definition(format!("entities {ids:?}: expected an open 3D sketch"))
        })?;
        let mut recipe = open.recipe();
        let selected: Ids = ids.iter().copied().map(SketchEntityId).collect();
        require_known(&recipe, &selected)?;
        let retired = with_dependents(&recipe, selected);
        drop_entities(&mut recipe, &retired);
        let updated = SpatialSketch::from_recipe(&recipe).map_err(SketchError::Definition)?;
        self.replace_spatial(updated).map(|_| ())
    }
}

fn require_known(recipe: &SpatialSketchRecipe, selected: &Ids) -> Result<(), SketchError> {
    let mut known: Ids = curve_points(recipe).into_iter().map(|(id, _)| id).collect();
    known.extend(recipe.points.iter().map(|row| row.id));
    known.extend(recipe.dimensions.iter().map(|row| row.id));
    match selected.difference(&known).next() {
        None => Ok(()),
        Some(id) => Err(SketchError::Definition(format!(
            "entity {}: expected a point, a curve, or a dimension of the open 3D sketch",
            id.0
        ))),
    }
}

/// Each curve with the points that hold it.
pub(super) fn curve_points(
    recipe: &SpatialSketchRecipe,
) -> Vec<(SketchEntityId, Vec<SketchEntityId>)> {
    let mut rows = Vec::new();
    rows.extend(recipe.lines.iter().map(|it| (it.id, it.endpoints.into())));
    let arcs = recipe.arcs.iter();
    rows.extend(arcs.map(|it| (it.id, vec![it.center, it.start, it.end])));
    let splines = recipe.splines.iter();
    rows.extend(splines.map(|it| (it.id, it.control_vertices.clone())));
    let equations = recipe.equation_curves.iter();
    rows.extend(equations.map(|it| (it.id, vec![it.start_point, it.end_point])));
    let included = recipe.included_curves.iter();
    rows.extend(included.map(|it| (it.id, it.endpoints.into())));
    let intersections = recipe.intersection_curves.iter();
    rows.extend(intersections.map(|it| (it.id, it.endpoints.into())));
    let on_face = recipe.curves_on_face.iter();
    rows.extend(on_face.map(|it| (it.id, it.fit_points.clone())));
    rows.extend(curves_without_points(recipe).map(|id| (id, Vec::new())));
    rows
}

fn curves_without_points(recipe: &SpatialSketchRecipe) -> impl Iterator<Item = SketchEntityId> {
    let circles = recipe.circles.iter().map(|it| it.id);
    let helices = recipe.helices.iter().map(|it| it.id);
    let projected = recipe.projected_curves.iter().map(|it| it.id);
    let silhouettes = recipe.silhouette_curves.iter().map(|it| it.id);
    circles.chain(helices).chain(projected).chain(silhouettes)
}

/// The selection with the curves of its points, the projections of its curves, and the points
/// that no other curve uses.
fn with_dependents(recipe: &SpatialSketchRecipe, selected: Ids) -> Ids {
    let curves = curve_points(recipe);
    let mut retired = selected.clone();
    let on_selected = |points: &[SketchEntityId]| points.iter().any(|id| selected.contains(id));
    let broken = curves.iter().filter(|(_, points)| on_selected(points));
    retired.extend(broken.map(|(id, _)| *id));
    while let Some(id) = projection_of(recipe, &retired) {
        retired.insert(id);
    }
    let (gone, stay): (Vec<_>, Vec<_>) = curves.iter().partition(|(id, _)| retired.contains(id));
    let used: Ids = stay
        .iter()
        .flat_map(|(_, points)| points)
        .copied()
        .collect();
    let own = gone.iter().flat_map(|(_, points)| points).copied();
    retired.extend(own.filter(|id| !used.contains(id)));
    retired
}

/// A curve that stays although the curve that it projects goes.
fn projection_of(recipe: &SpatialSketchRecipe, retired: &Ids) -> Option<SketchEntityId> {
    let mut curves = recipe.projected_curves.iter();
    let lost = curves.find(|it| retired.contains(&it.source_line) && !retired.contains(&it.id));
    lost.map(|it| it.id)
}

/// Remove the rows of `gone`, the curves on its points, and the rows that measure or relate it.
pub(crate) fn drop_entities(recipe: &mut SpatialSketchRecipe, gone: &BTreeSet<SketchEntityId>) {
    let stays = |id: &SketchEntityId| !gone.contains(id);
    recipe.points.retain(|it| stays(&it.id));
    recipe
        .lines
        .retain(|it| stays(&it.id) && it.endpoints.iter().all(stays));
    recipe
        .arcs
        .retain(|it| [it.id, it.center, it.start, it.end].iter().all(stays));
    recipe
        .splines
        .retain(|it| stays(&it.id) && it.control_vertices.iter().all(stays));
    recipe.equation_curves.retain(|it| stays(&it.id));
    recipe.spline_handles.retain(|it| stays(&it.spline));
    drop_other_curves(recipe, gone);
    drop_basic_relations(recipe, gone);
    drop_pair_relations(recipe, gone);
    drop_measures(recipe, gone);
}

fn drop_other_curves(recipe: &mut SpatialSketchRecipe, gone: &Ids) {
    let stays = |id: &SketchEntityId| !gone.contains(id);
    recipe.included_curves.retain(|it| stays(&it.id));
    recipe.intersection_curves.retain(|it| stays(&it.id));
    recipe.curves_on_face.retain(|it| stays(&it.id));
    recipe.projected_curves.retain(|it| stays(&it.id));
    recipe.silhouette_curves.retain(|it| stays(&it.id));
    recipe.circles.retain(|it| stays(&it.id));
    recipe.helices.retain(|it| stays(&it.id));
    recipe.center_points.retain(stays);
    recipe
        .planar_point_links
        .retain(|it| stays(&it.spatial_point));
    for group in &mut recipe.projected_from_2d {
        group.circle_ids.retain(stays);
        group.line_ids.retain(stays);
        group.arc_ids.retain(stays);
        group.point_ids.retain(stays);
    }
}

fn drop_measures(recipe: &mut SpatialSketchRecipe, gone: &Ids) {
    let stays = |id: &SketchEntityId| !gone.contains(id);
    recipe.length_annotations.retain(|it| stays(&it.line));
    recipe.radius_annotations.retain(|it| stays(&it.arc));
    recipe.dimensions.retain(|it| {
        stays(&it.id)
            && match it.kind {
                Measure::Length { line } => stays(&line),
                Measure::Radius { arc } => stays(&arc),
                Measure::Angle {
                    first_line,
                    second_line,
                } => stays(&first_line) && stays(&second_line),
            }
    });
}

fn drop_basic_relations(recipe: &mut SpatialSketchRecipe, gone: &Ids) {
    let stays = |id: &SketchEntityId| !gone.contains(id);
    recipe
        .constraints
        .retain(|it| stays(&it.point) && stays(&it.curve));
    recipe.axis_constraints.retain(|it| stays(&it.line));
    recipe.fix_constraints.retain(|it| stays(&it.entity));
    recipe.on_face_constraints.retain(|it| stays(&it.point));
    recipe
        .equal_constraints
        .retain(|it| stays(&it.first_entity) && stays(&it.second_entity));
}

fn drop_pair_relations(recipe: &mut SpatialSketchRecipe, gone: &Ids) {
    let stays = |id: &SketchEntityId| !gone.contains(id);
    recipe
        .colinear_constraints
        .retain(|it| stays(&it.first_line) && stays(&it.second_line));
    recipe
        .parallel_constraints
        .retain(|it| stays(&it.first_line) && stays(&it.second_line));
    recipe
        .perpendicular_constraints
        .retain(|it| stays(&it.first_line) && stays(&it.second_line));
    recipe
        .tangent_constraints
        .retain(|it| stays(&it.spline) && stays(&it.connected_curve));
    recipe
        .smooth_constraints
        .retain(|it| stays(&it.spline) && stays(&it.connected_curve));
}

#[cfg(test)]
#[path = "spatial_sketch_delete_entities_tests.rs"]
mod tests;
