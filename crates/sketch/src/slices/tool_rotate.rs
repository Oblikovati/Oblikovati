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
    tool_stretch::factor_of,
    transform_policy::{ALWAYS, NEVER, RELATIONS, policy},
    transform_stage::{ANGLE, has_center},
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchSelectionTransform, entity_id};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError, Quantity};
use oblikovati_parameters::ParameterSheet;
use std::{collections::BTreeMap, f64::consts::TAU};

const HELD: &str = "geometry that can rotate; a relation or a dimension holds it";

impl SketchToolSlice {
    /// The field with a value that the tool cannot use: an angle that is not complete, or a full
    /// turn, which changes nothing. Scale refuses a negative factor. A pattern refuses a count below 1 and a negative angle.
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
        let is_refused = has_center(&recipe) && value_of(&recipe, parameters).is_err();
        (is_refused || self.units_conflict(values, parameters).is_some()).then_some(ANGLE)
    }

    /// The reason why Rotate or Scale cannot use a value with these units. The user can measure a
    /// value before the picks, thus this does not wait for the center (scale-17).
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let values = [("primary".to_owned(), PanelValue::Expression("12 mm".into()))];
    /// let conflict = SketchToolSlice::new(SketchToolKind::Scale).units_conflict(&values.into(), &sheet);
    /// assert_eq!(conflict.as_deref(), Some("Expected [ul] but found [mm]"));
    /// ```
    pub fn units_conflict(
        &self,
        values: &BTreeMap<String, PanelValue>,
        parameters: &ParameterSheet,
    ) -> Option<String> {
        let wanted = match self.kind() {
            SketchToolKind::Rotate => Dimension::Angle,
            SketchToolKind::Scale => Dimension::Unitless,
            _ => return None,
        };
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let value = parameters.evaluate_expression(recipe.text(ANGLE)).ok()?;
        let fits = [wanted, Dimension::Unitless].contains(&value.dimension);
        // A value without a unit has no name in the preferences.
        let name = |it| Some(parameters.units().preferred_name(it)).filter(|name| !name.is_empty());
        let [wanted, found] = [wanted, value.dimension].map(|it| name(it).unwrap_or("ul"));
        (!fits).then(|| format!("Expected [{wanted}] but found [{found}]"))
    }

    /// The result of the expression in the value field of Rotate or Scale, with its unit. There is
    /// none for a value that the tool refuses (scale-15).
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PanelValue;
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let sheet = oblikovati_parameters::ParameterSheet::new(Default::default());
    /// let values = [("primary".to_owned(), PanelValue::Expression("2/2".into()))];
    /// let result = SketchToolSlice::new(SketchToolKind::Scale).value_text(&values.into(), &sheet);
    /// assert_eq!(result, Some(("primary", "1.000 ul".to_owned())));
    /// ```
    pub fn value_text(
        &self,
        values: &BTreeMap<String, PanelValue>,
        parameters: &ParameterSheet,
    ) -> Option<(&'static str, String)> {
        let wanted = match self.kind() {
            SketchToolKind::Rotate => Dimension::Angle,
            SketchToolKind::Scale => Dimension::Unitless,
            _ => return None,
        };
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        if self.units_conflict(values, parameters).is_some() {
            return None;
        }
        let value = value_of(&recipe, parameters).ok()?;
        let units = parameters.units();
        let shown = units.to_preferred(Quantity::new(value, wanted));
        let unit = Some(units.preferred_name(wanted)).filter(|name| !name.is_empty());
        Some((ANGLE, format!("{shown:.3} {}", unit.unwrap_or("ul"))))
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

fn value_of(recipe: &SketchToolRecipe, sheet: &ParameterSheet) -> Result<f64, DomainError> {
    match recipe.kind {
        SketchToolKind::Scale => factor_of(recipe, sheet),
        _ => turn_of(recipe, sheet),
    }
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
        let relations = policy(self.recipe, RELATIONS);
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
