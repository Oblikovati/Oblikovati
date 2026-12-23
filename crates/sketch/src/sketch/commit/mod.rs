// SPDX-License-Identifier: GPL-2.0-only
//! Atomic edits of one sketch: each commit works on a copy, and replaces the sketch only when
//! all of its geometry, relations, and identities are valid.
mod corner;
mod fillet;
mod placement;
pub(crate) use placement::PlacedShape;
mod tangent;

use super::{
    Sketch2D, SketchConstraintId, SketchEntityId, SketchError, SketchPointInput,
    SketchPrimitiveCreation,
};
use oblikovati_foundation::{RecipeIdAllocator, RecipeIdError};

pub(crate) use corner::SketchCornerEdit;
pub(crate) use fillet::{SketchArcLineFillet, SketchTFillet};
pub(crate) use tangent::{SketchTangentArc, SketchTangentCircle};

pub(crate) fn entity_id(ids: &mut RecipeIdAllocator) -> Result<SketchEntityId, RecipeIdError> {
    ids.allocate().map(SketchEntityId)
}

pub(crate) fn relation_id(ids: &mut RecipeIdAllocator) -> Result<SketchConstraintId, SketchError> {
    ids.allocate().map(SketchConstraintId).map_err(definition)
}

pub(crate) fn definition(cause: impl std::fmt::Display) -> SketchError {
    SketchError::Definition(cause.to_string())
}

/// Add one curve or point; an owned defining point keeps its identity, so two curves can share it.
pub(crate) fn append_primitive(
    sketch: &mut Sketch2D,
    input: &SketchPrimitiveCreation,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, SketchError> {
    input.validate(sketch)?;
    if let SketchPrimitiveCreation::Point { position } = input {
        let id = entity_id(ids).map_err(definition)?;
        sketch.add_point(id, *position)?;
        return Ok(id);
    }
    let points = input
        .defining_points()
        .into_iter()
        .map(|point| append_defining_point(sketch, point, ids))
        .collect::<Result<Vec<_>, _>>()?;
    let id = entity_id(ids).map_err(definition)?;
    input.append_curve(sketch, id, &points)?;
    Ok(id)
}

fn append_defining_point(
    sketch: &mut Sketch2D,
    point: SketchPointInput,
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, SketchError> {
    let position = match point {
        SketchPointInput::Owned(id) => return Ok(id),
        SketchPointInput::New(position) => position,
    };
    let id = entity_id(ids).map_err(definition)?;
    sketch.add_defining_point(id, position)?;
    Ok(id)
}
