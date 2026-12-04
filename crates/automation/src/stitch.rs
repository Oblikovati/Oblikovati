// SPDX-License-Identifier: GPL-2.0-only
//! Typed Part Surface Stitch creation and editing through the certified part replay owner (#3918).
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        FeatureId,
        stitch::{StitchDefinition, StitchRecipe},
    },
    history::{DocumentSnapshot, RecipeReservations},
};

/// Typed desktop/automation inputs for creating or editing a Part Surface Stitch feature.
#[derive(Clone, Debug, PartialEq)]
pub struct StitchInputs {
    pub surfaces: Vec<Vec<u8>>,
    pub maintain_as_surface: bool,
    /// Maximum stitching tolerance in millimeters.
    pub maximum_tolerance_mm: f64,
    pub show_edge_conditions: bool,
    pub show_near_tangent: bool,
}

/// A validated Stitch recipe shared by preview and commit.
#[derive(Clone)]
pub struct PreparedStitch {
    name: String,
    definition: StitchDefinition,
}

impl PreparedStitch {
    /// Inspect the generated feature name (`Stitch Surface1`, `Stitch Surface2`, ...).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Inspect the validated Stitch definition; example: `prepared.definition()`.
    pub fn definition(&self) -> &StitchDefinition {
        &self.definition
    }

    /// Add the prepared Stitch recipe to a private candidate.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_stitch(&self.name, self.definition, ids)
            .map_err(|cause| Error(cause.to_string()))
    }
}

/// Build a validated Stitch definition from desktop/automation inputs.
/// Example: `build_stitch_definition(&inputs)?`.
pub fn build_stitch_definition(inputs: &StitchInputs) -> Result<StitchDefinition, Error> {
    let recipe = StitchRecipe {
        version: 1,
        surfaces: inputs.surfaces.clone(),
        maintain_as_surface: inputs.maintain_as_surface,
        maximum_tolerance_mm: inputs.maximum_tolerance_mm,
        show_edge_conditions: inputs.show_edge_conditions,
        show_near_tangent: inputs.show_near_tangent,
    };
    StitchDefinition::from_recipe(recipe).map_err(Error)
}

/// Prepare a new Stitch (`Stitch Surface1`) feature without mutating the document.
/// Example: `prepare_stitch_definition(snapshot, &inputs)?`.
pub fn prepare_stitch_definition(
    snapshot: &DocumentSnapshot,
    inputs: &StitchInputs,
) -> Result<PreparedStitch, Error> {
    let definition = build_stitch_definition(inputs)?;
    Ok(PreparedStitch {
        name: crate::fillet::next_name(snapshot, "Stitch Surface")?,
        definition,
    })
}

