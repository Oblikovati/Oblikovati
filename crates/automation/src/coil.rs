// SPDX-License-Identifier: GPL-2.0-only
//! Resolve Coil commands and the features.add "coil" API through certified Part replay.
use oblikovati_api::{
    Error,
    wire::{AddFeatureArgs, featureargs::Coil},
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        sketch_coil::{
            CoilAxisSource, CoilEndTreatment, CoilHandedness, CoilMethod, SketchCoilDefinition,
            SketchCoilRecipe,
        },
        sketch_prism::{PrismBoolean, SketchPrismSelection},
        sketch_revolve::RevolveBooleanRecipe,
        work_axis::WorkAxisReference,
        work_geometry::{DatumAngle, DatumLength, WorkGeometryEvaluation},
    },
    history::{DocumentSnapshot, RecipeReservations},
    identity::{DatumReference, DocumentGuid},
    quantity::Dimension,
    sketch::SketchEntityId,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

const EPSILON: f64 = 1e-9;

/// A validated Coil whose inputs are bound to authored sketch, axis, and body identities.
#[derive(Clone)]
pub struct PreparedCoil {
    name: String,
    definition: SketchCoilDefinition,
}

impl PreparedCoil {
    /// Append the recipe to a private candidate. Example: `prepared.create(snapshot, ids)?`.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_sketch_coil(&self.name, self.definition, ids)
            .map_err(api_error)
    }

    /// Inspect the prepared authored definition. Example: `prepared.definition()`.
    pub fn definition(&self) -> &SketchCoilDefinition {
        &self.definition
    }
}

/// Typed inputs for preparing a Coil definition from desktop or automation callers.
pub struct CoilInputs<'a> {
    pub sketch: DocumentSketchId,
    pub selection: SketchPrismSelection,
    pub axis: CoilAxisSource,
    pub axis_reversed: bool,
    pub method: CoilMethod,
    pub pitch: &'a str,
    pub revolutions: &'a str,
    pub height: &'a str,
    pub taper: &'a str,
    pub handedness: CoilHandedness,
    pub start_end: Option<(&'a str, &'a str)>,
    pub end_end: Option<(&'a str, &'a str)>,
    pub boolean_target: Option<(PrismBoolean, Vec<u8>)>,
}

/// Build and validate a Coil definition from authored inputs and scalar expressions.
pub fn build_coil_definition(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    inputs: CoilInputs<'_>,
) -> Result<SketchCoilDefinition, Error> {
    let pitch = matches!(
        inputs.method,
        CoilMethod::PitchAndRevolution | CoilMethod::PitchAndHeight | CoilMethod::Spiral
    )
    .then(|| parse_positive_length(snapshot, inputs.pitch, "coil pitch"))
    .transpose()?;
    let revolutions = matches!(
        inputs.method,
        CoilMethod::PitchAndRevolution | CoilMethod::RevolutionAndHeight | CoilMethod::Spiral
    )
    .then(|| parse_positive_revolutions(snapshot, inputs.revolutions))
    .transpose()?;
    let height = matches!(
        inputs.method,
        CoilMethod::RevolutionAndHeight | CoilMethod::PitchAndHeight
    )
    .then(|| parse_positive_length(snapshot, inputs.height, "coil height"))
    .transpose()?;
    let taper = if inputs.method == CoilMethod::Spiral || inputs.taper.trim().is_empty() {
        DatumAngle::constant(0.0).map_err(api_error)?
    } else {
        parse_taper_angle(snapshot, inputs.taper)?
    };
    let start_end = inputs
        .start_end
        .map(|(flat, trans)| parse_end_treatment(snapshot, flat, trans, "start"))
        .transpose()?;
    let end_end = inputs
        .end_end
        .map(|(flat, trans)| parse_end_treatment(snapshot, flat, trans, "end"))
        .transpose()?;
    let boolean_target = inputs
        .boolean_target
        .map(|(operation, key)| RevolveBooleanRecipe { operation, key });
    let definition = SketchCoilDefinition::from_recipe(&SketchCoilRecipe {
        version: 1,
        sketch: inputs.sketch,
        selection: inputs.selection,
        axis: inputs.axis,
        axis_reversed: inputs.axis_reversed,
        method: inputs.method,
        pitch,
        revolutions,
        height,
        taper,
        handedness: inputs.handedness,
        start_end,
        end_end,
        boolean_target,
    })
    .map_err(Error)?;
    definition
        .resolve_with_datums(&snapshot.part_eval_snapshot(), datums)
        .map_err(Error)?;
    Ok(definition)
}

