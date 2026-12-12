// SPDX-License-Identifier: GPL-2.0-only
//! Plane resolution, target body selection, and feature detail helpers for `symmetry.*`.

use super::collections::CollectionsStore;
use crate::reference_bytes::hex_encode;
use crate::{
    PartTopologyAccess, PartUpdateAccess,
    feature_lifecycle::surfacing_detail::{
        FeatureDetailContext, build_rich_detail, collect_outputs,
    },
};
use oblikovati_api::{
    Error,
    wire::{FeatureDetail, FeatureOutputs, SymmetryRealizeArgs, SymmetryState},
};
use oblikovati_model::{
    feature::{
        FeatureId,
        mirror::{MirrorOriginPlane, MirrorPlaneRef},
    },
    history::DocumentSnapshot,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub(super) const DEFAULT_WORK_PLANE: &str = "origin/plane/xz";
const DEFAULT_CONTINUITY: &str = "none";
const DEFAULT_STITCH_TOL_MM: f64 = 0.01;

pub(super) fn default_state() -> SymmetryState {
    SymmetryState {
        enabled: false,
        work_plane_ref: DEFAULT_WORK_PLANE.into(),
        target_body_keys: None,
        collection_id: String::new(),
        centerline_continuity: DEFAULT_CONTINUITY.into(),
        show_zebra: false,
    }
}

pub(super) fn normalize_plane_ref(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        DEFAULT_WORK_PLANE.to_string()
    } else {
        trimmed.to_string()
    }
}

pub(super) fn parse_continuity(raw: &str) -> Result<&'static str, Error> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "none" => Ok("none"),
        "g1" => Ok("g1"),
        "g2" => Ok("g2"),
        other => Err(Error(format!(
            "symmetry centerlineContinuity {other:?}: expected \"none\", \"g1\", or \"g2\""
        ))),
    }
}

pub(super) fn resolve_plane<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    doc_id: u64,
    plane_ref: &str,
) -> Result<([f64; 3], [f64; 3], MirrorPlaneRef), Error> {
    match plane_ref.to_ascii_lowercase().as_str() {
        "origin/plane/xz" | "xz" | "xz plane" => {
            return Ok((
                [0.0; 3],
                [0.0, 1.0, 0.0],
                MirrorPlaneRef::Origin(MirrorOriginPlane::Xz),
            ));
        }
        "origin/plane/yz" | "yz" | "yz plane" => {
            return Ok((
                [0.0; 3],
                [1.0, 0.0, 0.0],
                MirrorPlaneRef::Origin(MirrorOriginPlane::Yz),
            ));
        }
        "origin/plane/xy" | "xy" | "xy plane" => {
            return Ok((
                [0.0; 3],
                [0.0, 0.0, 1.0],
                MirrorPlaneRef::Origin(MirrorOriginPlane::Xy),
            ));
        }
        _ => {}
    }

    let snapshot = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let fid = find_work_plane_id(snapshot, plane_ref)?;
    let evaluated = if let Some(owner) = part_update.as_deref_mut() {
        owner.datum_evaluation(files, doc_id).map_err(Error)?
    } else if let Some(owner) = part_topology.as_deref_mut() {
        owner.datum_evaluation(files, doc_id).map_err(Error)?
    } else {
        return Err(Error(format!(
            "symmetry workPlaneRef {plane_ref:?}: expected a part replay owner to evaluate work plane"
        )));
    };
    let (_, plane) = evaluated
        .planes()
        .find(|(id, _)| *id == fid)
        .ok_or_else(|| {
            Error(format!(
                "symmetry workPlaneRef {plane_ref:?}: work plane not evaluated"
            ))
        })?;
    Ok((
        plane.recipe().origin,
        plane.normal(),
        MirrorPlaneRef::WorkPlane(fid),
    ))
}

