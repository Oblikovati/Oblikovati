// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Pattern Mirror creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        mirror::{
            MirrorComputeMethod, MirrorDefinition, MirrorMode, MirrorPlaneRef, MirrorRecipe,
            MirrorSolidOperation,
        },
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// Typed desktop/automation inputs for creating or editing a Part Pattern Mirror feature.
#[derive(Clone, Debug, PartialEq)]
pub struct MirrorInputs {
    pub mode: MirrorMode,
    pub sources: Vec<FeatureId>,
    pub target_body: Option<Vec<u8>>,
    pub origin: [f64; 3],
    pub normal: [f64; 3],
    pub plane_ref: Option<MirrorPlaneRef>,
    pub remove_original: bool,
    pub solid_operation: MirrorSolidOperation,
    pub compute_method: MirrorComputeMethod,
    pub included_surfaces: Vec<FeatureId>,
}

/// A validated Mirror recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedMirror {
    name: String,
    definition: MirrorDefinition,
}

impl PreparedMirror {
    /// Inspect the generated feature name (`Mirror1`, `Mirror2`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Mirror definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &MirrorDefinition {
        &self.definition
    }

    /// Add the prepared Mirror recipe to a private candidate; example: `prepared.create(candidate, ids)?`.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_mirrored_features(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated v2 Mirror definition from desktop/automation inputs.
///
/// # Example
/// ```no_run
/// use oblikovati_automation::{MirrorInputs, build_mirror_definition};
/// use oblikovati_model::feature::{
///     FeatureId,
///     mirror::{MirrorComputeMethod, MirrorMode, MirrorSolidOperation},
/// };
/// let inputs = MirrorInputs {
///     mode: MirrorMode::Features,
///     sources: vec![FeatureId(1)],
///     target_body: None,
///     origin: [0.0; 3],
///     normal: [1.0, 0.0, 0.0],
///     plane_ref: None,
///     remove_original: false,
///     solid_operation: MirrorSolidOperation::NewSolid,
///     compute_method: MirrorComputeMethod::Identical,
///     included_surfaces: Vec::new(),
/// };
/// let _ = build_mirror_definition(&inputs);
/// ```
pub fn build_mirror_definition(inputs: &MirrorInputs) -> Result<MirrorDefinition, Error> {
    let recipe = MirrorRecipe {
        version: 2,
        sources: inputs.sources.clone(),
        origin: inputs.origin,
        normal: inputs.normal,
        mode: inputs.mode,
        target_body: inputs.target_body.clone(),
        additional_target_bodies: Vec::new(),
        remove_original: inputs.remove_original,
        solid_operation: inputs.solid_operation,
        compute_method: inputs.compute_method,
        included_surfaces: inputs.included_surfaces.clone(),
        plane_ref: inputs.plane_ref,
    };
    MirrorDefinition::new(recipe).map_err(Error)
}

/// Prepare a new Mirror feature (`Mirror1`, `Mirror2`, ...) without mutating the document.
pub fn prepare_mirror_definition(
    snapshot: &DocumentSnapshot,
    inputs: &MirrorInputs,
) -> Result<PreparedMirror, Error> {
    let definition = build_mirror_definition(inputs)?;
    Ok(PreparedMirror {
        name: crate::fillet::next_name(snapshot, "Mirror")?,
        definition,
    })
}

/// Replace an existing Mirror feature's definition inside a transaction/preview candidate.
pub fn replace_mirror(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: MirrorDefinition,
) -> Result<(), Error> {
    snapshot
        .replace_mirror(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