/// Replace an existing Stitch feature's definition inside a transaction/preview candidate.
/// Example: `replace_stitch(candidate, id, definition)?`.
pub fn replace_stitch(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    definition: StitchDefinition,
) -> Result<(), Error> {
    snapshot
        .edit_stitch(id, definition)
        .map_err(|cause| Error(cause.to_string()))
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum WireTolerance {
    Number(f64),
    Expr(String),
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireStitchArgs {
    #[serde(default)]
    surface_refs: Vec<String>,
    #[serde(default)]
    tolerance: Option<WireTolerance>,
    #[serde(default)]
    maximum_tolerance_mm: Option<f64>,
    #[serde(default = "default_true")]
    maintain_as_surface: bool,
    #[serde(default)]
    show_edge_conditions: bool,
    #[serde(default)]
    show_near_tangent: bool,
}

fn default_true() -> bool {
    true
}

/// Wire handler for `features.add` with `kind = "stitch"` (#4253, #4261).
pub(crate) fn apply<
    O: oblikovati_session::TransactionObserver,
    W: oblikovati_session::workspace::WorkspaceObserver,
    F: oblikovati_persistence::file_access::DocumentFiles,
>(
    files: &mut oblikovati_session::files::FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: oblikovati_api::wire::AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let input = serde_json::from_value::<WireStitchArgs>(request.args.0.unwrap_or_default())
        .map_err(|cause| Error(format!("stitch arguments: {cause}")))?;
    let (document, owner, policy, guid) =
        crate::part_feature_transaction::prepare_certified_part_base(
            files,
            replay,
            oblikovati_api::wire::featureargs::KIND_STITCH,
        )?;
    owner.ensure_part(files, document).map_err(Error)?;
    let (surfaces, maximum_tolerance_mm) = {
        let workspace = files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| Error(cause.to_string()))?;
        let snapshot = session.snapshot();
        let evaluation = owner.current_part(files, document).map_err(Error)?;
        let surfaces = resolve_wire_surfaces(
            snapshot,
            evaluation,
            session.history(),
            guid,
            &input.surface_refs,
        )?;
        let tol_mm = resolve_tolerance_mm(snapshot, &input)?;
        (surfaces, tol_mm)
    };
    let inputs = StitchInputs {
        surfaces,
        maintain_as_surface: input.maintain_as_surface,
        maximum_tolerance_mm,
        show_edge_conditions: input.show_edge_conditions,
        show_near_tangent: input.show_near_tangent,
    };
    let prepared = {
        let snapshot = files
            .workspace()
            .session(document)
            .map_err(|cause| Error(cause.to_string()))?
            .snapshot();
        prepare_stitch_definition(snapshot, &inputs)?
    };
    crate::part_feature_transaction::commit_blend_feature(
        files,
        owner,
        document,
        guid,
        policy,
        "Stitch",
        |snapshot, ids| prepared.create(snapshot, ids),
    )
}

fn resolve_tolerance_mm(snapshot: &DocumentSnapshot, input: &WireStitchArgs) -> Result<f64, Error> {
    if let Some(mm) = input.maximum_tolerance_mm {
        return Ok(mm);
    }
    match &input.tolerance {
        Some(WireTolerance::Number(mm)) => {
            if !mm.is_finite() || *mm <= 0.0 {
                return Err(Error(format!(
                    "stitch tolerance {mm}: expected a finite positive number in mm"
                )));
            }
            return Ok(*mm);
        }
        Some(WireTolerance::Expr(raw)) => {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                let cm = snapshot
                    .parameters
                    .evaluate_scalar_expression(
                        trimmed,
                        oblikovati_model::quantity::Dimension::Length,
                    )
                    .map(|q| q.value)
                    .map_err(|cause| Error(format!("stitch tolerance {trimmed:?}: {cause}")))?;
                return Ok(cm * 10.0);
            }
        }
        None => {}
    }
    Ok(0.01)
}

fn resolve_wire_surfaces(
    snapshot: &DocumentSnapshot,
    evaluation: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: oblikovati_model::identity::DocumentGuid,
    refs: &[String],
) -> Result<Vec<Vec<u8>>, Error> {
    if refs.is_empty() {
        let mut keys = Vec::new();
        for (_, body) in evaluation.ordered_body_outputs() {
            if body.is_surface() {
                keys.push(
                    body.body_reference_key(history, guid)
                        .map_err(Error)?
                        .to_vec(),
                );
            }
        }
        return Ok(keys);
    }
    let mut keys = Vec::with_capacity(refs.len());
    for raw in refs {
        let trimmed = raw.trim();
        if let Some(key) = resolve_feature_body_key(snapshot, evaluation, history, guid, trimmed)? {
            keys.push(key);
        } else {
            keys.push(crate::reference_bytes::hex_bytes(trimmed)?);
        }
    }
    Ok(keys)
}

fn resolve_feature_body_key(
    snapshot: &DocumentSnapshot,
    evaluation: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: oblikovati_model::identity::DocumentGuid,
    name: &str,
) -> Result<Option<Vec<u8>>, Error> {
    let Some(feat) = snapshot
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == name)
    else {
        return Ok(None);
    };
    for (fid, body) in evaluation.ordered_body_outputs() {
        if fid == feat.id() {
            return Ok(Some(
                body.body_reference_key(history, guid)
                    .map_err(Error)?
                    .to_vec(),
            ));
        }
    }
    Ok(None)
}
