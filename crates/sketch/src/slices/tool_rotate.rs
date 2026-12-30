// SPDX-License-Identifier: GPL-2.0-only
//! Rotate around a picked center, with policies for what connects the geometry to the rest of the
//! sketch (#4430).

use super::{
    SketchToolKind, SketchToolSlice,
    chamfer_shape::refused_size,
    equation_shape::refused_equation,
    pattern_shape::refused_value,
    pattern_stage::is_pattern,
    polygon_shape::SIDES,
    tool_modify::SketchModification,
    tool_recipe::SketchToolRecipe,
    transform_stage::{ANGLE, BREAK, KEEP, has_center, is_on},
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchSelectionTransform, entity_id};
use oblikovati_api::types::{
    SKETCH_MOVE_DIMENSION_ALWAYS, SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
    SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SketchMoveDimensionPolicy,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use std::{collections::BTreeMap, f64::consts::TAU};

const HELD: &str = "geometry that can rotate; a relation or a dimension holds it";
const PROMPT: &str = "Prompt";
const ALWAYS: &str = "Always";
const NEVER: &str = "Never";

impl SketchToolSlice {
    /// The policy for the dimensions that a rotation changes; `None` for the other tools and for
    /// a copy, which has no dimensions.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let circle = SketchToolSlice::new(SketchToolKind::Circle);
    /// assert!(circle.turned_dimension_policy(&Default::default()).is_none());
    /// ```
    pub fn turned_dimension_policy(
        &self,
        values: &BTreeMap<String, PanelValue>,
    ) -> Option<SketchMoveDimensionPolicy> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let turns = self.kind() == SketchToolKind::Rotate && !recipe.copy;
        turns.then(|| match policy(&recipe, "dimensions") {
            ALWAYS => SKETCH_MOVE_DIMENSION_ALWAYS,
            NEVER => SKETCH_MOVE_DIMENSION_NEVER,
            PROMPT => SKETCH_MOVE_DIMENSION_PROMPT,
            _ => SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
        })
    }

    /// True when the user must decide about the relations before the geometry can rotate.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let rotate = SketchToolSlice::new(SketchToolKind::Rotate);
    /// assert!(!rotate.asks_about_relations(&Default::default(), &Sketch2D::default()));
    /// ```
    pub fn asks_about_relations(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
    ) -> bool {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        has_center(&recipe)
            && !recipe.copy
            && policy(&recipe, "relations") == PROMPT
            && sketch.is_connected_outside(&picked(&recipe))
    }

    /// The field with a value that the tool cannot use: an angle that is not complete, or a full
    /// turn, which changes nothing. A pattern refuses a count below 1 and a negative angle.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let values = [
    ///     ("points".to_owned(), PanelValue::Selection(vec!["0,0".into()])),
    ///     ("primary".to_owned(), PanelValue::Expression("360".into())),
    /// ];
    /// let rotate = SketchToolSlice::new(SketchToolKind::Rotate);
    /// assert_eq!(rotate.refused_field(&values.into(), &sheet), Some("primary"));
    /// ```
    pub fn refused_field(
        &self,
        values: &BTreeMap<String, PanelValue>,
        parameters: &ParameterSheet,
    ) -> Option<&'static str> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        match self.kind() {
            kind if is_pattern(kind) => return refused_value(&recipe, parameters),
            SketchToolKind::Chamfer => return refused_size(&recipe, parameters),
            SketchToolKind::EquationCurve => return refused_equation(&recipe, parameters),
            _ => {}
        }
        if self.polygon_refusal(values).is_some() {
            return Some(SIDES);
        }
        let is_refused = has_center(&recipe) && turn_of(&recipe, parameters).is_err();
        is_refused.then_some(ANGLE)
    }

    /// The refusal of a rotation that a relation or a dimension stops.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchToolSlice;
    /// let refusal = SketchToolSlice::held_rotation(&[4]);
    /// assert!(SketchToolSlice::is_held_rotation(&refusal.to_string()));
    /// ```
    pub fn held_rotation(entities: &[u64]) -> DomainError {
        DomainError::Validation {
            subject: format!("rotate sketch entities {entities:?}"),
            expected: HELD.into(),
        }
    }

    /// True when `message` is a refusal from [`Self::held_rotation`].
    ///
    /// # Example
    /// ```
    /// assert!(!oblikovati_sketch::SketchToolSlice::is_held_rotation("other"));
    /// ```
    pub fn is_held_rotation(message: &str) -> bool {
        message.contains(HELD)
    }
}

