// SPDX-License-Identifier: GPL-2.0-only
//! Copies of points and curves of a 3D sketch: across a plane, or at a distance (#4430, #4405).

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

/// The place of the copies. Each kind of curve has one copy function for the two places.
#[derive(Clone, Copy, Debug)]
enum CopyPlace {
    Across(MirrorPlane),
    At([f64; 3]),
}

impl CopyPlace {
    fn at([x, y, z]: [f64; 3]) -> Result<Self, SketchError> {
        if [x, y, z].iter().all(|value| value.is_finite()) {
            return Ok(Self::At([x, y, z]));
        }
        Err(SketchError::Definition(format!(
            "copy at {:?}: expected 3 finite distances",
            [x, y, z]
        )))
    }

    fn point(self, at: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Across(plane) => plane.point(at),
            Self::At(distance) => vec3::add(at, distance),
        }
    }

    fn direction(self, along: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Across(plane) => plane.direction(along),
            Self::At(_) => along,
        }
    }

    fn turn_axis(self, axis: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Across(plane) => plane.turn_axis(axis),
            Self::At(_) => axis,
        }
    }

    const fn changes_hand(self) -> bool {
        matches!(self, Self::Across(_))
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
        let place = CopyPlace::Across(MirrorPlane::new(plane)?);
        self.with_copies(ids, place, allocator)
    }

    /// This sketch with copies of the points and curves `ids` at the `distance`, and the
    /// identities of the new ones. The rules for shared points and for curves of the model are
    /// those of [`Self::with_mirrored_entities`].
    pub(crate) fn with_entities_copied_at(
        &self,
        ids: &BTreeSet<u64>,
        distance: [f64; 3],
        allocator: &mut RecipeIdAllocator,
    ) -> Result<(Self, Vec<u64>), SketchError> {
        self.with_copies(ids, CopyPlace::at(distance)?, allocator)
    }

    fn with_copies(
        &self,
        ids: &BTreeSet<u64>,
        place: CopyPlace,
        allocator: &mut RecipeIdAllocator,
    ) -> Result<(Self, Vec<u64>), SketchError> {
        let selected: Ids = ids.iter().copied().map(SketchEntityId).collect();
        require_geometry(&self.recipe(), &selected)?;
        let (recipe, created) = copies::copied(self, &selected, place, allocator)?;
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
            "copy of {selected:?}: expected points or curves of the 3D sketch, \
             got {unknown:?}"
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "spatial_sketch_mirror_tests.rs"]
mod tests;
