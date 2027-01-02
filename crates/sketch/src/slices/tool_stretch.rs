// SPDX-License-Identifier: GPL-2.0-only
//! Scale about a base point, and Stretch from a base point to an end point (#4430).

use super::{
    SketchToolSlice,
    tool_modify::SketchModification,
    tool_recipe::SketchToolRecipe,
    transform_policy::{ALWAYS, RELATIONS, picked, policy},
    transform_stage::ANGLE,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchSelectionTransform, entity_id};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DomainError, RecipeIdAllocator};
use oblikovati_parameters::ParameterSheet;
use std::collections::{BTreeMap, BTreeSet};

const HELD: &str = "geometry that can stretch; a relation or a dimension holds it";

impl SketchToolSlice {
    /// What Stretch moves, and how far in centimeters. The geometry first loses its relations to
    /// other geometry when the user permits that.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let stretch = SketchToolSlice::new(SketchToolKind::Stretch);
    /// let mut sketch = Sketch2D::default();
    /// let plan = stretch.begin_stretch(&Default::default(), &mut sketch, &sheet, &mut Default::default());
    /// assert!(plan.is_err(), "no base point");
    /// ```
    pub fn begin_stretch(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &mut Sketch2D,
        parameters: &ParameterSheet,
        ids: &mut RecipeIdAllocator,
    ) -> Result<(Vec<u64>, [f64; 2]), DomainError> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let points = recipe.resolve_points(sketch, parameters)?;
        let [base, end] = points[..] else {
            let expected = format!("a base point and an end point, got {} points", points.len());
            return Err(recipe.refused(&expected));
        };
        let picks = picked(&recipe);
        release(&recipe, sketch, &picks, ids)?;
        let by = [0, 1].map(|axis| end.at[axis] - base.at[axis]);
        Ok((picks.into_iter().map(|id| id.0).collect(), by))
    }

    /// The refusal of a stretch that a relation or a dimension stops.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchToolSlice;
    /// let refusal = SketchToolSlice::held_stretch(&[4]);
    /// assert!(SketchToolSlice::is_held_stretch(&refusal.to_string()));
    /// ```
    pub fn held_stretch(entities: &[u64]) -> DomainError {
        DomainError::Validation {
            subject: format!("stretch sketch entities {entities:?}"),
            expected: HELD.into(),
        }
    }

    /// True when `message` is a refusal from [`Self::held_stretch`].
    ///
    /// # Example
    /// ```
    /// assert!(!oblikovati_sketch::SketchToolSlice::is_held_stretch("other"));
    /// ```
    pub fn is_held_stretch(message: &str) -> bool {
        message.contains(HELD)
    }
}

impl SketchToolSlice {
    /// The base point of Scale in centimeters, and its factor. An image is no entity of the sketch,
    /// thus the document changes it with these values.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let scale = SketchToolSlice::new(SketchToolKind::Scale);
    /// let values = scale.scale_values(&Default::default(), &Sketch2D::default(), &sheet);
    /// assert!(values.is_err(), "no base point");
    /// ```
    pub fn scale_values(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
        parameters: &ParameterSheet,
    ) -> Result<([f64; 2], f64), DomainError> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let points = recipe.resolve_points(sketch, parameters)?;
        let base = points
            .first()
            .ok_or_else(|| recipe.refused("a base point, got none"))?;
        Ok((base.at, factor_of(&recipe, parameters)?))
    }
}

/// Remove the relations to other geometry when the policy or the answer of the user permits it.
fn release(
    recipe: &SketchToolRecipe,
    sketch: &mut Sketch2D,
    picks: &[SketchEntityId],
    ids: &mut RecipeIdAllocator,
) -> Result<(), DomainError> {
    if policy(recipe, RELATIONS) != ALWAYS {
        return Ok(());
    }
    let freed = sketch.disconnect(picks, &mut || entity_id(ids));
    freed.map_err(|cause| cause.into_domain_error())
}

/// `moved` and the other entities that have one of its points.
fn with_attached_curves(sketch: &Sketch2D, moved: Vec<SketchEntityId>) -> Vec<SketchEntityId> {
    let index = sketch.read_index();
    let points_of = |id: &SketchEntityId| index.entity(*id).map(|it| it.points());
    let own: BTreeSet<_> = moved.iter().flat_map(points_of).flatten().collect();
    let has_moved_point = |id: &&SketchEntityId| {
        !moved.contains(id)
            && points_of(id).is_ok_and(|points| points.iter().any(|at| own.contains(at)))
    };
    let attached = sketch.entity_ids().iter().filter(has_moved_point);
    let attached: Vec<_> = attached.copied().collect();
    [moved, attached].concat()
}

/// The factor of Scale. A negative factor would mirror the geometry, which is another command.
pub(super) fn factor_of(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<f64, DomainError> {
    let factor = recipe.value(ANGLE, sheet)?;
    if factor >= 0.0 {
        return Ok(factor);
    }
    let raw = recipe.text(ANGLE);
    Err(recipe.refused(&format!("a factor of zero or more, got {raw:?}")))
}

impl SketchModification<'_> {
    /// The result also has the curves that follow a moved point, because the preview draws only the
    /// result. The preview of an end point was thus only a dot, without its line (#4430).
    pub(super) fn stretch(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        self.free_sources()?;
        let moved = self.transform()?;
        Ok(with_attached_curves(self.sketch, moved))
    }

    /// Curves of the size zero are not geometry, thus the factor zero removes the curves.
    pub(super) fn scale(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        let (base, factor) = (self.point(0)?, factor_of(self.recipe, self.sheet)?);
        if factor == 0.0 && !self.recipe.copy {
            self.entity(0)?;
            let removed = self.sketch.delete_entities(&self.ids());
            return removed
                .map(|_| Vec::new())
                .map_err(|cause| cause.into_domain_error());
        }
        self.free_sources()?;
        self.transform_by(SketchSelectionTransform::Scale { base, factor })
    }

    /// A copy has no relations, and its sources keep theirs.
    fn free_sources(&mut self) -> Result<(), DomainError> {
        if self.recipe.copy {
            return Ok(());
        }
        let picks = self.ids();
        release(self.recipe, self.sketch, &picks, self.ids)
    }
}

#[cfg(test)]
#[path = "tool_stretch_tests.rs"]
mod tests;
