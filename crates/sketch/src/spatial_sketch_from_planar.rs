// SPDX-License-Identifier: GPL-2.0-only
//! `Project to 3D Sketch`: the curves of a 2D sketch on a face, in a new 3D sketch (#4430).

use super::{
    SpatialProjectFacePlane, SpatialSketch, SpatialSketchProjectedFrom2d, SpatialSketchRecipe,
    import::{FlatImport, FlatPlacement, is_part_of_curve},
    project_point_onto_plane_along_vector,
};
use crate::{
    DocumentSketchId, DocumentSketches, PlacedSketch, SketchError, SpatialHostGeometry,
    sketch::{PlanarConstraint, Sketch2D, SketchEntityId, SketchPlane},
    vec3::{cross, norm},
};
use oblikovati_foundation::RecipeIdAllocator;
use std::collections::BTreeSet;

/// tol:angular - a circle on a plane with a larger tilt is an ellipse.
const PARALLEL_SINE: f64 = 1e-9;

impl DocumentSketches {
    /// Project the curves of the 2D sketch `source`, which is on `plane`, onto each face, work
    /// plane, or origin plane in `targets`, along the normal of the sketch. The curves are in one
    /// new 3D sketch with a link to the source.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchPlane, SpatialHostGeometry};
    /// let mut ids = oblikovati_foundation::RecipeIdAllocator::default();
    /// let source = (DocumentSketchId(1), SketchPlane::xy());
    /// let targets = (&SpatialHostGeometry::default(), &["origin/plane/xy".to_owned()][..]);
    /// let refused = DocumentSketches::default().project_to_spatial(source, targets, &mut ids);
    /// assert!(refused.is_err(), "the document has no sketch");
    /// ```
    pub fn project_to_spatial(
        &mut self,
        source: (DocumentSketchId, SketchPlane),
        (host, targets): (&SpatialHostGeometry, &[String]),
        ids: &mut RecipeIdAllocator,
    ) -> Result<DocumentSketchId, SketchError> {
        let targets = targets.iter().map(|it| host.projection_target(it));
        let targets: Result<Vec<_>, _> = targets.collect();
        self.project_onto_planes(source, &targets.map_err(refused)?, ids)
    }

    fn project_onto_planes(
        &mut self,
        (source, plane): (DocumentSketchId, SketchPlane),
        targets: &[SpatialProjectFacePlane],
        ids: &mut RecipeIdAllocator,
    ) -> Result<DocumentSketchId, SketchError> {
        let placed = self.get(source)?;
        let name = format!("3D Sketch{}", self.spatial_sketches().len() + 1);
        let made = projected_sketch((placed, plane), targets, name, ids).map_err(refused)?;
        let id = made.id();
        self.add_spatial(made)?;
        Ok(id)
    }
}

fn refused(cause: String) -> SketchError {
    SketchError::Definition(format!("Project to 3D Sketch: {cause}"))
}

fn projected_sketch(
    (placed, plane): (&PlacedSketch, SketchPlane),
    targets: &[SpatialProjectFacePlane],
    name: String,
    ids: &mut RecipeIdAllocator,
) -> Result<SpatialSketch, String> {
    if targets.is_empty() {
        return Err("expected one target face or more, got 0".into());
    }
    require_supported(placed.geometry())?;
    let id = DocumentSketchId(next(ids)?);
    let mut recipe = SpatialSketch::new(id, Some(name), Vec::new(), Vec::new())?.recipe();
    for target in targets {
        project_onto(placed, plane, target, (&mut recipe, ids))?;
        let link = new_link(placed, target, &recipe, next(ids)?);
        recipe.projected_from_2d.push(link);
    }
    SpatialSketch::from_recipe(&recipe)
}

fn next(ids: &mut RecipeIdAllocator) -> Result<u64, String> {
    ids.allocate().map_err(|cause| cause.to_string())
}

