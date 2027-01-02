// SPDX-License-Identifier: GPL-2.0-only
//! The line type, the weight, and the color that a new curve gets from the session (#4430).

use super::{
    SketchToolKind, SketchWireSession, tool_eval::draws_shape, tool_recipe::SketchToolRecipe,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchError};
use oblikovati_api::types::SketchEntityFormat;
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

/// The curves of the sketch before a tool draws, and the format that waits for the new ones.
pub(super) struct NewCurveFormat<'a> {
    session: &'a SketchWireSession,
    known: BTreeSet<SketchEntityId>,
}

impl<'a> NewCurveFormat<'a> {
    /// `None` when no format waits, or when the tool changes curves and draws none.
    pub(super) fn of(
        session: Option<&'a SketchWireSession>,
        recipe: &SketchToolRecipe,
        sketch: &Sketch2D,
    ) -> Option<Self> {
        let session = session.filter(|session| *session.curve_format() != Default::default())?;
        draws_curves(recipe).then(|| Self {
            session,
            known: sketch.entity_ids().iter().copied().collect(),
        })
    }

    /// Give the format to the curves that were not in the sketch before. A point keeps its look.
    pub(super) fn give(waiting: Option<Self>, sketch: &mut Sketch2D) -> Result<(), DomainError> {
        let Some(Self { session, known }) = waiting else {
            return Ok(());
        };
        sketch
            .format_new_curves(&known, session.curve_format())
            .map_err(SketchError::into_domain_error)
    }
}

impl Sketch2D {
    /// Give `format` to each curve that is not in `known`. A point keeps its look, and the default
    /// format changes nothing.
    ///
    /// # Example
    /// ```
    /// let mut sketch = oblikovati_sketch::Sketch2D::default();
    /// sketch.format_new_curves(&Default::default(), &Default::default()).unwrap();
    /// assert!(sketch.entity_format_overrides().is_empty());
    /// ```
    pub fn format_new_curves(
        &mut self,
        known: &BTreeSet<SketchEntityId>,
        format: &SketchEntityFormat,
    ) -> Result<(), SketchError> {
        if *format == Default::default() {
            return Ok(());
        }
        let all = self.entity_ids().iter().copied();
        let mut added: Vec<_> = all.filter(|id| !known.contains(id)).collect();
        added.retain(|id| self.point(*id).is_err());
        let mut added = added.into_iter();
        added.try_for_each(|curve| self.set_entity_format(curve, format.clone()))
    }
}

/// A fillet or an offset is a change of curves that the user drew before.
fn draws_curves(recipe: &SketchToolRecipe) -> bool {
    use SketchToolKind as K;
    let is_free_curve = matches!(
        recipe.kind,
        K::Spline | K::SplineControlVertex | K::TangentArc | K::TangentCircle
    );
    is_free_curve || (recipe.kind != K::Text && draws_shape(recipe))
}

#[cfg(test)]
#[path = "new_curve_format_tests.rs"]
mod tests;
