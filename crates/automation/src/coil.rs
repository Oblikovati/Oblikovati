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
    quantity::Dimension,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

const EPSILON: f64 = 1e-9; // tol:numeric minimum positive coil length/revolutions threshold
const TAPER_POLE_MARGIN_RAD: f64 = 1e-4; // tol:geom angular guard keeping coil taper strictly inside (-90, 90) deg

/// A validated Coil whose inputs are bound to authored sketch, axis, and body identities.
#[derive(Clone)]
pub struct PreparedCoil {
    name: String,
    definition: SketchCoilDefinition,
}

impl PreparedCoil {
    /// Append the recipe to a private candidate.
    ///
    /// # Example
    /// ```no_run
    /// fn f(p: oblikovati_automation::PreparedCoil, snap: &mut oblikovati_model::history::DocumentSnapshot, ids: &mut oblikovati_model::history::RecipeReservations<'_>) { let _ = p.create(snap, ids); }
    /// ```
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_sketch_coil(&self.name, self.definition, ids)
            .map_err(api_error)
    }

    /// Inspect the prepared authored definition.
    ///
    /// # Example
    /// ```no_run
    /// fn f(p: &oblikovati_automation::PreparedCoil) { let _ = p.definition(); }
    /// ```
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
///
/// # Example
/// ```no_run
/// fn f(snap: &oblikovati_model::history::DocumentSnapshot, datums: &oblikovati_model::feature::work_geometry::WorkGeometryEvaluation, inputs: oblikovati_automation::CoilInputs<'_>) { let _ = oblikovati_automation::build_coil_definition(snap, datums, inputs); }
/// ```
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
///
/// # Example
/// ```no_run
/// fn f(snap: &oblikovati_model::history::DocumentSnapshot, datums: &oblikovati_model::feature::work_geometry::WorkGeometryEvaluation, inputs: oblikovati_automation::CoilInputs<'_>) { let _ = oblikovati_automation::prepare_coil_definition(snap, datums, inputs); }
/// ```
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
    if !radians.is_finite() || radians.abs() >= std::f64::consts::FRAC_PI_2 - TAPER_POLE_MARGIN_RAD
    {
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
    let input: Coil =
        crate::part_feature_transaction::decode_feature_args(request, "coil", "Coil")?;
    let (document, owner, policy, datums, guid) =
        crate::part_feature_transaction::prepare_certified_part(files, replay, "coil")?;
    let resolved = crate::part_feature_transaction::resolve_boolean_and_profile(
        files,
        owner,
        &crate::part_feature_transaction::BooleanProfileRequest {
            document,
            datums: &datums,
            policy,
            operation: &input.operation,
            sketch_index: input.sketch_index,
            profile_index: input.profile_index,
            label: "coil",
        },
    )?;
    let (target, sketch, selection) = (resolved.target, resolved.sketch, resolved.selection);
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let axis = parse_axis_ref(&input.axis_ref)?;
    let method = parse_method(&input)?;
    let handedness = parse_handedness(&input.handedness)?;
    let start_end = (!input.start_flat_angle.trim().is_empty()
        || !input.start_transition_angle.trim().is_empty())
    .then_some((
        input.start_flat_angle.as_str(),
        input.start_transition_angle.as_str(),
    ));
    let end_end = (!input.end_flat_angle.trim().is_empty()
        || !input.end_transition_angle.trim().is_empty())
    .then_some((
        input.end_flat_angle.as_str(),
        input.end_transition_angle.as_str(),
    ));
    let prepared = prepare_coil_definition(
        snapshot,
        &datums,
        CoilInputs {
            sketch,
            selection,
            axis,
            axis_reversed: false,
            method,
            pitch: &input.pitch,
            revolutions: &input.revolutions,
            height: &input.height,
            taper: &input.taper,
            handedness,
            start_end,
            end_end,
            boolean_target: target,
        },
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

fn parse_axis_ref(axis_ref: &str) -> Result<CoilAxisSource, Error> {
    match axis_ref.trim().to_ascii_lowercase().as_str() {
        "" | "origin/axis/z" | "z" => Ok(CoilAxisSource::WorkAxis(WorkAxisReference::OriginZ)),
        "origin/axis/x" | "x" => Ok(CoilAxisSource::WorkAxis(WorkAxisReference::OriginX)),
        "origin/axis/y" | "y" => Ok(CoilAxisSource::WorkAxis(WorkAxisReference::OriginY)),
        other => Err(Error(format!(
            "coil axisRef {other:?}: expected origin/axis/x, origin/axis/y, or origin/axis/z"
        ))),
    }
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
