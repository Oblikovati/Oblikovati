// SPDX-License-Identifier: GPL-2.0-only
//! Typed feature creation through a document transaction and an injected geometry owner.
use oblikovati_api::{
    Error,
    wire::{self, featureargs::Extrude},
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        sketch_prism::{
            PrismBoolean, SketchPrismDefinition, SketchPrismDirection, SketchPrismExtent,
            SketchPrismOutput, SketchPrismSelection,
        },
        work_geometry::{DatumAngle, DatumLength, WorkGeometryEvaluation},
    },
    history::{DocumentSnapshot, RecipeReservations},
    identity::DocumentGuid,
    quantity::Dimension,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{
    TransactionObserver, files::FileWorkspace, part_evaluation::CurrentPartDatums,
    workspace::WorkspaceObserver,
};

mod boolean;
mod extent;
mod face_geom;
mod length;
use length::distance;
pub use length::{evaluated_extrude_distance, validate_extrude_distance};
pub(crate) use length::{extrusion_length, finite_length, positive_length};
mod region_access;
pub use region_access::ExtrudeRegionAccess;
mod replay;
pub use replay::commit_prepared_extrusion;
use replay::create;
#[path = "extrusion/wire.rs"]
mod wire_args;
pub use wire_args::ExtrudeArgs;

pub(super) const DISTANCE_ROLE: &str = "distance";
pub(super) const SECOND_DISTANCE_ROLE: &str = "distance-b";
pub(super) const TAPER_ROLE: &str = "taper";

/// A current named result prefix for certified extrusion validation.
pub type ExtrudeReplayPrefix = oblikovati_session::OwnedPartReplay;
/// Detached named bodies produced by an extrusion candidate.
pub type CapturedExtrudeCandidate = oblikovati_session::OwnedPartCandidate;
/// The candidate body count and its captured results.
pub type ExtrudePrefixReplay = (usize, CapturedExtrudeCandidate);
type PolicyExtrudePrefix = (
    oblikovati_martensite::PrismResolutionPolicy,
    ExtrudeReplayPrefix,
);

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    backend: Option<&dyn ExtrudeRegionAccess>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let request: wire::AddFeatureArgs = crate::decode(wire::METHOD_FEATURES_ADD, encoded)?;
    let input = wire_args::parse_request(request)?;
    let document = crate::part_owner::active_part(files)?;
    let backend = backend.ok_or_else(|| {
        Error("extrude: expected an injected certified profile and validation service".into())
    })?;
    let prepared = prepare_owned_extrusion_args(files, document, backend, &input, &[], replay)?;
    create(files, document, backend, prepared, false)
}

/// Resolve an extrusion for preview or commit, including named targets and sketch datums.
/// Example: `prepare_owned_extrusion(files, document, backend, &request, Some(owner))?`.
pub fn prepare_owned_extrusion<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    backend: &dyn ExtrudeRegionAccess,
    input: &Extrude,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
) -> Result<PreparedExtrusion, Error> {
    prepare_owned_extrusion_profiles(files, document, backend, input, &[], replay)
}

/// Resolve extra desktop picks in the same arrangement as the primary profile.
/// Example: `prepare_owned_extrusion_profiles(files, document, backend, &request, &[1], Some(owner))?`.
pub fn prepare_owned_extrusion_profiles<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    backend: &dyn ExtrudeRegionAccess,
    input: &Extrude,
    additional: &[i64],
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
) -> Result<PreparedExtrusion, Error> {
    let args = ExtrudeArgs::from(input);
    prepare_owned_extrusion_args(files, document, backend, &args, additional, replay)
}

