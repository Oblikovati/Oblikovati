// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Modify Combine creation and editing through the certified part replay owner (#3918, #4362).
use oblikovati_api::{Error, wire::AddFeatureArgs};
use oblikovati_model::{
    feature::{
        FeatureId,
        combine::{CombineDefinition, CombineOperation, CombineRecipe},
        sketch_prism::collect_named_solid_body_refs,
    },
    history::{DocumentSnapshot, RecipeReservations},
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let raw = request
        .args
        .0
        .ok_or_else(|| Error("combine args: expected JSON object".into()))?;
    let (document, owner, policy, guid) =
        crate::part_feature_transaction::prepare_certified_part_base(files, replay, "combine")?;
    let prepared = prepare_combine_from_wire(files, owner, document, guid, &raw)?;
    crate::part_feature_transaction::commit_blend_feature(
        files,
        owner,
        document,
        guid,
        policy,
        "Combine",
        |candidate, ids| prepared.create(candidate, ids),
    )
}

fn prepare_combine_from_wire<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    guid: oblikovati_model::identity::DocumentGuid,
    raw: &serde_json::Value,
) -> Result<PreparedCombine, Error> {
    let session = files.workspace().session(document).map_err(api_error)?;
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let bodies = collect_named_solid_body_refs(
        evaluation,
        Some(&session.snapshot().body_names),
        session.history(),
        guid,
    )
    .map_err(Error)?;
    let recipe = CombineRecipe::from_wire_json(raw, &bodies).map_err(Error)?;
    prepare_combine_definition(session.snapshot(), &inputs_from_recipe(recipe))
}

fn inputs_from_recipe(recipe: CombineRecipe) -> CombineInputs {
    CombineInputs {
        base_body: recipe.base_body,
        tool_bodies: recipe.tool_bodies,
        operation: recipe.operation,
        keep_toolbodies: recipe.keep_toolbodies,
    }
}

fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}

/// Typed desktop/automation inputs for creating or editing a Part Modify Combine feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CombineInputs {
    pub base_body: Vec<u8>,
    pub tool_bodies: Vec<Vec<u8>>,
    pub operation: CombineOperation,
    pub keep_toolbodies: bool,
}

/// A validated Combine recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedCombine {
    name: String,
    definition: CombineDefinition,
}

impl PreparedCombine {
    /// Inspect the validated Combine definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &CombineDefinition {
        &self.definition
    }

    /// Add the prepared Combine recipe to a private candidate; example: `prepared.create(candidate, ids)?`.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_combine(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Combine definition from desktop/automation inputs.
/// Example: `build_combine_definition(&inputs)?`.
pub fn build_combine_definition(inputs: &CombineInputs) -> Result<CombineDefinition, Error> {
    let recipe = CombineRecipe {
        version: 1,
        base_body: inputs.base_body.clone(),
        tool_bodies: inputs.tool_bodies.clone(),
        operation: inputs.operation,
        keep_toolbodies: inputs.keep_toolbodies,
    };
    CombineDefinition::from_recipe(recipe).map_err(Error)
}

/// Prepare a new Combine feature without mutating the document.
/// Example: `prepare_combine_definition(snapshot, &inputs)?`.
pub fn prepare_combine_definition(
    snapshot: &DocumentSnapshot,
    inputs: &CombineInputs,
) -> Result<PreparedCombine, Error> {
    let definition = build_combine_definition(inputs)?;
    Ok(PreparedCombine {
        name: crate::fillet::next_name(snapshot, "Combine")?,
        definition,
    })
}

/// Replace an existing Combine feature's definition inside a transaction/preview candidate.
/// Example: `replace_combine(candidate, id, definition)?`.
pub fn replace_combine(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: CombineDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_combine(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}
