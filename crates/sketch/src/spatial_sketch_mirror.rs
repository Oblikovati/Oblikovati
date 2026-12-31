// SPDX-License-Identifier: GPL-2.0-only
//! Mirrored copies of points and curves of a 3D sketch across a plane (#4430).

#[path = "spatial_sketch_mirror_copies.rs"]
mod copies;
#[path = "spatial_sketch_mirror_equation.rs"]
mod equation;

use super::{SpatialSketch, SpatialSketchRecipe, delete_entities::curve_points};
use crate::{SketchError, sketch::SketchEntityId, vec3, vec3::Vec3};
use oblikovati_foundation::RecipeIdAllocator;
use std::collections::BTreeSet;

type Ids = BTreeSet<SketchEntityId>;

/// The plane of the mirror: a position on it and its unit normal.
#[derive(Clone, Copy, Debug)]
struct MirrorPlane {
    origin: [f64; 3],
    normal: [f64; 3],
}

impl MirrorPlane {
    fn new([origin, normal]: [[f64; 3]; 2]) -> Result<Self, SketchError> {
        let unit = Vec3::normalize(normal, crate::tolerances::DIRECTION_TOL)
            .filter(|unit| unit.iter().chain(&origin).all(|value| value.is_finite()));
        let normal = unit.ok_or_else(|| {
            SketchError::Definition(format!(
                "mirror plane at {origin:?} with normal {normal:?}: \
                 expected a finite position and a nonzero normal"
            ))
        })?;
        Ok(Self { origin, normal })
    }

    fn point(self, at: [f64; 3]) -> [f64; 3] {
        let distance = vec3::dot(vec3::sub(at, self.origin), self.normal);
        vec3::sub(at, vec3::scale(self.normal, 2.0 * distance))
    }

    fn direction(self, along: [f64; 3]) -> [f64; 3] {
        let distance = vec3::dot(along, self.normal);
        vec3::sub(along, vec3::scale(self.normal, 2.0 * distance))
    }

    /// A mirror changes the hand of a turn, thus the axis of the same turn points the other way.
    fn turn_axis(self, axis: [f64; 3]) -> [f64; 3] {
        vec3::scale(self.direction(axis), -1.0)
    }
}

impl SpatialSketch {
    /// This sketch with mirrored copies of the points and curves `ids`, and the identities of the
    /// new ones. `plane` is a position on the plane and its normal. Curves that share a point also
    /// share its copy. The copy of a curve that follows the model does not follow it, because the
    /// model has no edge there.
    pub(crate) fn with_mirrored_entities(
        &self,
        ids: &BTreeSet<u64>,
        plane: [[f64; 3]; 2],
        allocator: &mut RecipeIdAllocator,
    ) -> Result<(Self, Vec<u64>), SketchError> {
        let plane = MirrorPlane::new(plane)?;
        let selected: Ids = ids.iter().copied().map(SketchEntityId).collect();
        require_geometry(&self.recipe(), &selected)?;
        let (recipe, created) = copies::mirrored(self, &selected, plane, allocator)?;
        let updated = Self::from_recipe(&recipe).map_err(SketchError::Definition)?;
        Ok((updated, created))
    }
}

fn require_geometry(recipe: &SpatialSketchRecipe, selected: &Ids) -> Result<(), SketchError> {
    let mut known: Ids = curve_points(recipe).into_iter().map(|(id, _)| id).collect();
    known.extend(recipe.points.iter().map(|row| row.id));
    let unknown = selected.difference(&known).next().map(|id| id.0);
    if selected.is_empty() || unknown.is_some() {
        return Err(SketchError::Definition(format!(
            "mirror of {selected:?}: expected points or curves of the 3D sketch, \
             got {unknown:?}"
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "spatial_sketch_mirror_tests.rs"]
mod tests;