/// A curve that has no projection stops the command, because a lost curve would be silent.
fn require_supported(flat: &Sketch2D) -> Result<(), String> {
    let others = [
        ("ellipse", flat.ellipses().len()),
        ("spline", flat.splines().len() + flat.offset_splines().len()),
        ("equation curve", flat.equation_curves().len()),
    ];
    let Some((kind, count)) = others.into_iter().find(|(_, count)| *count > 0) else {
        let count = flat.lines().len() + flat.arcs().len() + flat.circles().len();
        let is_empty = count == 0 && flat.points().is_empty();
        let refused = || "expected a sketch with geometry, got an empty sketch".to_owned();
        return (!is_empty).then_some(()).ok_or_else(refused);
    };
    Err(format!(
        "expected points, lines, arcs, and circles, got {count} of the kind {kind}"
    ))
}

fn project_onto(
    placed: &PlacedSketch,
    plane: SketchPlane,
    target: &SpatialProjectFacePlane,
    (recipe, ids): (&mut SpatialSketchRecipe, &mut RecipeIdAllocator),
) -> Result<(), String> {
    let flat = placed.geometry();
    require_round_curves_stay_round(flat, plane, target)?;
    let marks = origin_marks(placed).into_iter();
    let without: Vec<_> = marks.filter(|it| !is_part_of_curve(flat, *it)).collect();
    let place = |at| place_on(target, plane, at);
    let placement = FlatPlacement {
        place: &place,
        normal: plane.normal(),
        without: &without,
    };
    FlatImport::new(flat, &placement, recipe, ids)?.add_curves()
}

/// The origin point is a mark of the sketch, and the user did not draw it: a new sketch grounds
/// it, and an opened document can have it as a projection.
fn origin_marks(placed: &PlacedSketch) -> Vec<SketchEntityId> {
    let anchors = placed.point_projections().iter().map(|it| it.anchor);
    let constraints = placed.geometry().constraints().iter();
    let grounded = constraints.filter_map(|it| match &it.relation {
        PlanarConstraint::Ground { points } => match points.as_slice() {
            [only] if only.position == [0.0; 2] => Some(only.id),
            _ => None,
        },
        _ => None,
    });
    anchors.chain(grounded).collect()
}

fn require_round_curves_stay_round(
    flat: &Sketch2D,
    plane: SketchPlane,
    target: &SpatialProjectFacePlane,
) -> Result<(), String> {
    let has_none = flat.circles().is_empty() && flat.arcs().is_empty();
    let sine = norm(cross(plane.normal(), target.normal)) / norm(target.normal);
    if has_none || sine <= PARALLEL_SINE {
        return Ok(());
    }
    Err(format!(
        "expected a face parallel to the sketch for its circles and arcs, got the normal {:?}",
        target.normal
    ))
}

fn place_on(
    target: &SpatialProjectFacePlane,
    plane: SketchPlane,
    at: [f64; 2],
) -> Result<[f64; 3], String> {
    let at = plane.to_model(at).map_err(|cause| cause.to_string())?;
    let (origin, normal) = (target.origin, target.normal);
    let placed = project_point_onto_plane_along_vector(at, origin, normal, plane.normal());
    placed.ok_or_else(|| {
        format!("expected a face that is not edge-on to the sketch, got the normal {normal:?}")
    })
}

/// The link has all the geometry that no link before it has.
fn new_link(
    placed: &PlacedSketch,
    target: &SpatialProjectFacePlane,
    recipe: &SpatialSketchRecipe,
    id: u64,
) -> SpatialSketchProjectedFrom2d {
    let links = recipe.projected_from_2d.iter();
    let known: BTreeSet<_> = links.flat_map(|link| link.entity_ids()).collect();
    let new = |all: Vec<SketchEntityId>| all.into_iter().filter(|id| !known.contains(id)).collect();
    SpatialSketchProjectedFrom2d {
        id: SketchEntityId(id),
        source_sketch: placed.id(),
        source_sketch_name: placed.name().to_owned(),
        target_face: *target,
        circle_ids: new(recipe.circles.iter().map(|it| it.id).collect()),
        line_ids: new(recipe.lines.iter().map(|it| it.id).collect()),
        arc_ids: new(recipe.arcs.iter().map(|it| it.id).collect()),
        point_ids: new(recipe.points.iter().map(|it| it.id).collect()),
    }
}

#[cfg(test)]
#[path = "spatial_sketch_from_planar_tests.rs"]
mod tests;
