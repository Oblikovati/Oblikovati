// SPDX-License-Identifier: GPL-2.0-only
//! Validate a private part-feature candidate before committing its transaction (#4093, #4097).
use oblikovati_api::{Error, wire::AddFeatureArgs};
use oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismResolutionPolicy, certified_sketch_regions_with_datums,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        sketch_prism::{PrismBoolean, SketchPrismSelection},
        work_geometry::WorkGeometryEvaluation,
    },
    history::{DocumentEditHistory, DocumentSnapshot, RecipeReservations, SnapshotReplay},
    identity::DocumentGuid,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::de::DeserializeOwned;

fn api_error(error: impl std::fmt::Display) -> Error {
    Error(error.to_string())
}

pub(crate) fn decode_feature_args<T: DeserializeOwned>(
    request: AddFeatureArgs,
    label: &str,
    type_name: &str,
) -> Result<T, Error> {
    serde_json::from_value::<T>(request.args.0.unwrap_or_default()).map_err(|cause| {
        Error(format!(
            "{label} arguments: expected the canonical {type_name} object: {cause}"
        ))
    })
}

pub(crate) type CertifiedPartBase<'a, O, W, F> = (
    u64,
    &'a mut dyn crate::PartUpdateAccess<O, W, F>,
    PrismResolutionPolicy,
    DocumentGuid,
);

pub(crate) type CertifiedPartContext<'a, O, W, F> = (
    u64,
    &'a mut dyn crate::PartUpdateAccess<O, W, F>,
    PrismResolutionPolicy,
    WorkGeometryEvaluation,
    DocumentGuid,
);

pub(crate) fn prepare_certified_part_base<
    'a,
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&'a mut dyn crate::PartUpdateAccess<O, W, F>>,
    label: &str,
) -> Result<CertifiedPartBase<'a, O, W, F>, Error> {
    let document = crate::part_owner::active_part(files)?;
    let owner =
        replay.ok_or_else(|| Error(format!("{label}: expected a certified part replay owner")))?;
    let policy = owner
        .resolution_policy()
        .ok_or_else(|| Error(format!("{label}: expected a certified resolution policy")))?;
    owner.ensure_part(files, document).map_err(Error)?;
    let guid = files
        .workspace()
        .identity(document)
        .map_err(api_error)?
        .internal_name;
    Ok((document, owner, policy, guid))
}

pub(crate) fn prepare_certified_part<
    'a,
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&'a mut dyn crate::PartUpdateAccess<O, W, F>>,
    label: &str,
) -> Result<CertifiedPartContext<'a, O, W, F>, Error> {
    let (document, owner, policy, guid) = prepare_certified_part_base(files, replay, label)?;
    let datums = owner.datum_evaluation(files, document).map_err(Error)?;
    Ok((document, owner, policy, datums, guid))
}

pub(crate) struct BooleanProfileRequest<'a> {
    pub(crate) document: u64,
    pub(crate) datums: &'a WorkGeometryEvaluation,
    pub(crate) policy: PrismResolutionPolicy,
    pub(crate) operation: &'a str,
    pub(crate) sketch_index: i64,
    pub(crate) profile_index: i64,
    pub(crate) label: &'a str,
}

pub(crate) struct ResolvedBooleanProfile {
    pub(crate) target: Option<(PrismBoolean, Vec<u8>)>,
    pub(crate) sketch: DocumentSketchId,
    pub(crate) selection: SketchPrismSelection,
}

pub(crate) fn resolve_boolean_and_profile<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    request: &BooleanProfileRequest<'_>,
) -> Result<ResolvedBooleanProfile, Error> {
    let target = resolve_boolean_target(files, owner, request)?;
    let snapshot = files
        .workspace()
        .session(request.document)
        .map_err(api_error)?
        .snapshot();
    let (sketch, selection) = resolve_sketch_profile(
        snapshot,
        request.datums,
        request.policy,
        request.sketch_index,
        request.profile_index,
        request.label,
    )?;
    Ok(ResolvedBooleanProfile {
        target,
        sketch,
        selection,
    })
}

fn resolve_boolean_target<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    request: &BooleanProfileRequest<'_>,
) -> Result<Option<(PrismBoolean, Vec<u8>)>, Error> {
    parse_prism_boolean(request.operation, request.label)?
        .map(|op| {
            crate::sweep::sweep_boolean_target(files, owner, request.document, None)
                .map(|key| (op, key))
        })
        .transpose()
}