/// Build a validated Coil definition and reserve its next unique `CoilN` name.
pub fn prepare_coil_definition(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    inputs: CoilInputs<'_>,
) -> Result<PreparedCoil, Error> {
    let definition = build_coil_definition(snapshot, datums, inputs)?;
    Ok(PreparedCoil {
        name: crate::fillet::next_name(snapshot, "Coil")?,
        definition,
    })
}

fn parse_positive_length(
    snapshot: &DocumentSnapshot,
    expression: &str,
    label: &str,
) -> Result<DatumLength, Error> {
    let normalized = expression.trim().replace(',', ".");
    let length = crate::extrusion::positive_length(snapshot, &normalized, label)?;
    let value = length.resolve(&snapshot.parameters).map_err(api_error)?;
    if !value.is_finite() || value <= EPSILON {
        return Err(Error(format!(
            "{label} {expression:?}: expected a positive length greater than 0"
        )));
    }
    Ok(length)
}

fn parse_positive_revolutions(snapshot: &DocumentSnapshot, expression: &str) -> Result<f64, Error> {
    let normalized = expression.trim().replace(',', ".");
    if normalized.is_empty() {
        return Err(Error("coil revolutions: expected a positive number".into()));
    }
    let value = normalized.parse::<f64>().or_else(|_| {
        snapshot
            .parameters
            .evaluate_scalar_expression(&normalized, Dimension::Unitless)
            .map(|q| q.value)
            .map_err(api_error)
    })?;
    if !value.is_finite() || value <= EPSILON {
        return Err(Error(format!(
            "coil revolutions {expression:?}: expected a positive number greater than 0"
        )));
    }
    Ok(value)
}

fn parse_taper_angle(snapshot: &DocumentSnapshot, expression: &str) -> Result<DatumAngle, Error> {
    let normalized = expression.trim().replace(',', ".");
    let angle = crate::move_body::angle(snapshot, &normalized, "coil taper")?;
    let radians = angle.resolve(&snapshot.parameters).map_err(api_error)?;
    if !radians.is_finite() || radians.abs() >= std::f64::consts::FRAC_PI_2 - 1e-4 {
        return Err(Error(format!(
            "coil taper {expression:?}: expected an angle strictly within (-90 deg, 90 deg)"
        )));
    }
    Ok(angle)
}

fn parse_end_treatment(
    snapshot: &DocumentSnapshot,
    flat: &str,
    transition: &str,
    label: &str,
) -> Result<CoilEndTreatment, Error> {
    let parse_nonneg = |expr: &str, kind: &str| -> Result<DatumAngle, Error> {
        let normalized = expr.trim().replace(',', ".");
        if normalized.is_empty() {
            return DatumAngle::constant(0.0).map_err(api_error);
        }
        let angle =
            crate::move_body::angle(snapshot, &normalized, &format!("coil {label} {kind}"))?;
        let rad = angle.resolve(&snapshot.parameters).map_err(api_error)?;
        if !rad.is_finite() || rad < 0.0 {
            return Err(Error(format!(
                "coil {label} {kind} {expr:?}: expected a non-negative angle"
            )));
        }
        Ok(angle)
    };
    Ok(CoilEndTreatment {
        flat_angle: parse_nonneg(flat, "flat angle")?,
        transition_angle: parse_nonneg(transition, "transition angle")?,
    })
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let (input, axis_reversed) = decode_wire_coil_args(request)?;
    let (document, owner, policy, datums, guid) =
        crate::part_feature_transaction::prepare_certified_part(files, replay, "coil")?;
    let target = resolve_coil_boolean_target(files, owner, document, &input.operation)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let prepared = prepare_wire_coil(
        snapshot,
        &datums,
        policy,
        guid,
        &input,
        axis_reversed,
        target,
    )?;
    crate::part_feature_transaction::commit_blend_feature(
        files,
        owner,
        document,
        guid,
        policy,
        "Coil",
        |snapshot, ids| prepared.create(snapshot, ids),
    )
}

