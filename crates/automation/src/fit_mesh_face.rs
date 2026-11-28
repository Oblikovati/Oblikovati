// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Surface Fit Mesh Face creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        fit_mesh_face::{FitMeshFaceDefinition, FitMeshFaceRecipe, FitMeshFaceType},
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// Typed desktop/automation inputs for creating or editing a Part Surface Fit Mesh Face feature.
#[derive(Clone, Debug, PartialEq)]
pub struct FitMeshFaceInputs {
    pub target_body: Vec<u8>,
    pub facets: Vec<Vec<u8>>,
    pub face_type: FitMeshFaceType,
    pub brush_size: u32,
    pub tolerance_cm: f64,
}

/// A validated Fit Mesh Face recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedFitMeshFace {
    name: String,
    definition: FitMeshFaceDefinition,
}

impl PreparedFitMeshFace {
    /// Inspect the generated feature name (`Surface1`, `Surface2`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Fit Mesh Face definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &FitMeshFaceDefinition {
        &self.definition
    }

    /// Add the prepared Fit Mesh Face recipe to a private candidate or transaction.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_fit_mesh_face(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Fit Mesh Face definition from desktop/automation inputs.
/// Example: `build_fit_mesh_face_definition(&inputs)?`.
pub fn build_fit_mesh_face_definition(
    inputs: &FitMeshFaceInputs,
) -> Result<FitMeshFaceDefinition, Error> {
    let recipe = FitMeshFaceRecipe {
        version: 1,
        target_body: inputs.target_body.clone(),
        facets: inputs.facets.clone(),
        face_type: inputs.face_type,
        brush_size: inputs.brush_size,
        tolerance_cm: inputs.tolerance_cm,
    };
    FitMeshFaceDefinition::from_recipe(recipe).map_err(Error)
}

/// Prepare a new Fit Mesh Face feature (`Surface1`, `Surface2`, ...) without mutating the document.
/// Example: `prepare_fit_mesh_face_definition(snapshot, &inputs)?`.
pub fn prepare_fit_mesh_face_definition(
    snapshot: &DocumentSnapshot,
    inputs: &FitMeshFaceInputs,
) -> Result<PreparedFitMeshFace, Error> {
    let definition = build_fit_mesh_face_definition(inputs)?;
    Ok(PreparedFitMeshFace {
        name: crate::fillet::next_name(snapshot, "Surface")?,
        definition,
    })
}

/// Replace an existing Fit Mesh Face feature's definition inside a transaction/preview candidate.
/// Example: `replace_fit_mesh_face(candidate, id, definition)?`.
pub fn replace_fit_mesh_face(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: FitMeshFaceDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_fit_mesh_face(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
