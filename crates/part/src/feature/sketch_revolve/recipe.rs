// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// Persisted operation and body reference key for a Revolve Boolean.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevolveBooleanRecipe {
    pub operation: PrismBoolean,
    pub key: Vec<u8>,
}

/// Versioned authored revolve inputs with no solved geometry or native result.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchRevolveRecipe {
    pub version: u32,
    pub sketch: DocumentSketchId,
    pub selection: SketchPrismSelection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis: Option<SketchEntityId>,
    pub angle: DatumAngle,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_angle: Option<DatumAngle>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub full: bool,
    #[serde(default, skip_serializing_if = "SketchRevolveDirection::is_positive")]
    pub direction: SketchRevolveDirection,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub surface: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boolean_target: Option<RevolveBooleanRecipe>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thin_feature: Option<ThinFeatureSpec>,
}

fn is_v1_revolve_shape(recipe: &SketchRevolveRecipe) -> bool {
    recipe.axis.is_none()
        && recipe.second_angle.is_none()
        && !recipe.full
        && recipe.direction == SketchRevolveDirection::Positive
        && !recipe.surface
        && recipe.boolean_target.is_none()
        && recipe.thin_feature.is_none()
}

fn from_v2_recipe(
    recipe: &SketchRevolveRecipe,
) -> Result<SketchRevolveDefinition, SketchRevolveError> {
    if recipe.surface && recipe.boolean_target.is_some() {
        let msg = "surface Revolve: expected independent output without a Boolean target".into();
        return Err(SketchRevolveError {
            sketch: recipe.sketch,
            cause: Box::new(SketchRevolveCause::Definition(msg)),
        });
    }
    let mut def =
        SketchRevolveDefinition::new(recipe.sketch, recipe.selection.clone(), recipe.angle)?;
    if let Some(axis) = recipe.axis {
        def = def.with_axis(axis)?;
    }
    def = apply_v2_sweep_and_output(def, recipe)?;
    def.with_thin_feature(recipe.thin_feature)
}

fn apply_v2_sweep_and_output(
    mut def: SketchRevolveDefinition,
    recipe: &SketchRevolveRecipe,
) -> Result<SketchRevolveDefinition, SketchRevolveError> {
    if recipe.full {
        def = def.with_full_turn();
    } else if let Some(second) = recipe.second_angle {
        def = def.with_asymmetric_angle(second)?;
    } else {
        def = def.with_direction(recipe.direction);
    }
    if recipe.surface {
        Ok(def.with_surface_output(true))
    } else if let Some(target) = &recipe.boolean_target {
        def.with_boolean_target(target.operation, target.key.clone())
    } else {
        Ok(def)
    }
}

impl SketchRevolveDefinition {
    /// Capture authored sources only; example: `serde_json::to_string(&definition.recipe())?`.
    pub fn recipe(&self) -> SketchRevolveRecipe {
        let mut recipe = SketchRevolveRecipe {
            version: 2,
            sketch: self.sketch,
            selection: self.selection.clone(),
            axis: self.axis,
            angle: self.angle,
            second_angle: self.second_angle,
            full: self.full,
            direction: self.direction,
            surface: self.surface,
            boolean_target: self.boolean_target.as_ref().map(|(r, _)| r.clone()),
            thin_feature: self.thin_feature,
        };
        if is_v1_revolve_shape(&recipe) {
            recipe.version = 1;
        }
        recipe
    }

    /// Restore a validated authored recipe; example: `SketchRevolveDefinition::from_recipe(&recipe)?`.
    pub fn from_recipe(recipe: &SketchRevolveRecipe) -> Result<Self, SketchRevolveError> {
        match recipe.version {
            1 if is_v1_revolve_shape(recipe) => {
                Self::new(recipe.sketch, recipe.selection.clone(), recipe.angle)
            }
            2 => from_v2_recipe(recipe),
            _ => {
                let msg = format!(
                    "revolve recipe version {}: expected version 1 or 2",
                    recipe.version
                );
                Err(SketchRevolveError {
                    sketch: recipe.sketch,
                    cause: Box::new(SketchRevolveCause::Definition(msg)),
                })
            }
        }
    }
}