fn find_work_plane_id(snapshot: &DocumentSnapshot, plane_ref: &str) -> Result<FeatureId, Error> {
    if let Some(rest) = plane_ref
        .strip_prefix("plane/")
        .or_else(|| plane_ref.strip_prefix("workplane/"))
        && let Ok(id) = rest.parse::<u64>()
    {
        let fid = FeatureId(id);
        let feat = snapshot.work_geometry.get(fid).map_err(|_| {
            Error(format!(
                "symmetry workPlaneRef {plane_ref:?}: work plane not found"
            ))
        })?;
        if feat.definition().kind() == "work-plane" {
            return Ok(fid);
        }
        return Err(Error(format!(
            "symmetry workPlaneRef {plane_ref:?}: feature {id} is not a work plane"
        )));
    }
    for feat in snapshot.work_geometry.features() {
        if feat.name() == plane_ref && feat.definition().kind() == "work-plane" {
            return Ok(feat.id());
        }
    }
    Err(Error(format!(
        "symmetry workPlaneRef {plane_ref:?}: expected an origin plane or existing work plane"
    )))
}

pub(super) fn require_part_owner<
    'a,
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    part_update: &'a mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &'a mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    doc_id: u64,
) -> Result<&'a mut dyn PartUpdateAccess<O, W, F>, Error> {
    match part_update.as_deref_mut() {
        Some(owner) => Ok(owner),
        None => part_topology
            .as_deref_mut()
            .map(|o| o as &mut dyn PartUpdateAccess<O, W, F>)
            .ok_or_else(|| {
                Error(format!(
                    "symmetry.realize document {doc_id}: expected an injected part replay owner"
                ))
            }),
    }
}

pub(super) fn commit_part_edit<
    R,
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    doc_id: u64,
    label: &str,
    edit: impl FnOnce(
        &mut DocumentSnapshot,
        &mut oblikovati_model::history::RecipeReservations<'_>,
    ) -> Result<R, Error>,
) -> Result<R, Error> {
    if let Some(owner) = part_topology.as_deref_mut() {
        let (res, _) =
            crate::checkpoint_replay::edit_with_owner(files, owner, doc_id, label, edit)?;
        Ok(res)
    } else {
        files
            .commands(doc_id)
            .map_err(|cause| Error(cause.to_string()))?
            .run(label, edit)
            .map_err(|cause| Error(cause.to_string()))
    }
}

pub(super) fn resolve_target_keys(
    args: &SymmetryRealizeArgs,
    active: &SymmetryState,
    collections: &CollectionsStore,
    doc_id: u64,
) -> Result<Vec<String>, Error> {
    if let Some(ref keys) = args.target_body_keys
        && !keys.is_empty()
    {
        return Ok(keys.clone());
    }
    if !args.collection_id.trim().is_empty() {
        return collections.body_keys_for_collection(doc_id, args.collection_id.trim());
    }
    if let Some(ref keys) = active.target_body_keys
        && !keys.is_empty()
    {
        return Ok(keys.clone());
    }
    if !active.collection_id.trim().is_empty() {
        return collections.body_keys_for_collection(doc_id, active.collection_id.trim());
    }
    Ok(Vec::new())
}

pub(super) struct MirrorTargets {
    pub(super) primary_key: Vec<u8>,
    pub(super) extra_surfaces: Vec<FeatureId>,
    pub(super) source_surfaces: Vec<Vec<u8>>,
}

fn resolve_doc_session<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    doc_id: u64,
) -> Result<
    (
        &oblikovati_session::DocumentSession<O>,
        oblikovati_model::identity::DocumentGuid,
    ),
    Error,
> {
    let workspace = files.workspace();
    let session = workspace
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?;
    let guid = workspace
        .identity(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .internal_name;
    Ok((session, guid))
}

pub(super) fn select_mirror_targets<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    owner: &mut dyn PartUpdateAccess<O, W, F>,
    doc_id: u64,
    requested_keys: &[String],
) -> Result<MirrorTargets, Error> {
    let (session, guid) = resolve_doc_session(files, doc_id)?;
    let evaluation = owner.current_part(files, doc_id).map_err(Error)?;
    let matched = collect_matching_bodies(session.history(), guid, evaluation, requested_keys)?;
    if matched.is_empty() {
        return Err(Error(
            "symmetry.realize: no matching bodies found in active part".into(),
        ));
    }
    Ok(partition_mirror_targets(matched))
}

