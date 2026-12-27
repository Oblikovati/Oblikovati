// SPDX-License-Identifier: GPL-2.0-only
//! Ends that two or more curves of a 3D sketch share as one point (#4431).
//!
//! Such an end has no relation row, but for the user it is a Coincident relation: it has a mark,
//! and the user can delete it.

use super::{SpatialSketchArc, SpatialSketchLine, SpatialSketchPoint, SpatialSketchRecipe};
use crate::{SketchError, sketch::SketchEntityId};
use oblikovati_foundation::RecipeIdAllocator;

/// The curves that start or end at `point`.
pub(crate) fn curves_at(
    lines: &[SpatialSketchLine],
    arcs: &[SpatialSketchArc],
    point: SketchEntityId,
) -> Vec<SketchEntityId> {
    let lines = lines.iter().filter(|line| line.endpoints.contains(&point));
    let arcs = arcs
        .iter()
        .filter(|arc| [arc.start, arc.end].contains(&point));
    let lines = lines.map(|line| line.id);
    lines.chain(arcs.map(|arc| arc.id)).collect()
}

/// Give each curve at `point` its own end, and tell if two or more curves shared it. The first
/// curve keeps the point with its relations.
pub(super) fn split_shared_end(
    recipe: &mut SpatialSketchRecipe,
    point: SketchEntityId,
    ids: &mut RecipeIdAllocator,
) -> Result<bool, SketchError> {
    let curves = curves_at(&recipe.lines, &recipe.arcs, point);
    let Some(shared) = recipe.points.iter().find(|row| row.id == point).copied() else {
        return Ok(false);
    };
    for curve in curves.iter().skip(1) {
        let id = ids.allocate().map_err(|cause| {
            SketchError::Definition(format!("new end of curve {}: {cause}", curve.0))
        })?;
        let id = SketchEntityId(id);
        recipe.points.push(SpatialSketchPoint { id, ..shared });
        replace_end(recipe, *curve, [point, id]);
    }
    Ok(curves.len() > 1)
}

fn replace_end(
    recipe: &mut SpatialSketchRecipe,
    curve: SketchEntityId,
    [old, new]: [SketchEntityId; 2],
) {
    let line = recipe.lines.iter_mut().filter(|line| line.id == curve);
    let of_line = line.flat_map(|line| line.endpoints.iter_mut());
    let arc = recipe.arcs.iter_mut().filter(|arc| arc.id == curve);
    let of_arc = arc.flat_map(|arc| [&mut arc.start, &mut arc.end]);
    for end in of_line.chain(of_arc).filter(|end| **end == old) {
        *end = new;
    }
}
