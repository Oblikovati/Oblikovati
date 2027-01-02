// SPDX-License-Identifier: GPL-2.0-only
//! What Rotate, Scale, and Stretch can do with the dimensions and the relations of the geometry that
//! they change (#4430). A policy that is a question gets its value from the answer of the user.

use super::{
    SketchToolKind, SketchToolSlice,
    tool_recipe::SketchToolRecipe,
    transform_stage::{BREAK, HOLD, KEEP, RELAX, changes_geometry, has_center, is_on},
};
use crate::sketch::{Sketch2D, SketchEntityId};
use oblikovati_api::types::{
    SKETCH_MOVE_DIMENSION_ALWAYS, SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
    SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SketchMoveDimensionPolicy,
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

pub(super) const RELATIONS: &str = "relations";
const DIMENSIONS: &str = "dimensions";
const PROMPT: &str = "Prompt";
/// The switches of the tool that keep the answers No and Yes to the question about dimensions.
const DIMENSION_ANSWERS: [&str; 2] = [HOLD, RELAX];
/// The switches of the tool that keep the answers No and Yes to the question about relations.
const RELATION_ANSWERS: [&str; 2] = [KEEP, BREAK];
pub(super) const ALWAYS: &str = "Always";
pub(super) const NEVER: &str = "Never";

impl SketchToolSlice {
    /// The policy for the dimensions that the tool changes; `None` for the other tools and for a
    /// copy, which has no dimensions.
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
        let changes = changes_geometry(self.kind()) && !recipe.copy;
        changes.then(|| match policy(&recipe, DIMENSIONS) {
            _ if takes_others_along(&recipe) => SKETCH_MOVE_DIMENSION_PROMPT,
            ALWAYS => SKETCH_MOVE_DIMENSION_ALWAYS,
            NEVER => SKETCH_MOVE_DIMENSION_NEVER,
            PROMPT => SKETCH_MOVE_DIMENSION_PROMPT,
            _ => SKETCH_MOVE_DIMENSION_IF_NO_EQUATION,
        })
    }

    /// The curves that the preview of Scale stands for. The window hides them, because the user must
    /// see that the factor zero removes them (scale-10). A refused factor has no preview (scale-11).
    ///
    /// # Example
    /// ```
    /// use oblikovati_parameters::ParameterSheet;
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let circle = SketchToolSlice::new(SketchToolKind::Circle);
    /// let sheet = ParameterSheet::new(Default::default());
    /// assert!(circle.replaced_sources(&Default::default(), &sheet).is_empty());
    /// ```
    pub fn replaced_sources(
        &self,
        values: &BTreeMap<String, PanelValue>,
        parameters: &ParameterSheet,
    ) -> Vec<u64> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let is_replaced = self.kind() == SketchToolKind::Scale
            && !recipe.copy
            && has_center(&recipe)
            && self.refused_field(values, parameters).is_none();
        if !is_replaced {
            return Vec::new();
        }
        picked(&recipe).into_iter().map(|pick| pick.0).collect()
    }

    /// What the user must decide now, before the tool can change the geometry. A dimension only
    /// gets a new value, thus its question comes first (scale-23). The result has the two switches of
    /// the tool that keep the answers No and Yes: `hold` and `relax`, or `keep` and `break`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchToolKind, SketchToolSlice};
    /// let rotate = SketchToolSlice::new(SketchToolKind::Rotate);
    /// assert!(rotate.transform_question(&Default::default(), &Sketch2D::default()).is_none());
    /// ```
    pub fn transform_question(
        &self,
        values: &BTreeMap<String, PanelValue>,
        sketch: &Sketch2D,
    ) -> Option<[&'static str; 2]> {
        let recipe = SketchToolRecipe::from_values(self.kind(), values);
        let changes = changes_geometry(self.kind()) && !recipe.copy && !recipe.points.is_empty();
        let asks = |field: &str| changes && policy(&recipe, field) == PROMPT;
        let picks = picked(&recipe);
        if asks(DIMENSIONS) && changes_dimension(self.kind(), &picks, sketch) {
            return Some(DIMENSION_ANSWERS);
        }
        // An end of a line takes its curves with it, as a drag of this end does (stretch-09).
        let has_curve = picks.iter().any(|pick| sketch.point(*pick).is_err());
        (has_curve && asks(RELATIONS) && is_connected(self.kind(), &picks, sketch))
            .then_some(RELATION_ANSWERS)
    }
}

