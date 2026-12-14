// SPDX-License-Identifier: GPL-2.0-only
//! Resolve the Sweep command and the features.add API through certified Part replay.
use oblikovati_api::{
    Error,
    wire::{AddFeatureArgs, featureargs::Sweep},
};
use oblikovati_martensite::{PrismResolutionPolicy, certified_sketch_regions_with_datums};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        sketch_prism::PrismBoolean,
        sketch_sweep::{
            SketchSweepDefinition, planar_sweep_paths, resolve_sweep_path_by_index,
            spatial_sweep_paths,
        },
        work_geometry::WorkGeometryEvaluation,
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
    let raw_args = request.args.0.clone();
    let input: Sweep =
        crate::part_feature_transaction::decode_feature_args(request, "sweep", "Sweep")?;
    let (document, owner, policy, datums, guid) =
        crate::part_feature_transaction::prepare_certified_part(files, replay, "sweep")?;
    let target = matches!(input.operation.as_str(), "join" | "cut")
        .then(|| sweep_boolean_target(files, owner, document, None))
        .transpose()?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    let thin = crate::extrusion::parse_thin_feature_json(snapshot, raw_args.as_ref())?;
    let prepared =
        prepare_sweep_for_target_with_thin(snapshot, &datums, policy, &input, target, thin)?;
    crate::part_feature_transaction::commit_blend_feature(
        files,
        owner,
        document,
        guid,
        policy,
        "Sweep",
        |snapshot, ids| prepared.create(snapshot, ids),
    )
}

/// Find the sole other live solid for a Sweep Boolean.
/// Example: `sweep_boolean_target(files, replay, document, None)?` before creating a Sweep.
pub fn sweep_boolean_target<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    replay: &dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    except: Option<FeatureId>,
) -> Result<Vec<u8>, Error> {
    let evaluated = replay.current_part(files, document).map_err(Error)?;
    let mut bodies = evaluated
        .health()
        .iter()
        .filter(|row| Some(row.feature) != except)
        .filter_map(|row| evaluated.body(row.feature))
        .filter(|body| !body.is_surface());
    let (Some(body), None) = (bodies.next(), bodies.next()) else {
        return Err(Error(
            "sweep Boolean: expected one eligible target body".into(),
        ));
    };
    let workspace = files.workspace();
    let session = workspace.session(document).map_err(api_error)?;
    let guid = workspace
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    body.body_reference_key(session.history(), guid)
        .map(<[u8]>::to_vec)
        .map_err(Error)
}

/// A Sweep whose transient input indices have been resolved to authored sources.
#[derive(Clone)]
pub struct PreparedSweep {
    name: String,
    definition: SketchSweepDefinition,
}

/// Resolve a Sweep into an independent surface feature. Example: `prepare_surface_sweep(snapshot, datums, policy, input)?`.
pub fn prepare_surface_sweep(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: PrismResolutionPolicy,
    input: &Sweep,
) -> Result<PreparedSweep, Error> {
    let source = prepare_sweep(snapshot, datums, policy, input)?;
    Ok(PreparedSweep {
        name: crate::fillet::next_name(snapshot, "SweepSrf")?,
        definition: source.definition.with_surface_output(true),
    })
}
impl PreparedSweep {
    /// Append the recipe to a private candidate. Example: `prepared.create(snapshot, ids)?`.
    pub fn create(
        self,
        snapshot: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        snapshot
            .create_sketch_sweep(&self.name, self.definition, ids)
            .map_err(api_error)
    }
}