/// Resolve a full extended Extrude request (including Direction 2, flip-side, contour sets) (#4228).
pub fn prepare_owned_extrusion_args<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    backend: &dyn ExtrudeRegionAccess,
    input: &ExtrudeArgs,
    additional: &[i64],
    mut replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
) -> Result<PreparedExtrusion, Error> {
    let profile_datums = match replay.as_mut() {
        Some(owner) => current_profile_datums(files, document, input, &mut **owner)?,
        None => None,
    };
    let geom = face_geom::resolve_geom_targets(files, document, &mut replay, input)?;
    let target = boolean::operation(input)
        .map(|operation| {
            boolean::target(files, document, replay, operation, input).map(|key| (operation, key))
        })
        .transpose()?;
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    let session = files.workspace().session(document).map_err(api_error)?;
    let datums = profile_datums
        .as_ref()
        .map(|current| current.current(session))
        .transpose()
        .map_err(api_error)?;
    prepare_extrusion_for_target(
        Some(guid),
        session.snapshot(),
        backend,
        input,
        additional,
        target,
        datums,
        &geom,
    )
}

fn current_profile_datums<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    input: &ExtrudeArgs,
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
) -> Result<Option<CurrentPartDatums>, Error> {
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(api_error)?
        .snapshot();
    if !crate::requires_part_replay(snapshot) {
        return Ok(None);
    }
    let sketch = sketch_index(snapshot, input.sketch_index)?;
    if !snapshot
        .sketch_inspection_needs_work_geometry(sketch)
        .map_err(api_error)?
    {
        return Ok(None);
    }
    owner
        .current_part_datums(files, document)
        .map(Some)
        .map_err(Error)
}