/// The policy in the panel, or the answer of the user when the policy is a question.
fn policy<'a>(recipe: &'a SketchToolRecipe, field: &str) -> &'a str {
    match recipe.text(field) {
        "" | PROMPT if is_on(recipe, BREAK) => ALWAYS,
        "" | PROMPT if is_on(recipe, KEEP) => NEVER,
        "" => PROMPT,
        chosen => chosen,
    }
}

fn picked(recipe: &SketchToolRecipe) -> Vec<SketchEntityId> {
    let number = |pick: &String| pick.split('@').next()?.parse().ok();
    let numbers = recipe.entities.iter().filter_map(number);
    numbers.map(SketchEntityId).collect()
}

/// The angle in radians. A full turn is an input error, because nothing would change.
fn turn_of(recipe: &SketchToolRecipe, sheet: &ParameterSheet) -> Result<f64, DomainError> {
    let radians = recipe.value(ANGLE, sheet)?;
    if radians.abs() < TAU {
        return Ok(radians);
    }
    let raw = recipe.text(ANGLE);
    Err(recipe.refused(&format!("an angle below a full turn, got {raw:?}")))
}

impl SketchModification<'_> {
    pub(super) fn rotate(&mut self) -> Result<Vec<SketchEntityId>, DomainError> {
        self.entity(0)?;
        let center = self.point(0)?;
        let radians = turn_of(self.recipe, self.sheet)?;
        if self.recipe.copy {
            return self.transform();
        }
        // Zero is a value that the panel accepts, and it needs no change of a relation.
        if radians != 0.0 {
            self.turn_in_place((center, radians))?;
        }
        Ok(self.ids())
    }

    fn turn_in_place(&mut self, turn: ([f64; 2], f64)) -> Result<(), DomainError> {
        let entities = self.ids();
        let relations = policy(self.recipe, "relations");
        let turned = self.turned(&entities, relations == ALWAYS, turn)?;
        // A rotation removes the relations that fix the old direction.
        let loses_relation = turned.constraints().len() < self.sketch.constraints().len();
        let is_held = || loses_relation || self.sketch.is_connected_outside(&entities);
        if relations == NEVER && is_held() {
            return Err(held(&entities));
        }
        *self.sketch = turned;
        Ok(())
    }

    /// The sketch after the rotation; with `frees`, the geometry first loses its connections.
    fn turned(
        &mut self,
        entities: &[SketchEntityId],
        frees: bool,
        (center, radians): ([f64; 2], f64),
    ) -> Result<Sketch2D, DomainError> {
        let mut turned = self.sketch.clone();
        let ids = &mut *self.ids;
        let freed = match frees {
            true => turned.disconnect(entities, &mut || entity_id(ids)),
            false => Ok(()),
        };
        let turn = SketchSelectionTransform::Rotate { center, radians };
        let moved = freed.and_then(|()| turned.transform_entities(entities, turn));
        moved.map_err(|cause| cause.into_domain_error())?;
        Ok(turned)
    }
}

fn held(entities: &[SketchEntityId]) -> DomainError {
    let numbers: Vec<u64> = entities.iter().map(|id| id.0).collect();
    SketchToolSlice::held_rotation(&numbers)
}

#[cfg(test)]
#[path = "tool_rotate_tests.rs"]
mod tests;
