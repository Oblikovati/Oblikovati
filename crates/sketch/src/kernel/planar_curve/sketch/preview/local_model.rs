// SPDX-License-Identifier: GPL-2.0-only
//! Transient scratch `Sketch2D` preview evaluation directly inside `oblikovati-sketch`.

use crate::{
    parameter::ParameterCollection,
    sketch::{
        PlacementPrimitive, Sketch2D, SketchConstraintId, SketchEntityId, SketchPlacementRecipe,
        SketchPointInput, SketchPrimitiveCreation,
    },
};
use oblikovati_solve::nonlinear::{SolveOptions, SolveTermination};

/// Build and solve only this shape, in its own sketch; returns the entities that the user sees.
pub(crate) fn build(
    recipe: &SketchPlacementRecipe,
    options: SolveOptions,
) -> Result<(Sketch2D, Vec<SketchEntityId>), String> {
    recipe.validate().map_err(|cause| cause.to_string())?;
    let mut geometry = Sketch2D::default();
    let (mut next_entity, mut next_constraint) = (1u64, 1u64);
    let points = append_points(&mut geometry, recipe, &mut next_entity)?;
    let members = append_members(&mut geometry, recipe, &points, &mut next_entity)?;
    append_relations(
        &mut geometry,
        recipe,
        &points,
        &members,
        &mut next_constraint,
    )?;
    let solved = solve_scratch(&geometry, options)?;
    verify_seeds(recipe, &solved, &members)?;
    Ok((solved, members))
}

fn verify_seeds(
    recipe: &SketchPlacementRecipe,
    solved: &Sketch2D,
    members: &[SketchEntityId],
) -> Result<(), String> {
    let ctor = crate::kernel::planar_curve::MartensiteSketchConstruction;
    recipe
        .verify_circular_seeds(solved, members, Some(&ctor))
        .map_err(|cause| cause.to_string())
}

fn append_points(
    geometry: &mut Sketch2D,
    recipe: &SketchPlacementRecipe,
    next_id: &mut u64,
) -> Result<Vec<SketchEntityId>, String> {
    let mut ids = Vec::with_capacity(recipe.points.len());
    for &position in &recipe.points {
        let id = alloc_entity(next_id);
        geometry
            .add_defining_point(id, position)
            .map_err(|cause| cause.to_string())?;
        ids.push(id);
    }
    Ok(ids)
}

fn append_members(
    geometry: &mut Sketch2D,
    recipe: &SketchPlacementRecipe,
    points: &[SketchEntityId],
    next_id: &mut u64,
) -> Result<Vec<SketchEntityId>, String> {
    let mut members = Vec::with_capacity(recipe.members.len());
    for member in &recipe.members {
        let primitive = member
            .geometry
            .primitive(points, member.construction, member.centerline)
            .map_err(|cause| cause.to_string())?;
        members.push(append_one_member(geometry, primitive, next_id)?);
    }
    Ok(members)
}

fn append_one_member(
    geometry: &mut Sketch2D,
    primitive: PlacementPrimitive,
    next_id: &mut u64,
) -> Result<SketchEntityId, String> {
    let curve = match primitive {
        PlacementPrimitive::Point(id) => {
            geometry
                .expose_defining_point(id)
                .map_err(|cause| cause.to_string())?;
            return Ok(id);
        }
        PlacementPrimitive::Curve(curve) => curve,
    };
    curve
        .validate(geometry)
        .map_err(|cause| cause.to_string())?;
    append_primitive_curve(geometry, &curve, next_id)
}

fn append_primitive_curve(
    geometry: &mut Sketch2D,
    input: &SketchPrimitiveCreation,
    next_id: &mut u64,
) -> Result<SketchEntityId, String> {
    let mut pts = Vec::new();
    for point in input.defining_points() {
        pts.push(resolve_point_input(geometry, point, input, next_id)?);
    }
    let entity = if matches!(input, SketchPrimitiveCreation::Point { .. }) {
        pts[0]
    } else {
        alloc_entity(next_id)
    };
    input
        .append_curve(geometry, entity, &pts)
        .map_err(|cause| cause.to_string())?;
    Ok(entity)
}

fn resolve_point_input(
    geometry: &mut Sketch2D,
    point: SketchPointInput,
    input: &SketchPrimitiveCreation,
    next_id: &mut u64,
) -> Result<SketchEntityId, String> {
    match point {
        SketchPointInput::Owned(id) => Ok(id),
        SketchPointInput::New(position) => {
            let id = alloc_entity(next_id);
            if matches!(input, SketchPrimitiveCreation::Point { .. }) {
                geometry.add_point(id, position)
            } else {
                geometry.add_defining_point(id, position)
            }
            .map_err(|cause| cause.to_string())?;
            Ok(id)
        }
    }
}

fn append_relations(
    geometry: &mut Sketch2D,
    recipe: &SketchPlacementRecipe,
    points: &[SketchEntityId],
    members: &[SketchEntityId],
    next_cid: &mut u64,
) -> Result<(), String> {
    for relation in &recipe.relations {
        let input = relation
            .resolve(points, members)
            .map_err(|e| e.to_string())?;
        input.validate(geometry).map_err(|e| e.to_string())?;
        let cid = SketchConstraintId(*next_cid);
        *next_cid += 1;
        input.append(geometry, cid).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn solve_scratch(geometry: &Sketch2D, options: SolveOptions) -> Result<Sketch2D, String> {
    let params = ParameterCollection::new(Default::default());
    let solved = geometry
        .solve(&params, options, || false)
        .map_err(|cause| format!("preview solve: {cause}"))?;
    if solved.numerical().termination != SolveTermination::Converged {
        return Err(format!(
            "preview solve {:?}: expected converged placement geometry",
            solved.numerical().termination
        ));
    }
    Ok(solved.into_candidate())
}

fn alloc_entity(next_id: &mut u64) -> SketchEntityId {
    let id = SketchEntityId(*next_id);
    *next_id += 1;
    id
}
