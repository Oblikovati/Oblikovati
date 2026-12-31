// SPDX-License-Identifier: GPL-2.0-only
//! The mirrored half of a control-vertex sculpt (#4405).
//!
//! The control net must have a vertex at the mirrored place of each moved one. Without it the
//! result is not symmetric, thus the sculpt is refused.
use crate::{
    surfacing::{
        SymmetryPlane,
        primary_surfaces::{NurbsSurfacePatch, PrimarySurfaceError},
    },
    tolerances::SPATIAL_CLOSURE_TOL_CM,
    vec3,
};

/// The row and the column of a control vertex.
pub(super) type VertexPlace = (usize, usize);

/// A control vertex, its move in cm in the directions of the part, and its new weight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MovedVertex {
    pub place: VertexPlace,
    pub by: [f64; 3],
    pub weight: Option<f64>,
}

fn height(plane: &SymmetryPlane, at: [f64; 3]) -> f64 {
    vec3::dot(vec3::sub(at, plane.origin), plane.normal)
}

/// `direction` seen in the mirror.
fn reflect(plane: &SymmetryPlane, direction: [f64; 3]) -> [f64; 3] {
    let across = vec3::dot(direction, plane.normal);
    vec3::sub(direction, vec3::scale(plane.normal, 2.0 * across))
}

/// The control vertex at the mirrored place of `place`.
fn partner(
    base: &NurbsSurfacePatch,
    plane: &SymmetryPlane,
    place: VertexPlace,
) -> Result<VertexPlace, PrimarySurfaceError> {
    let at = base.cv_grid[place.0][place.1];
    let across = vec3::scale(plane.normal, -2.0 * height(plane, at));
    let mirrored = vec3::add(at, across);
    let rows = base.cv_grid.iter().enumerate();
    let mut vertices = rows.flat_map(|(u, row)| (0..row.len()).map(move |v| ((u, v), row[v])));
    let found = vertices.find(|(_, it)| vec3::dist(*it, mirrored) <= SPATIAL_CLOSURE_TOL_CM);
    found.map(|(place, _)| place).ok_or_else(|| {
        PrimarySurfaceError::InvalidInput(format!(
            "cvSculpt symmetry: no control vertex at {mirrored:?} cm for the vertex {place:?}: \
             expected a control net that is symmetric to the plane"
        ))
    })
}

/// The moves of the half with the vertex `anchor`, and the same moves in the other half. A vertex on
/// the plane stays on it.
pub(super) fn with_mirrored_half(
    base: &NurbsSurfacePatch,
    plane: &SymmetryPlane,
    (u, v): VertexPlace,
    moves: &[MovedVertex],
) -> Result<Vec<MovedVertex>, PrimarySurfaceError> {
    let is_below = height(plane, base.cv_grid[u][v]) < -SPATIAL_CLOSURE_TOL_CM;
    let half = if is_below { -1.0 } else { 1.0 };
    let pairs = moves.iter().map(|one| both_sides(base, plane, half, one));
    let pairs = pairs.collect::<Result<Vec<_>, _>>()?;
    Ok(pairs.concat())
}

/// `one` with its mirrored move; nothing when it is not in `half`, because the mirror gives it.
fn both_sides(
    base: &NurbsSurfacePatch,
    plane: &SymmetryPlane,
    half: f64,
    one: &MovedVertex,
) -> Result<Vec<MovedVertex>, PrimarySurfaceError> {
    let (u, v) = one.place;
    let side = half * height(plane, base.cv_grid[u][v]);
    let mirrored = reflect(plane, one.by);
    if side.abs() <= SPATIAL_CLOSURE_TOL_CM {
        let by = vec3::scale(vec3::add(one.by, mirrored), 0.5);
        return Ok(vec![MovedVertex { by, ..*one }]);
    }
    if side < 0.0 {
        return Ok(Vec::new());
    }
    let (place, by) = (partner(base, plane, one.place)?, mirrored);
    Ok(vec![*one, MovedVertex { place, by, ..*one }])
}

#[cfg(test)]
#[path = "cv_sculpt_symmetry_tests.rs"]
mod tests;