fn decode_wire_coil_args(request: AddFeatureArgs) -> Result<(Coil, bool), Error> {
    let raw_args = request.args.0.clone().unwrap_or_default();
    let input: Coil =
        crate::part_feature_transaction::decode_feature_args(request, "coil", "Coil")?;
    let axis_reversed = parse_axis_reversed(&raw_args)?;
    Ok((input, axis_reversed))
}

fn resolve_coil_boolean_target<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    operation: &str,
) -> Result<Option<(PrismBoolean, Vec<u8>)>, Error> {
    let boolean_op = crate::part_feature_transaction::parse_prism_boolean(operation, "coil")?;
    boolean_op
        .map(|op| {
            crate::sweep::sweep_boolean_target(files, owner, document, None).map(|key| (op, key))
        })
        .transpose()
}

fn prepare_wire_coil(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: oblikovati_martensite::PrismResolutionPolicy,
    guid: DocumentGuid,
    input: &Coil,
    axis_reversed: bool,
    target: Option<(PrismBoolean, Vec<u8>)>,
) -> Result<PreparedCoil, Error> {
    let (sketch, selection) = crate::part_feature_transaction::resolve_sketch_profile(
        snapshot,
        datums,
        policy,
        input.sketch_index,
        input.profile_index,
        "coil",
    )?;
    let inputs = build_wire_coil_inputs(
        snapshot,
        guid,
        sketch,
        selection,
        input,
        axis_reversed,
        target,
    )?;
    prepare_coil_definition(snapshot, datums, inputs)
}

fn build_wire_coil_inputs<'a>(
    snapshot: &DocumentSnapshot,
    guid: DocumentGuid,
    sketch: DocumentSketchId,
    selection: SketchPrismSelection,
    input: &'a Coil,
    axis_reversed: bool,
    boolean_target: Option<(PrismBoolean, Vec<u8>)>,
) -> Result<CoilInputs<'a>, Error> {
    Ok(CoilInputs {
        sketch,
        selection,
        axis: parse_axis_ref(guid, snapshot, &input.axis_ref)?,
        axis_reversed,
        method: parse_method(input)?,
        pitch: &input.pitch,
        revolutions: &input.revolutions,
        height: &input.height,
        taper: &input.taper,
        handedness: parse_handedness(&input.handedness)?,
        start_end: optional_end(&input.start_flat_angle, &input.start_transition_angle),
        end_end: optional_end(&input.end_flat_angle, &input.end_transition_angle),
        boolean_target,
    })
}

fn optional_end<'a>(flat: &'a str, transition: &'a str) -> Option<(&'a str, &'a str)> {
    (!flat.trim().is_empty() || !transition.trim().is_empty()).then_some((flat, transition))
}

fn parse_axis_reversed(raw_args: &serde_json::Value) -> Result<bool, Error> {
    let flip = parse_optional_bool(raw_args, "flipDirection")?;
    let reversed = parse_optional_bool(raw_args, "axisReversed")?;
    let negative = parse_optional_direction(raw_args)?;
    Ok(flip ^ reversed ^ negative)
}

fn parse_optional_bool(raw_args: &serde_json::Value, key: &str) -> Result<bool, Error> {
    match raw_args.get(key) {
        None | Some(serde_json::Value::Null) => Ok(false),
        Some(serde_json::Value::Bool(value)) => Ok(*value),
        Some(other) => Err(Error(format!("coil {key} {other}: expected a boolean"))),
    }
}

fn parse_optional_direction(raw_args: &serde_json::Value) -> Result<bool, Error> {
    let Some(value) = raw_args.get("direction") else {
        return Ok(false);
    };
    if value.is_null() {
        return Ok(false);
    }
    let text = value.as_str().ok_or_else(|| {
        Error(format!(
            "coil direction {value}: expected \"positive\" or \"negative\""
        ))
    })?;
    match text.trim().to_ascii_lowercase().as_str() {
        "" | "positive" => Ok(false),
        "negative" => Ok(true),
        other => Err(Error(format!(
            "coil direction {other:?}: expected \"positive\" or \"negative\""
        ))),
    }
}