/// Validated authored inputs shared by preview and commit.
pub struct PreparedExtrusion {
    name: String,
    definition: SketchPrismDefinition,
    owned_distance: Option<String>,
    owned_second_distance: Option<String>,
    owned_taper: Option<String>,
}
impl PreparedExtrusion {
    /// Create the feature on a caller-owned candidate; example: `prepared.create(candidate, ids)?`.
    pub fn create(
        self,
        candidate: &mut DocumentSnapshot,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error> {
        let mut definition = self.definition;
        let first = self
            .owned_distance
            .as_deref()
            .map(|source| insert_owned_scalar(candidate, ids, source, Dimension::Length))
            .transpose()?;
        let second = self
            .owned_second_distance
            .as_deref()
            .map(|source| insert_owned_scalar(candidate, ids, source, Dimension::Length))
            .transpose()?;
        let taper = self
            .owned_taper
            .as_deref()
            .map(|source| insert_owned_scalar(candidate, ids, source, Dimension::Angle))
            .transpose()?;
        let is_directional = matches!(
            definition.extent(),
            Some(SketchPrismExtent::Directional { .. })
        );
        if is_directional {
            if first.is_some() || second.is_some() {
                definition = definition
                    .with_directional_length_sources(
                        first.map(DatumLength::Parameter),
                        second.map(DatumLength::Parameter),
                    )
                    .map_err(api_error)?;
            }
        } else {
            if let Some(parameter) = first {
                definition = definition
                    .with_normal_source(DatumLength::Parameter(parameter))
                    .map_err(api_error)?;
            }
            if let Some(parameter) = second {
                definition = definition
                    .with_second_depth(DatumLength::Parameter(parameter))
                    .map_err(api_error)?;
            }
        }
        if let Some(parameter) = taper {
            definition = definition
                .with_taper(Some(DatumAngle::parameter(parameter)))
                .map_err(api_error)?;
        }
        let feature = candidate
            .create_sketch_prism(&self.name, definition, ids)
            .map_err(api_error)?;
        for (role, parameter) in [
            (DISTANCE_ROLE, first),
            (SECOND_DISTANCE_ROLE, second),
            (TAPER_ROLE, taper),
        ] {
            if let Some(parameter) = parameter {
                candidate
                    .work_geometry
                    .assign_scalar_owner(feature, role, parameter)
                    .map_err(api_error)?;
            }
        }
        Ok(feature)
    }
}

fn insert_owned_scalar(
    candidate: &mut DocumentSnapshot,
    ids: &mut RecipeReservations<'_>,
    source: &str,
    dimension: Dimension,
) -> Result<u64, Error> {
    let parameter = ids.allocate().map_err(api_error)?;
    candidate
        .parameters
        .insert_auto_model_scalar(parameter, source, dimension)
        .map_err(api_error)?;
    Ok(parameter)
}
/// Resolve a canonical Extrude request against current geometry; example: `prepare_extrusion(snapshot, backend, &input)?`.
pub fn prepare_extrusion(
    snapshot: &DocumentSnapshot,
    backend: &dyn ExtrudeRegionAccess,
    input: &Extrude,
) -> Result<PreparedExtrusion, Error> {
    let args = ExtrudeArgs::from(input);
    let geom = face_geom::ResolvedGeomTargets::default();
    prepare_extrusion_for_target(None, snapshot, backend, &args, &[], None, None, &geom)
}

#[allow(clippy::too_many_arguments)]
fn prepare_extrusion_for_target(
    guid: Option<DocumentGuid>,
    snapshot: &DocumentSnapshot,
    backend: &dyn ExtrudeRegionAccess,
    input: &ExtrudeArgs,
    additional: &[i64],
    target: Option<(PrismBoolean, Vec<u8>)>,
    datums: Option<&WorkGeometryEvaluation>,
    geom: &face_geom::ResolvedGeomTargets,
) -> Result<PreparedExtrusion, Error> {
    wire_args::require_supported(input)?;
    if let Some(operation) = boolean::operation(input).filter(|_| target.is_none()) {
        return Err(Error(format!(
            "extrude {operation}: expected a named target body"
        )));
    }
    let mut prepared = prepare_prism(guid, snapshot, backend, input, additional, datums, geom)?;
    if let Some((operation, key)) = target {
        prepared.definition = prepared
            .definition
            .with_boolean_target(operation, key)
            .map_err(api_error)?;
    }
    if input.flip_side_to_cut {
        prepared.definition = prepared
            .definition
            .with_flip_side_to_cut(true)
            .map_err(api_error)?;
    }
    Ok(prepared)
}

fn prepare_prism(
    guid: Option<DocumentGuid>,
    snapshot: &DocumentSnapshot,
    backend: &dyn ExtrudeRegionAccess,
    input: &ExtrudeArgs,
    additional: &[i64],
    datums: Option<&WorkGeometryEvaluation>,
    geom: &face_geom::ResolvedGeomTargets,
) -> Result<PreparedExtrusion, Error> {
    let parsed_extent = extent::reference_extent(guid, snapshot, input, geom)?;
    let sketch = sketch_index(snapshot, input.sketch_index)?;
    let indices = input.resolved_profile_indices(additional)?;
    let selections = backend
        .regions(snapshot, sketch, &indices, datums)
        .map_err(Error)?;
    if selections.len() != indices.len() {
        return Err(Error(format!(
            "extrude profiles: expected {} resolved regions, got {}",
            indices.len(),
            selections.len()
        )));
    }
    let mut selections = selections.into_iter();
    let primary = selections
        .next()
        .ok_or_else(|| Error("extrude: expected a primary region".into()))?;
    let mut prepared = match parsed_extent.extent {
        Some(SketchPrismExtent::DistanceFromPlane { from }) => {
            let mut prepared = prepare_distance_prism(snapshot, input, sketch, primary, false)?;
            prepared.definition = prepared
                .definition
                .with_start_plane(from)
                .map_err(api_error)?;
            prepared
        }
        Some(SketchPrismExtent::Directional { first, second }) => {
            let direction = if input.direction.trim().eq_ignore_ascii_case("negative") {
                SketchPrismDirection::Negative
            } else {
                SketchPrismDirection::Positive
            };
            let taper = (!input.taper.trim().is_empty())
                .then(|| crate::move_body::angle(snapshot, &input.taper, "Extrude Taper A"))
                .transpose()?;
            let owned_taper = taper
                .filter(|angle| angle.parameter_id().is_none())
                .map(|_| input.taper.trim().to_owned());
            let definition =
                SketchPrismDefinition::directional(sketch, primary, direction, first, second)
                    .and_then(|def| def.with_taper(taper))
                    .map_err(api_error)?;
            PreparedExtrusion {
                name: next_name(snapshot)?,
                definition,
                owned_distance: parsed_extent.owned_first_scalar,
                owned_second_distance: parsed_extent.owned_second_scalar,
                owned_taper,
            }
        }
        Some(extent) => {
            if !input.taper.trim().is_empty() {
                return Err(Error("Extrude Taper A requires a distance extent.".into()));
            }
            PreparedExtrusion {
                name: next_name(snapshot)?,
                definition: SketchPrismDefinition::between_planes(sketch, primary, extent)
                    .map_err(api_error)?,
                owned_distance: None,
                owned_second_distance: None,
                owned_taper: None,
            }
        }
        None => prepare_distance_prism(
            snapshot,
            input,
            sketch,
            primary,
            parsed_extent.force_symmetric,
        )?,
    };
    let extra_selections: Vec<_> = selections.collect();
    if !extra_selections.is_empty() {
        let outputs = (1..)
            .zip(extra_selections)
            .map(|(slot, selection)| SketchPrismOutput { slot, selection })
            .collect();
        prepared.definition = prepared
            .definition
            .with_additional_outputs(outputs)
            .map_err(api_error)?;
    }
    Ok(prepared)
}

fn prepare_distance_prism(
    snapshot: &DocumentSnapshot,
    input: &ExtrudeArgs,
    sketch: DocumentSketchId,
    selection: SketchPrismSelection,
    force_symmetric: bool,
) -> Result<PreparedExtrusion, Error> {
    let depth = distance(snapshot, &input.distance)?;
    let owned_distance =
        matches!(depth, DatumLength::Constant(_)).then(|| input.distance.trim().to_owned());
    let definition = SketchPrismDefinition::new(
        sketch,
        selection,
        [DatumLength::Constant(0.), DatumLength::Constant(0.), depth],
    )
    .map_err(api_error)?;
    let direction = if force_symmetric {
        SketchPrismDirection::Symmetric
    } else {
        match input.direction.trim().to_ascii_lowercase().as_str() {
            "negative" => SketchPrismDirection::Negative,
            "symmetric" => SketchPrismDirection::Symmetric,
            _ => SketchPrismDirection::Positive,
        }
    };
    let second = (!input.second_distance.is_empty())
        .then(|| extrusion_length(snapshot, &input.second_distance, "extrude Distance B"))
        .transpose()?;
    let owned_second_distance = matches!(second, Some(DatumLength::Constant(_)))
        .then(|| input.second_distance.trim().to_owned());
    let taper = (!input.taper.trim().is_empty())
        .then(|| crate::move_body::angle(snapshot, &input.taper, "Extrude Taper A"))
        .transpose()?;
    let owned_taper = taper
        .filter(|angle| angle.parameter_id().is_none())
        .map(|_| input.taper.trim().to_owned());
    let definition = match second {
        Some(depth) => definition.with_second_depth(depth),
        None => definition.with_direction(direction),
    }
    .and_then(|definition| definition.with_taper(taper))
    .map_err(api_error)?;
    let name = next_name(snapshot)?;
    Ok(PreparedExtrusion {
        name,
        definition,
        owned_distance,
        owned_second_distance,
        owned_taper,
    })
}

fn sketch_index(snapshot: &DocumentSnapshot, index: i64) -> Result<DocumentSketchId, Error> {
    usize::try_from(index)
        .ok()
        .and_then(|index| snapshot.sketches.sketches().get(index))
        .map(|sketch| sketch.id())
        .ok_or_else(|| {
            Error(format!(
                "sketch index {index}: expected an index in 0..{}",
                snapshot.sketches.sketches().len()
            ))
        })
}
fn next_name(snapshot: &DocumentSnapshot) -> Result<String, Error> {
    let features = snapshot.work_geometry.features();
    let limit = features
        .len()
        .checked_add(1)
        .ok_or_else(|| Error("feature count: expected room for another feature name".into()))?;
    for index in 1..=limit {
        let candidate = format!("Extrusion{index}");
        if features.iter().all(|feature| feature.name() != candidate) {
            return Ok(candidate);
        }
    }
    Err(Error(format!(
        "feature names through {limit}: expected an available extrusion name"
    )))
}
fn api_error(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}

#[cfg(test)]
#[path = "extrusion/validation_tests.rs"]
mod validation_tests;