/// Discover the only visible, unambiguous profile and independent straight path.
/// Example: `automatic_sweep(snapshot, &datums, policy)` for a new Sweep draft.
pub fn automatic_sweep(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: PrismResolutionPolicy,
) -> Option<Sweep> {
    let mut profiles = Vec::new();
    let mut paths = Vec::new();
    for (index, sketch) in snapshot
        .sketches
        .sketches()
        .iter()
        .enumerate()
        .filter(|(_, sketch)| sketch.visible())
    {
        let regions = certified_sketch_regions_with_datums(snapshot, sketch.id(), policy, datums)
            .unwrap_or_default();
        if !regions.is_empty() {
            for region in 0..regions.len() {
                profiles.push((i64::try_from(index).ok()?, i64::try_from(region).ok()?));
            }
        } else if planar_sweep_paths(sketch.geometry()).len() == 1 {
            paths.push(i64::try_from(index).ok()?);
        }
    }
    let planar_count = snapshot.sketches.sketches().len();
    for (index, spatial) in snapshot
        .sketches
        .spatial_sketches()
        .iter()
        .enumerate()
        .filter(|(_, sketch)| sketch.visible())
    {
        if spatial_sweep_paths(spatial).len() == 1 {
            paths.push(i64::try_from(planar_count + index).ok()?);
        }
    }
    let ([(sketch_index, profile_index)], [path_sketch_index]) =
        (profiles.as_slice(), paths.as_slice())
    else {
        return None;
    };
    Some(Sweep {
        sketch_index: *sketch_index,
        profile_index: *profile_index,
        path_sketch_index: *path_sketch_index,
        path_index: 0,
        ..Default::default()
    })
}

/// Translate the current indexed selections into a durable Sweep recipe.
/// Example: `prepare_sweep(snapshot, &datums, policy, &input)?`.
pub fn prepare_sweep(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: PrismResolutionPolicy,
    input: &Sweep,
) -> Result<PreparedSweep, Error> {
    prepare_sweep_for_target(snapshot, datums, policy, input, None)
}

/// Prepare the typed Sweep and bind its optional Join target.
/// Example: `prepare_sweep_for_target(snapshot, &datums, policy, &input, target)?`.
pub fn prepare_sweep_for_target(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: PrismResolutionPolicy,
    input: &Sweep,
    target: Option<Vec<u8>>,
) -> Result<PreparedSweep, Error> {
    prepare_sweep_for_target_with_thin(snapshot, datums, policy, input, target, None)
}

fn prepare_sweep_for_target_with_thin(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: PrismResolutionPolicy,
    input: &Sweep,
    target: Option<Vec<u8>>,
    thin: Option<oblikovati_model::feature::thin_feature::ThinFeatureSpec>,
) -> Result<PreparedSweep, Error> {
    validate_options(input)?;
    let base = build_sweep_definition(snapshot, datums, policy, input, thin.is_some())?;
    let definition = apply_sweep_modifiers(snapshot, base, input, target, thin)?;
    definition
        .resolve(&snapshot.part_eval_snapshot(), datums)
        .map_err(api_error)?;
    Ok(PreparedSweep {
        name: crate::fillet::next_name(snapshot, "Sweep")?,
        definition,
    })
}

fn build_sweep_definition(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: PrismResolutionPolicy,
    input: &Sweep,
    allow_open: bool,
) -> Result<SketchSweepDefinition, Error> {
    let profile_sketch = sketch_index(snapshot, input.sketch_index)?;
    let selection = resolve_sweep_profile_selection(
        snapshot,
        datums,
        policy,
        profile_sketch,
        input.profile_index,
        allow_open,
    )?;
    let (path_sketch, traversal) = resolve_sweep_path_by_index(
        &snapshot.part_eval_snapshot(),
        input.path_sketch_index,
        input.path_index,
    )
    .map_err(api_error)?;
    SketchSweepDefinition::new(profile_sketch, selection, path_sketch, traversal).map_err(api_error)
}

fn resolve_sweep_profile_selection(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: PrismResolutionPolicy,
    profile_sketch: DocumentSketchId,
    profile_index: i64,
    allow_open: bool,
) -> Result<oblikovati_model::feature::sketch_prism::SketchPrismSelection, Error> {
    let idx = usize::try_from(profile_index).map_err(|_| {
        Error(format!(
            "sweep profile index {profile_index}: expected non-negative index"
        ))
    })?;
    match certified_sketch_regions_with_datums(snapshot, profile_sketch, policy, datums) {
        Ok(regions) if idx < regions.len() => Ok(regions[idx].selection()),
        Err(err) if !allow_open => Err(api_error(err)),
        Ok(regions) if !allow_open => Err(Error(format!(
            "sweep profile index {profile_index}: expected one of {} closed regions",
            regions.len()
        ))),
        _ => crate::extrusion::resolve_open_sketch_profile(
            snapshot,
            profile_sketch,
            idx,
            None,
            "sweep",
        ),
    }
}