fn collect_matching_bodies(
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: oblikovati_model::identity::DocumentGuid,
    evaluation: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    requested_keys: &[String],
) -> Result<Vec<(FeatureId, Vec<u8>, bool)>, Error> {
    let mut matched = Vec::new();
    for (fid, body) in evaluation.ordered_body_outputs() {
        let raw = body
            .body_reference_key(history, guid)
            .map_err(Error)?
            .to_vec();
        let hex = hex_encode(&raw);
        let include = requested_keys.is_empty()
            || requested_keys
                .iter()
                .any(|want| want.eq_ignore_ascii_case(&hex));
        if include {
            matched.push((fid, raw, body.is_surface()));
        }
    }
    Ok(matched)
}

fn partition_mirror_targets(matched: Vec<(FeatureId, Vec<u8>, bool)>) -> MirrorTargets {
    let primary_key = matched[0].1.clone();
    let mut extra_surfaces = Vec::new();
    let mut source_surfaces = Vec::new();
    for (idx, (fid, raw, is_surface)) in matched.into_iter().enumerate() {
        if !is_surface {
            continue;
        }
        source_surfaces.push(raw);
        if idx > 0 && !extra_surfaces.contains(&fid) {
            extra_surfaces.push(fid);
        }
    }
    MirrorTargets {
        primary_key,
        extra_surfaces,
        source_surfaces,
    }
}

pub(super) fn feature_body_raw_keys<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    owner: &mut dyn PartUpdateAccess<O, W, F>,
    doc_id: u64,
    feature_id: FeatureId,
) -> Result<Vec<Vec<u8>>, Error> {
    let (session, guid) = resolve_doc_session(files, doc_id)?;
    let evaluation = owner.current_part(files, doc_id).map_err(Error)?;
    let mut out = Vec::new();
    for (fid, body) in evaluation.ordered_body_outputs() {
        if fid == feature_id {
            out.push(
                body.body_reference_key(session.history(), guid)
                    .map_err(Error)?
                    .to_vec(),
            );
        }
    }
    Ok(out)
}

pub(super) fn resolve_stitch_tolerance_mm<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    doc_id: u64,
    raw: &str,
) -> Result<f64, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(DEFAULT_STITCH_TOL_MM);
    }
    let snapshot = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let q = snapshot
        .parameters
        .evaluate_expression(trimmed)
        .map_err(|cause| {
            Error(format!(
                "symmetry.realize stitchTolerance {trimmed:?}: {cause}"
            ))
        })?;
    let mm = q.value * 10.0;
    if !mm.is_finite() || mm <= 0.0 {
        return Err(Error(format!(
            "symmetry.realize stitchTolerance {trimmed:?}: expected a positive length"
        )));
    }
    Ok(mm)
}

pub(super) fn build_feature_detail<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    owner: &dyn PartUpdateAccess<O, W, F>,
    doc_id: u64,
    id: FeatureId,
) -> Result<FeatureDetail, Error> {
    let (session, guid) = resolve_doc_session(files, doc_id)?;
    let snapshot = session.snapshot();
    let index = snapshot
        .work_geometry
        .features()
        .iter()
        .position(|f| f.id() == id)
        .ok_or_else(|| Error(format!("feature {}: not found", id.0)))?;
    let feature = snapshot
        .work_geometry
        .get(id)
        .map_err(|cause| Error(cause.to_string()))?;
    let evaluation = owner.current_part(files, doc_id).ok();
    let ctx = FeatureDetailContext {
        snapshot,
        history: session.history(),
        guid,
        evaluation,
    };
    let scalars = crate::feature_lifecycle::feature_scalars(feature, snapshot)?;
    Ok(build_rich_detail(feature, index as i64, &[], &ctx, scalars))
}

pub(super) fn build_feature_outputs<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &FileWorkspace<O, W, F>,
    owner: &dyn PartUpdateAccess<O, W, F>,
    doc_id: u64,
    id: FeatureId,
) -> Result<FeatureOutputs, Error> {
    let (session, guid) = resolve_doc_session(files, doc_id)?;
    let evaluation = owner.current_part(files, doc_id).map_err(Error)?;
    Ok(collect_outputs(evaluation, id, session.history(), guid).unwrap_or_default())
}
