// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `assemblyFeatures.*` list and core creation methods.

use super::features_edit;
use super::state::{
    AssemblyRepsState, StoredAssemblyFeature, StoredScalar, read_reps_state, write_reps_state,
};
use crate::{
    assembly_api::{
        math::normalize_vec3,
        state::{active_assembly, read_state},
    },
    decode, encode,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::f64::consts::TAU;

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_FEATURES_LIST => list(files),
        METHOD_ASSEMBLY_FEATURES_ADD => add_box_cut(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT => add_proxy_cut(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE => add_hole(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE => add_extrude(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE => add_revolve(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP => add_sweep(files, decode(method, request)?),
        _ => features_edit::apply(files, method, request),
    }
}

fn list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_FEATURES_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let reps = read_reps_state(session.snapshot())?;
    let api = read_state(session.snapshot())?;
    encode(&features_result(&reps, api.end_of_features))
}

fn add_box_cut<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAssemblyFeatureArgs,
) -> Result<Vec<u8>, Error> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD)?;
    for axis in 0..3 {
        if args.tool_max[axis] <= args.tool_min[axis] {
            return Err(Error(format!(
                "{METHOD_ASSEMBLY_FEATURES_ADD}: toolMax[{axis}] ({}) must exceed toolMin[{axis}] ({})",
                args.tool_max[axis], args.tool_min[axis]
            )));
        }
    }
    commit_new_feature(
        files,
        METHOD_ASSEMBLY_FEATURES_ADD,
        "Add Assembly Feature",
        "AssemblyCut",
        "AssemblyCut",
        None,
        Vec::new(),
    )
}

fn add_proxy_cut<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddProxyCutFeatureArgs,
) -> Result<Vec<u8>, Error> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT)?;
    let owner = active_assembly(files, METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT)?;
    let stored = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Add Assembly Feature", |snapshot, _| {
            let rows = assembly_rows(snapshot, owner, METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT)?;
            if !rows.iter().any(|r| r.session_id == args.source) {
                return Err(Error(format!(
                    "{METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT}: no occurrence with id {} in the assembly",
                    args.source
                )));
            }
            let participants: Vec<u64> = rows
                .iter()
                .filter(|r| r.session_id != args.source)
                .map(|r| r.session_id)
                .collect();
            let mut state = read_reps_state(snapshot)?;
            let feat = push_feature(
                &mut state,
                "AssemblyProxyCut",
                "AssemblyProxyCut",
                participants,
                Vec::new(),
            );
            write_reps_state(snapshot, &state)?;
            Ok::<StoredAssemblyFeature, Error>(feat)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyFeatureResult {
        feature: stored.to_wire(),
    })
}

fn add_hole<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAssemblyHoleArgs,
) -> Result<Vec<u8>, Error> {
    normalize_vec3(args.axis, METHOD_ASSEMBLY_FEATURES_ADD_HOLE, "axis")?;
    if args.diameter <= 0.0 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_HOLE}: diameter {} must be positive",
            args.diameter
        )));
    }
    if args.depth <= 0.0 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_HOLE}: depth {} must be positive",
            args.depth
        )));
    }
    commit_new_feature(
        files,
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
        "Hole",
        "AssemblyHole",
        "Hole",
        None,
        Vec::new(),
    )
}

fn add_extrude<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAssemblyExtrudeArgs,
) -> Result<Vec<u8>, Error> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE)?;
    validate_sketch_profile(
        args.sketch_index,
        args.profile_index,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
    )?;
    if args.distance <= 0.0 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE}: distance {} must be positive",
            args.distance
        )));
    }
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Distance".into(),
        unit: "cm".into(),
        value: args.distance,
        integer: false,
    }];
    commit_new_feature(
        files,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        "Extrude",
        "AssemblyExtrude",
        "Extrude",
        None,
        scalars,
    )
}

fn add_revolve<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAssemblyRevolveArgs,
) -> Result<Vec<u8>, Error> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE)?;
    validate_sketch_profile(
        args.sketch_index,
        args.profile_index,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
    )?;
    normalize_vec3(args.axis, METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE, "axis")?;
    if args.angle <= 0.0 || args.angle > TAU + 1e-9 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE}: angle {} must be in (0, 2π]",
            args.angle
        )));
    }
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Angle".into(),
        unit: "rad".into(),
        value: args.angle,
        integer: false,
    }];
    commit_new_feature(
        files,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
        "Add Assembly Feature",
        "AssemblyRevolve",
        "Revolve",
        None,
        scalars,
    )
}