/// A stretch changes only the distances to other geometry, and Scale also the own sizes. Rotate
/// asks one question about both.
fn changes_dimension(kind: SketchToolKind, picks: &[SketchEntityId], sketch: &Sketch2D) -> bool {
    match kind {
        SketchToolKind::Scale => {
            let points: Vec<_> = sketch.points_of(picks).into_iter().collect();
            !sketch.driving_dimensions_touching(&points).is_empty()
        }
        SketchToolKind::Stretch => sketch.has_dimension_outside(picks),
        _ => false,
    }
}

fn is_connected(kind: SketchToolKind, picks: &[SketchEntityId], sketch: &Sketch2D) -> bool {
    match kind {
        SketchToolKind::Rotate => sketch.is_connected_outside(picks),
        _ => sketch.has_relation_outside(picks),
    }
}

/// After the answer No, a stretch takes the other geometry with it (stretch-28). Only the policy
/// Never stops the stretch (stretch-58).
fn takes_others_along(recipe: &SketchToolRecipe) -> bool {
    recipe.kind == SketchToolKind::Stretch
        && matches!(chosen(recipe, DIMENSIONS), "" | PROMPT)
        && is_on(recipe, HOLD)
}

/// Keep a policy that the tool had at its base point; false for each other field.
pub(super) fn takes_base_policy(
    recipe: &mut SketchToolRecipe,
    field: &str,
    value: &PanelValue,
) -> bool {
    let is_base_policy = BASE_POLICIES.iter().any(|(_, base)| *base == field);
    let PanelValue::Text(kept) = value else {
        return false;
    };
    if is_base_policy {
        recipe.fields.insert(field.into(), kept.clone());
    }
    is_base_policy
}

/// The base point of Stretch keeps the policies that the panel has at that moment: a policy that the
/// user selects later is for the next stretch (stretch-14).
pub(super) const BASE_POLICIES: [(&str, &str); 2] = [
    (DIMENSIONS, "base_dimensions"),
    (RELATIONS, "base_relations"),
];

/// Keep the policies of the panel for the stretch from the new base point.
pub(super) fn keep_base_policies(recipe: &mut SketchToolRecipe) {
    if recipe.kind != SketchToolKind::Stretch || recipe.points.len() != 1 {
        return;
    }
    for (field, base) in BASE_POLICIES {
        let value = match recipe.text(field) {
            "" => PROMPT,
            value => value,
        };
        let value = value.to_owned();
        recipe.fields.insert(base.into(), value);
    }
}

/// The value of a policy that counts for the change.
fn chosen<'a>(recipe: &'a SketchToolRecipe, field: &str) -> &'a str {
    let base = BASE_POLICIES.iter().find(|(name, _)| *name == field);
    let kept = base.map_or("", |(_, base)| recipe.text(base));
    if kept.is_empty() {
        recipe.text(field)
    } else {
        kept
    }
}

/// The policy in the panel, or the answer of the user when the policy is a question.
pub(super) fn policy<'a>(recipe: &'a SketchToolRecipe, field: &str) -> &'a str {
    let is_own_question = field == DIMENSIONS && recipe.kind != SketchToolKind::Rotate;
    let [no, yes] = match is_own_question {
        true => DIMENSION_ANSWERS,
        false => RELATION_ANSWERS,
    };
    match chosen(recipe, field) {
        "" | PROMPT if is_on(recipe, yes) => ALWAYS,
        "" | PROMPT if is_on(recipe, no) => NEVER,
        "" => PROMPT,
        chosen => chosen,
    }
}

/// The dimensions of the changed geometry keep their values.
pub(super) fn keeps_dimensions(recipe: &SketchToolRecipe) -> bool {
    !recipe.copy && policy(recipe, DIMENSIONS) == NEVER
}

/// The picked geometry.
pub(super) fn picked(recipe: &SketchToolRecipe) -> Vec<SketchEntityId> {
    let number = |pick: &String| pick.split('@').next()?.parse().ok();
    let numbers = recipe.entities.iter().filter_map(number);
    numbers.map(SketchEntityId).collect()
}

#[cfg(test)]
#[path = "transform_policy_tests.rs"]
mod tests;
