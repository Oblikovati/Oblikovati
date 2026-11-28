// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Author iMate creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        imate::{
            IMateAssemblyType, IMateCategory, IMateDefinition, IMateMotionType, IMateRecipe,
            IMateSolution,
        },
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// Typed desktop/automation inputs for creating or editing a Part Author iMate feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IMateFeatureInputs {
    pub body: Vec<u8>,
    pub entity: Vec<u8>,
    pub category: IMateCategory,
    pub assembly_type: IMateAssemblyType,
    pub motion_type: IMateMotionType,
    pub solution: IMateSolution,
    pub offset: String,
    pub angle: String,
    pub ratio: String,
    pub max_limit_enabled: bool,
    pub max_limit: String,
    pub min_limit_enabled: bool,
    pub min_limit: String,
    pub matching_list: Vec<String>,
    pub name: Option<String>,
}

/// A validated iMate recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedIMate {
    name: String,
    definition: IMateDefinition,
}

impl PreparedIMate {
    /// Inspect the authored name; example: `prepared.name()`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated iMate definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &IMateDefinition {
        &self.definition
    }

    /// Add the prepared iMate recipe to a private candidate; example: `prepared.create(candidate, ids)?`.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_imate(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated iMate definition from desktop/automation inputs.
pub fn build_imate_definition(inputs: &IMateFeatureInputs) -> Result<IMateDefinition, Error> {
    let recipe = IMateRecipe {
        version: 1,
        body: inputs.body.clone(),
        entity: inputs.entity.clone(),
        category: inputs.category,
        assembly_type: inputs.assembly_type,
        motion_type: inputs.motion_type,
        solution: inputs.solution,
        offset: inputs.offset.clone(),
        angle: inputs.angle.clone(),
        ratio: inputs.ratio.clone(),
        max_limit_enabled: inputs.max_limit_enabled,
        max_limit: inputs.max_limit.clone(),
        min_limit_enabled: inputs.min_limit_enabled,
        min_limit: inputs.min_limit.clone(),
        matching_list: inputs.matching_list.clone(),
    };
    let definition = IMateDefinition::from_recipe(recipe).map_err(Error)?;
    definition.resolve().map_err(Error)?;
    Ok(definition)
}

/// Allocate the next canonical `iMate:<N>` name in the document snapshot.
pub fn next_imate_name(snapshot: &DocumentSnapshot) -> Result<String, Error> {
    let prefix = "iMate:";
    for index in 1u64..=10_000 {
        let candidate = format!("{prefix}{index}");
        if !snapshot
            .work_geometry
            .features()
            .iter()
            .any(|feature| feature.name() == candidate)
        {
            return Ok(candidate);
        }
    }
    Err(Error("iMate naming: exhausted candidate range".into()))
}

/// Prepare a new iMate feature (named `iMate:1`, `iMate:2`, ... unless overridden) without mutating the document.
pub fn prepare_imate_definition(
    snapshot: &DocumentSnapshot,
    inputs: &IMateFeatureInputs,
) -> Result<PreparedIMate, Error> {
    let definition = build_imate_definition(inputs)?;
    let name = match inputs.name.as_deref().map(str::trim) {
        Some(custom) if !custom.is_empty() => custom.to_owned(),
        _ => next_imate_name(snapshot)?,
    };
    Ok(PreparedIMate { name, definition })
}

/// Replace an existing iMate feature's definition inside a transaction/preview candidate.
pub fn replace_imate(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: IMateDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_imate(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