fn parse_axis_ref(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    axis_ref: &str,
) -> Result<CoilAxisSource, Error> {
    let trimmed = axis_ref.trim();
    if let Some(origin) = parse_origin_axis_ref(trimmed) {
        return Ok(CoilAxisSource::WorkAxis(origin));
    }
    if let Some(raw_id) = trimmed.strip_prefix("entity/") {
        return parse_sketch_axis_entity(axis_ref, raw_id);
    }
    if let Some(raw_id) = trimmed.strip_prefix("axis/") {
        return parse_work_axis_id(guid, snapshot, axis_ref, raw_id);
    }
    if trimmed.starts_with("datum/") {
        return crate::datums::axis_reference(guid, snapshot, trimmed)
            .map(CoilAxisSource::WorkAxis);
    }
    Err(Error(format!(
        "coil axisRef {trimmed:?}: expected origin/axis/x, origin/axis/y, origin/axis/z, axis/<id>, datum/v2/<guid>/<id>, or entity/<id>"
    )))
}

fn parse_origin_axis_ref(trimmed: &str) -> Option<WorkAxisReference> {
    match trimmed.to_ascii_lowercase().as_str() {
        "" | "origin/axis/z" | "z" => Some(WorkAxisReference::OriginZ),
        "origin/axis/x" | "x" => Some(WorkAxisReference::OriginX),
        "origin/axis/y" | "y" => Some(WorkAxisReference::OriginY),
        _ => None,
    }
}

fn parse_sketch_axis_entity(axis_ref: &str, raw_id: &str) -> Result<CoilAxisSource, Error> {
    let id = raw_id.parse::<u64>().map_err(|_| {
        Error(format!(
            "coil axisRef {axis_ref:?}: expected a sketch line entity id (entity/<u64>)"
        ))
    })?;
    Ok(CoilAxisSource::SketchLine(SketchEntityId(id)))
}

fn parse_work_axis_id(
    guid: DocumentGuid,
    snapshot: &DocumentSnapshot,
    axis_ref: &str,
    raw_id: &str,
) -> Result<CoilAxisSource, Error> {
    let id = raw_id.parse::<u64>().map_err(|_| {
        Error(format!(
            "coil axisRef {axis_ref:?}: expected a work axis id (axis/<u64>)"
        ))
    })?;
    let datum = DatumReference::new(guid, FeatureId(id)).map_err(Error)?;
    crate::datums::axis_reference(guid, snapshot, &datum.to_string()).map(CoilAxisSource::WorkAxis)
}

fn parse_method(input: &Coil) -> Result<CoilMethod, Error> {
    match input.type_.trim().to_ascii_lowercase().as_str() {
        "spiral" => {
            if !input.height.trim().is_empty() || !input.taper.trim().is_empty() {
                return Err(Error(
                    "coil spiral: height and taper do not apply to a flat spiral".into(),
                ));
            }
            Ok(CoilMethod::Spiral)
        }
        "" | "helical" => {
            let p = !input.pitch.trim().is_empty();
            let r = !input.revolutions.trim().is_empty();
            let h = !input.height.trim().is_empty();
            match (p, r, h) {
                (true, true, false) => Ok(CoilMethod::PitchAndRevolution),
                (false, true, true) => Ok(CoilMethod::RevolutionAndHeight),
                (true, false, true) => Ok(CoilMethod::PitchAndHeight),
                _ => Err(Error(
                    "coil: specify exactly two of pitch, revolutions, and height".into(),
                )),
            }
        }
        other => Err(Error(format!(
            "coil type {other:?}: expected helical or spiral"
        ))),
    }
}

fn parse_handedness(value: &str) -> Result<CoilHandedness, Error> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "right" => Ok(CoilHandedness::Right),
        "left" => Ok(CoilHandedness::Left),
        other => Err(Error(format!(
            "coil handedness {other:?}: expected right or left"
        ))),
    }
}

fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}
