// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Modify Combine creation and editing through the certified part replay owner (#3918, #4362).
use oblikovati_api::{Error, wire::AddFeatureArgs};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{
        FeatureId,
        combine::{CombineDefinition, CombineOperation, CombineRecipe},
        part::PartFeatureEvaluation,
        sketch_prism::resolve_body_selector_index,
    },
    history::{DocumentEditHistory, DocumentSnapshot, RecipeReservations},
    identity::DocumentGuid,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde_json::Value;

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CombineWireArgs {
    #[serde(default)]
    target_index: Option<i64>,
    #[serde(default)]
    base_body: String,
    #[serde(default)]
    target_body: String,
    #[serde(default)]
    tool_index: Option<i64>,
    #[serde(default)]
    tool_indices: Option<Vec<i64>>,
    #[serde(default)]
    tool_bodies: Option<Vec<Value>>,
    #[serde(default)]
    operation: String,
    #[serde(default)]
    keep_tool_bodies: bool,
}

struct BodyCandidate {
    key_bytes: Vec<u8>,
    key_hex: String,
    name: String,
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let input: CombineWireArgs =
        crate::part_feature_transaction::decode_feature_args(request, "combine", "Combine")?;
    let (document, owner, policy, guid) =
        crate::part_feature_transaction::prepare_certified_part_base(files, replay, "combine")?;
    let session = files.workspace().session(document).map_err(api_error)?;
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    let candidates =
        collect_solid_candidates(evaluation, session.snapshot(), session.history(), guid)?;
    let inputs = resolve_wire_inputs(&input, &candidates)?;
    let prepared = prepare_combine_definition(session.snapshot(), &inputs)?;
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

fn collect_solid_candidates(
    evaluation: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    snapshot: &DocumentSnapshot,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Result<Vec<BodyCandidate>, Error> {
    evaluation
        .ordered_bodies()
        .filter(|body| !body.is_surface())
        .enumerate()
        .map(|(index, body)| build_body_candidate(index, body, snapshot, history, guid))
        .collect()
}

fn build_body_candidate(
    index: usize,
    body: &NamedSolid,
    snapshot: &DocumentSnapshot,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> Result<BodyCandidate, Error> {
    let key_bytes = body
        .body_reference_key(history, guid)
        .map_err(Error)?
        .to_vec();
    let key_hex: String = key_bytes.iter().map(|b| format!("{b:02x}")).collect();
    let name = snapshot
        .body_names
        .get(&key_hex)
        .cloned()
        .unwrap_or_else(|| format!("Solid{}", index + 1));
    Ok(BodyCandidate {
        key_bytes,
        key_hex,
        name,
    })
}

fn resolve_wire_inputs(
    input: &CombineWireArgs,
    candidates: &[BodyCandidate],
) -> Result<CombineInputs, Error> {
    let base_body = resolve_base_body(input, candidates)?;
    let tool_bodies = resolve_tool_bodies(input, candidates)?;
    let operation = parse_operation(&input.operation)?;
    Ok(CombineInputs {
        base_body,
        tool_bodies,
        operation,
        keep_toolbodies: input.keep_tool_bodies,
    })
}

fn resolve_base_body(
    input: &CombineWireArgs,
    candidates: &[BodyCandidate],
) -> Result<Vec<u8>, Error> {
    let named = if !input.base_body.trim().is_empty() {
        Some(input.base_body.trim())
    } else if !input.target_body.trim().is_empty() {
        Some(input.target_body.trim())
    } else {
        None
    };
    if let Some(selector) = named {
        return resolve_named_body(selector, candidates, "combine baseBody");
    }
    resolve_body_by_index(input.target_index.unwrap_or(0), candidates, "targetIndex")
}

fn resolve_tool_bodies(
    input: &CombineWireArgs,
    candidates: &[BodyCandidate],
) -> Result<Vec<Vec<u8>>, Error> {
    if let Some(entries) = input.tool_bodies.as_deref().filter(|list| !list.is_empty()) {
        return entries
            .iter()
            .map(|entry| resolve_tool_value(entry, candidates))
            .collect();
    }
    if let Some(indices) = input
        .tool_indices
        .as_deref()
        .filter(|list| !list.is_empty())
    {
        return indices
            .iter()
            .map(|&idx| resolve_body_by_index(idx, candidates, "toolIndices"))
            .collect();
    }
    let idx = input.tool_index.ok_or_else(|| {
        Error("combine toolIndex: expected toolIndex, toolIndices, or toolBodies".into())
    })?;
    Ok(vec![resolve_body_by_index(idx, candidates, "toolIndex")?])
}

fn resolve_tool_value(value: &Value, candidates: &[BodyCandidate]) -> Result<Vec<u8>, Error> {
    if let Some(index) = value.as_i64() {
        return resolve_body_by_index(index, candidates, "toolBodies");
    }
    if let Some(selector) = value.as_str() {
        return resolve_named_body(selector.trim(), candidates, "combine toolBodies");
    }
    Err(Error(format!(
        "combine toolBodies entry {value}: expected a body index, name, or reference key"
    )))
}

fn resolve_body_by_index(
    index: i64,
    candidates: &[BodyCandidate],
    field: &str,
) -> Result<Vec<u8>, Error> {
    usize::try_from(index)
        .ok()
        .and_then(|idx| candidates.get(idx))
        .map(|candidate| candidate.key_bytes.clone())
        .ok_or_else(|| {
            Error(format!(
                "combine {field} {index}: expected a current solid body index in 0..{}",
                candidates.len()
            ))
        })
}

fn resolve_named_body(
    selector: &str,
    candidates: &[BodyCandidate],
    context: &str,
) -> Result<Vec<u8>, Error> {
    let pairs: Vec<(String, String)> = candidates
        .iter()
        .map(|c| (c.name.clone(), c.key_hex.clone()))
        .collect();
    let idx = resolve_body_selector_index(selector, &pairs, context).map_err(Error)?;
    Ok(candidates[idx].key_bytes.clone())
}

fn parse_operation(raw: &str) -> Result<CombineOperation, Error> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "join" => Ok(CombineOperation::Join),
        "cut" => Ok(CombineOperation::Cut),
        "intersect" => Ok(CombineOperation::Intersect),
        other => Err(Error(format!(
            "combine operation {other:?}: expected \"join\", \"cut\", or \"intersect\""
        ))),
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