fn add_sweep<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAssemblySweepArgs,
) -> Result<Vec<u8>, Error> {
    validate_boolean_op(&args.operation, METHOD_ASSEMBLY_FEATURES_ADD_SWEEP)?;
    validate_sketch_profile(
        args.sketch_index,
        args.profile_index,
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
    )?;
    let path_len = args.path.as_ref().map_or(0, Vec::len);
    if path_len < 2 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_SWEEP}: path needs at least two points, got {path_len}"
        )));
    }
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Twist".into(),
        unit: "rad".into(),
        value: 0.0,
        integer: false,
    }];
    commit_new_feature(
        files,
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
        "Sweep",
        "AssemblySweep",
        "Sweep",
        None,
        scalars,
    )
}

pub(super) fn commit_new_feature<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    label: &str,
    kind: &str,
    prefix: &str,
    entity_refs: Option<&[(u64, String)]>,
    scalars: Vec<StoredScalar>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, method)?;
    let stored = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run(label, |snapshot, _| {
            let rows = assembly_rows(snapshot, owner, method)?;
            if let Some(refs) = entity_refs {
                for (occ_id, key) in refs {
                    if !rows.iter().any(|r| r.session_id == *occ_id) {
                        return Err(Error(format!(
                            "{method}: no occurrence with id {occ_id} in the assembly"
                        )));
                    }
                    if key.trim().is_empty() {
                        return Err(Error(format!(
                            "{method}: reference key on occurrence {occ_id} cannot be empty"
                        )));
                    }
                }
            }
            let participants: Vec<u64> = rows.iter().map(|r| r.session_id).collect();
            let mut state = read_reps_state(snapshot)?;
            let feat = push_feature(&mut state, kind, prefix, participants, scalars);
            write_reps_state(snapshot, &state)?;
            Ok::<StoredAssemblyFeature, Error>(feat)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyFeatureResult {
        feature: stored.to_wire(),
    })
}

fn push_feature(
    state: &mut AssemblyRepsState,
    kind: &str,
    prefix: &str,
    participants: Vec<u64>,
    scalars: Vec<StoredScalar>,
) -> StoredAssemblyFeature {
    let id = state.next_feature_id;
    state.next_feature_id = id.saturating_add(1);
    let count = state.features.iter().filter(|f| f.kind == kind).count() + 1;
    let feat = StoredAssemblyFeature {
        id,
        kind: kind.into(),
        name: format!("{prefix}:{count}"),
        suppressed: false,
        health: String::new(),
        participants,
        participant_paths: Vec::new(),
        scalars,
    };
    state.features.push(feat.clone());
    feat
}

pub(super) fn features_result(
    state: &AssemblyRepsState,
    end_of_features: i64,
) -> AssemblyFeaturesResult {
    AssemblyFeaturesResult {
        features: Some(
            state
                .features
                .iter()
                .map(StoredAssemblyFeature::to_wire)
                .collect(),
        ),
        end_of_features,
        rolled_back: end_of_features >= 0,
    }
}

fn validate_boolean_op(op: &str, method: &str) -> Result<(), Error> {
    match op.trim().to_ascii_lowercase().as_str() {
        "difference" | "union" | "intersect" => Ok(()),
        _ => Err(Error(format!(
            "{method}: unknown operation {op:?} (want difference/union/intersect)"
        ))),
    }
}

fn validate_sketch_profile(
    sketch_index: i64,
    profile_index: i64,
    method: &str,
) -> Result<(), Error> {
    if sketch_index < 0 {
        return Err(Error(format!(
            "{method}: sketchIndex {sketch_index} must be non-negative"
        )));
    }
    if profile_index < 0 {
        return Err(Error(format!(
            "{method}: profileIndex {profile_index} must be non-negative"
        )));
    }
    Ok(())
}

pub(super) fn assembly_rows<'a>(
    snapshot: &'a oblikovati_model::history::DocumentSnapshot,
    owner: u64,
    method: &str,
) -> Result<&'a [AssemblyOccurrenceRecipe], Error> {
    snapshot
        .assembly
        .as_deref()
        .ok_or_else(|| Error(format!("{method}: document {owner} is not an assembly")))
}