pub(crate) fn resolve_sketch_by_index(
    snapshot: &DocumentSnapshot,
    sketch_index: i64,
    label: &str,
) -> Result<DocumentSketchId, Error> {
    usize::try_from(sketch_index)
        .ok()
        .and_then(|index| snapshot.sketches.sketches().get(index))
        .map(|sketch| sketch.id())
        .ok_or_else(|| Error(format!("{label} sketch index {sketch_index}: out of range")))
}

pub(crate) fn resolve_sketch_profile(
    snapshot: &DocumentSnapshot,
    datums: &WorkGeometryEvaluation,
    policy: PrismResolutionPolicy,
    sketch_index: i64,
    profile_index: i64,
    label: &str,
) -> Result<(DocumentSketchId, SketchPrismSelection), Error> {
    let sketch = resolve_sketch_by_index(snapshot, sketch_index, label)?;
    let regions = certified_sketch_regions_with_datums(snapshot, sketch, policy, datums)
        .map_err(api_error)?;
    let profile = usize::try_from(profile_index)
        .ok()
        .and_then(|index| regions.get(index))
        .ok_or_else(|| {
            Error(format!(
                "{label} profile index {profile_index}: expected one of {} closed regions",
                regions.len()
            ))
        })?;
    Ok((sketch, profile.selection()))
}

pub(crate) fn parse_prism_boolean(
    operation: &str,
    label: &str,
) -> Result<Option<PrismBoolean>, Error> {
    match operation.trim() {
        "" | "new" => Ok(None),
        "join" => Ok(Some(PrismBoolean::Join)),
        "cut" => Ok(Some(PrismBoolean::Cut)),
        "intersect" => Ok(Some(PrismBoolean::Intersect)),
        other => Err(Error(format!(
            "{label} operation {other:?}: expected new, join, cut, or intersect"
        ))),
    }
}

pub(crate) fn commit_blend_feature<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    owner: &mut dyn crate::PartUpdateAccess<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    policy: PrismResolutionPolicy,
    label: &str,
    create_fn: impl FnOnce(
        &mut DocumentSnapshot,
        &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, Error>,
) -> Result<Vec<u8>, Error> {
    let prefix = owner.candidate_prefix(files, document).map_err(Error)?;
    let ((reply, candidate), transition) =
        create(files, document, guid, policy, prefix, label, create_fn)?;
    crate::fillet::publish_blend_candidate(files, Some(owner), document, candidate, &transition)?;
    Ok(reply)
}

pub(crate) fn create<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    document: u64,
    guid: DocumentGuid,
    policy: PrismResolutionPolicy,
    prefix: crate::CertifiedPartPrefix,
    label: &str,
    create: impl FnOnce(&mut DocumentSnapshot, &mut RecipeReservations<'_>) -> Result<FeatureId, Error>,
) -> Result<crate::fillet::BlendTransaction, Error> {
    if prefix.replay.policy() != Some(policy) || !prefix.replay.owns_identity(guid) {
        return Err(Error(format!(
            "{label} document {document}: expected a current prefix with the same identity and resolution"
        )));
    }
    files.commands(document).map_err(api_error)?.run_private_candidate(
        &format!("Create {label}"),
        create,
        |candidate, feature, history| {
            let (bodies, captured) = validate_candidate(&prefix, history, candidate, feature, guid, policy, label)?;
            let authored = candidate.work_geometry.get(feature).map_err(api_error)?;
            let reply = crate::encode(&serde_json::json!({"id": feature.0, "name": authored.name(), "kind": authored.definition().kind(), "suppressed": candidate.feature_suppressed(feature).map_err(api_error)?, "health": "", "feature": authored.name(), "bodies": bodies, "healthy": true}))?;
            Ok((reply, captured))
        },
    ).map_err(api_error)
}
fn validate_candidate(
    prefix: &crate::CertifiedPartPrefix,
    history: &DocumentEditHistory,
    candidate: &DocumentSnapshot,
    feature: FeatureId,
    guid: DocumentGuid,
    policy: PrismResolutionPolicy,
    label: &str,
) -> Result<(usize, Option<crate::CertifiedPartCandidate>), Error> {
    if let Some((count, candidate)) = prefix.replay.prepare(history, candidate, feature)? {
        return Ok((
            count,
            Some(crate::CertifiedPartCandidate { policy, candidate }),
        ));
    }
    let replay = SnapshotReplay::new(candidate).map_err(api_error)?;
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(replay.history(), guid, policy);
    let result = evaluator
        .evaluate_private_candidate(replay.history().snapshot())
        .map_err(api_error)?;
    if result.body_from_source(feature).is_err() {
        return Err(Error(format!(
            "{label} {feature:?}, health {:?}: expected a valid named body",
            result.health()
        )));
    }
    Ok((result.ordered_bodies().count(), None))
}
