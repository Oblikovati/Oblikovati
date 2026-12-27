// SPDX-License-Identifier: GPL-2.0-only
//! Commit of a [`SketchPlacementRecipe`]: the shape, and the relations that keep its form.
use super::{append_defining_point, append_primitive, relation_id};
use crate::sketch::{
    PlacementPrimitive, Sketch2D, SketchEntityId, SketchError, SketchPlacementRecipe,
    SketchPointInput,
};
use oblikovati_foundation::RecipeIdAllocator;

/// The entities that a shape became, in the order of its recipe.
pub(crate) struct PlacedShape {
    pub points: Vec<SketchEntityId>,
    pub members: Vec<SketchEntityId>,
}

impl SketchPlacementRecipe {
    /// Add the points, curves, and relations of this recipe.
    /// A picked point keeps its identity, so the new curve is connected to the old geometry.
    ///
    /// # Example
    /// ```ignore
    /// let placed = SketchPlacementRecipe::circle([0.0, 0.0], 1.0)?.commit(&mut sketch, &mut ids)?;
    /// ```
    pub(crate) fn commit(
        &self,
        sketch: &mut Sketch2D,
        ids: &mut RecipeIdAllocator,
    ) -> Result<PlacedShape, SketchError> {
        self.validate()?;
        let mut candidate = sketch.clone();
        let points = self.commit_points(&mut candidate, ids)?;
        let members = self.commit_members(&mut candidate, &points, ids)?;
        for relation in &self.relations {
            let input = relation.resolve(&points, &members)?;
            input.validate(&candidate)?;
            input.append(&mut candidate, relation_id(ids)?)?;
        }
        *sketch = candidate;
        Ok(PlacedShape { points, members })
    }

    fn commit_points(
        &self,
        sketch: &mut Sketch2D,
        ids: &mut RecipeIdAllocator,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let pick = |(index, position): (usize, &[f64; 2])| match self.picked_points.get(&index) {
            Some(id) => SketchPointInput::Owned(*id),
            None => SketchPointInput::New(*position),
        };
        let inputs: Vec<_> = self.points.iter().enumerate().map(pick).collect();
        for id in self.picked_points.values() {
            sketch.point(*id)?;
        }
        inputs
            .into_iter()
            .map(|input| append_defining_point(sketch, input, ids))
            .collect()
    }

    fn commit_members(
        &self,
        sketch: &mut Sketch2D,
        points: &[SketchEntityId],
        ids: &mut RecipeIdAllocator,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        self.members
            .iter()
            .map(|m| commit_one_member(m, sketch, points, ids))
            .collect()
    }
}

fn commit_one_member(
    member: &super::super::SketchPlacementMember,
    sketch: &mut Sketch2D,
    points: &[SketchEntityId],
    ids: &mut RecipeIdAllocator,
) -> Result<SketchEntityId, SketchError> {
    let input = member
        .geometry
        .primitive(points, member.construction, member.centerline)?;
    match input {
        PlacementPrimitive::Curve(curve) => append_primitive(sketch, &curve, ids),
        PlacementPrimitive::Point(id) => {
            sketch.expose_defining_point(id)?;
            Ok(id)
        }
    }
}