fn apply_sweep_modifiers(
    snapshot: &DocumentSnapshot,
    definition: SketchSweepDefinition,
    input: &Sweep,
    target: Option<Vec<u8>>,
    thin: Option<oblikovati_model::feature::thin_feature::ThinFeatureSpec>,
) -> Result<SketchSweepDefinition, Error> {
    let definition = if input.orientation == "parallelToOriginalProfile" {
        definition.with_fixed_orientation()
    } else if input.taper.trim().is_empty() {
        definition
    } else {
        prepare_sweep_taper(snapshot, definition, &input.taper)?
    };
    let definition = if input.twist.trim().is_empty() {
        definition
    } else {
        prepare_sweep_twist(snapshot, definition, &input.twist)?
    };
    let definition = apply_sweep_boolean(definition, input.operation.as_str(), target)?;
    if thin.is_some() {
        return definition.with_thin_feature(thin).map_err(api_error);
    }
    Ok(definition)
}

fn apply_sweep_boolean(
    definition: SketchSweepDefinition,
    operation: &str,
    target: Option<Vec<u8>>,
) -> Result<SketchSweepDefinition, Error> {
    match (operation, target) {
        ("join", Some(key)) => definition
            .with_boolean_target(PrismBoolean::Join, key)
            .map_err(api_error),
        ("cut", Some(key)) => definition
            .with_boolean_target(PrismBoolean::Cut, key)
            .map_err(api_error),
        ("join" | "cut", None) => Err(Error("sweep Boolean: expected a named target body".into())),
        _ => Ok(definition),
    }
}

/// Resolve a taper expression for a Sweep draft. Example: `prepare_sweep_taper(snapshot, definition, "5 deg")?`.
pub fn prepare_sweep_taper(
    snapshot: &DocumentSnapshot,
    definition: SketchSweepDefinition,
    expression: &str,
) -> Result<SketchSweepDefinition, Error> {
    let taper = crate::move_body::angle(snapshot, expression, "sweep taper")?;
    definition.with_taper(taper).map_err(api_error)
}

/// Resolve the Twist field against the angular unit and parameter environment.
/// Example: `prepare_sweep_twist(snapshot, definition, "90 deg")?`.
pub fn prepare_sweep_twist(
    snapshot: &DocumentSnapshot,
    definition: SketchSweepDefinition,
    expression: &str,
) -> Result<SketchSweepDefinition, Error> {
    let angle = crate::move_body::angle(snapshot, expression, "sweep twist")
        .map_err(|cause| Error(format!("sweep twist {expression:?}: {cause}")))?;
    definition.with_twist(angle).map_err(api_error)
}

fn validate_options(input: &Sweep) -> Result<(), Error> {
    if input.orientation == "parallelToOriginalProfile" && !input.taper.trim().is_empty() {
        return Err(Error(
            "sweep taper: Fixed orientation uses the original profile".into(),
        ));
    }
    if input.orientation == "parallelToOriginalProfile" && !input.twist.trim().is_empty() {
        return Err(Error(
            "sweep twist: Fixed orientation uses the original profile".into(),
        ));
    }
    if !matches!(input.definition_type.as_str(), "" | "path")
        || !matches!(input.operation.as_str(), "" | "new" | "join" | "cut")
        || !matches!(
            input.orientation.as_str(),
            "" | "normalToPath" | "parallelToOriginalProfile"
        )
        || input
            .align_vector
            .as_ref()
            .is_some_and(|items| !items.is_empty())
        || input
            .twist_stations
            .as_ref()
            .is_some_and(|items| !items.is_empty())
        || input
            .path_points
            .as_ref()
            .is_some_and(|items| !items.is_empty())
        || input.rail_sketch_index != 0
        || input.rail_index != 0
        || !input.scaling.is_empty()
        || !input.guide_face_key.is_empty()
        || input.tool_body_index.is_some()
    {
        return Err(Error("sweep options: expected New Solid, Join or Cut with Follow Path or Fixed orientation, without a guide or station overrides".into()));
    }
    Ok(())
}

fn sketch_index(snapshot: &DocumentSnapshot, index: i64) -> Result<DocumentSketchId, Error> {
    usize::try_from(index)
        .ok()
        .and_then(|index| snapshot.sketches.sketches().get(index))
        .map(|sketch| sketch.id())
        .ok_or_else(|| {
            Error(format!(
                "sweep sketch index {index}: expected an index in 0..{}",
                snapshot.sketches.sketches().len()
            ))
        })
}

fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}
