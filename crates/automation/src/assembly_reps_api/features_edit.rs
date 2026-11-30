// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `assemblyFeatures.*` edge/face creation, scalar edit, participants, and suppression.

use super::features::{assembly_rows, commit_new_feature, features_result};
use super::state::{
    AssemblyRepsState, StoredAssemblyFeature, StoredScalar, read_reps_state, write_reps_state,
};
use crate::{
    assembly_api::state::{active_assembly, read_state},
    decode, encode,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::f64::consts::TAU;

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER => add_chamfer(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET => add_fillet(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE => add_move_face(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_EDIT => edit_feature(files, decode(method, request)?),
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS => {
            set_participants(files, decode(method, request)?)
        }
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS => {
            set_participant_paths(files, decode(method, request)?)
        }
        METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED => set_suppressed(files, decode(method, request)?),
        _ => Err(Error(format!(
            "unsupported assembly feature method {method:?}"
        ))),
    }
}

fn add_chamfer<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAssemblyChamferArgs,
) -> Result<Vec<u8>, Error> {
    if args.distance <= 0.0 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER}: distance {} must be positive",
            args.distance
        )));
    }
    let edges = args.edges.unwrap_or_default();
    if edges.is_empty() {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER}: no edges given"
        )));
    }
    let edge_refs: Vec<(u64, String)> = edges.into_iter().map(|r| (r.occurrence, r.edge)).collect();
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Distance".into(),
        unit: "cm".into(),
        value: args.distance,
        integer: false,
    }];
    commit_new_feature(
        files,
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        "Chamfer",
        "AssemblyChamfer",
        "Chamfer",
        Some(&edge_refs),
        scalars,
    )
}

fn add_fillet<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAssemblyFilletArgs,
) -> Result<Vec<u8>, Error> {
    if args.radius <= 0.0 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_FILLET}: radius {} must be positive",
            args.radius
        )));
    }
    let edges = args.edges.unwrap_or_default();
    if edges.is_empty() {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_FILLET}: no edges given"
        )));
    }
    let edge_refs: Vec<(u64, String)> = edges.into_iter().map(|r| (r.occurrence, r.edge)).collect();
    let scalars = vec![StoredScalar {
        index: 0,
        label: "Radius".into(),
        unit: "cm".into(),
        value: args.radius,
        integer: false,
    }];
    commit_new_feature(
        files,
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
        "Fillet",
        "AssemblyFillet",
        "Fillet",
        Some(&edge_refs),
        scalars,
    )
}

fn add_move_face<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddAssemblyMoveFaceArgs,
) -> Result<Vec<u8>, Error> {
    let faces = args.faces.unwrap_or_default();
    if faces.is_empty() {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE}: no faces given"
        )));
    }
    let face_refs: Vec<(u64, String)> = faces.into_iter().map(|r| (r.occurrence, r.face)).collect();
    let scalars = vec![
        StoredScalar {
            index: 0,
            label: "DX".into(),
            unit: "cm".into(),
            value: args.translation[0],
            integer: false,
        },
        StoredScalar {
            index: 1,
            label: "DY".into(),
            unit: "cm".into(),
            value: args.translation[1],
            integer: false,
        },
        StoredScalar {
            index: 2,
            label: "DZ".into(),
            unit: "cm".into(),
            value: args.translation[2],
            integer: false,
        },
    ];
    commit_new_feature(
        files,
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
        "Move Face",
        "AssemblyMoveFace",
        "MoveFace",
        Some(&face_refs),
        scalars,
    )
}

fn edit_feature<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: EditAssemblyFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_FEATURES_EDIT)?;
    let edits = args.scalars.unwrap_or_default();
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Assembly Feature", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let feat = state
                .features
                .iter_mut()
                .find(|f| f.id == args.id)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_EDIT}: no assembly feature with id {}",
                        args.id
                    ))
                })?;
            if feat.scalars.is_empty() {
                return Err(Error(format!(
                    "{METHOD_ASSEMBLY_FEATURES_EDIT}: feature {} ({}) has no editable scalars",
                    feat.id, feat.kind
                )));
            }
            let mut planned: Vec<(usize, f64)> = Vec::with_capacity(edits.len());
            for edit in &edits {
                let pos = feat
                    .scalars
                    .iter()
                    .position(|s| s.index == edit.index)
                    .ok_or_else(|| {
                        Error(format!(
                            "{METHOD_ASSEMBLY_FEATURES_EDIT}: scalar index {} out of range",
                            edit.index
                        ))
                    })?;
                let parsed: f64 = edit.value.trim().parse().map_err(|_| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_EDIT}: invalid scalar value {:?}",
                        edit.value
                    ))
                })?;
                if !parsed.is_finite() {
                    return Err(Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_EDIT}: scalar value must be finite"
                    )));
                }
                let label = feat.scalars[pos].label.as_str();
                if (label == "Distance" || label == "Radius") && parsed <= 0.0 {
                    return Err(Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_EDIT}: {label} {parsed} must be positive"
                    )));
                }
                if label == "Angle" && (parsed <= 0.0 || parsed > TAU + 1e-9) {
                    return Err(Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_EDIT}: Angle {parsed} must be in (0, 2π]"
                    )));
                }
                planned.push((pos, parsed));
            }
            for (pos, val) in planned {
                feat.scalars[pos].value = val;
            }
            let out = feat.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredAssemblyFeature, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyFeatureResult {
        feature: updated.to_wire(),
    })
}

fn set_participants<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetAssemblyParticipantsArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS)?;
    let ids = args.participants.unwrap_or_default();
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Participants", |snapshot, _| {
            let rows = assembly_rows(snapshot, owner, METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS)?;
            for &occ_id in &ids {
                if !rows.iter().any(|r| r.session_id == occ_id) {
                    return Err(Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS}: no occurrence with id {occ_id} in the assembly"
                    )));
                }
            }
            let mut state = read_reps_state(snapshot)?;
            let feat = state
                .features
                .iter_mut()
                .find(|f| f.id == args.id)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS}: no assembly feature with id {}",
                        args.id
                    ))
                })?;
            feat.participants = ids;
            let out = feat.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredAssemblyFeature, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyFeatureResult {
        feature: updated.to_wire(),
    })
}

fn set_participant_paths<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetAssemblyParticipantPathsArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS)?;
    let raw_paths: Vec<Vec<String>> = args
        .paths
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .collect();
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Participants", |snapshot, _| {
            let rows = assembly_rows(
                snapshot,
                owner,
                METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
            )?;
            for path in &raw_paths {
                let first = path.first().map(String::as_str).unwrap_or("");
                if first.is_empty() || !rows.iter().any(|r| r.name == first) {
                    return Err(Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS}: path {path:?} resolves to no occurrence in the assembly"
                    )));
                }
            }
            let mut state = read_reps_state(snapshot)?;
            let feat = state
                .features
                .iter_mut()
                .find(|f| f.id == args.id)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS}: no assembly feature with id {}",
                        args.id
                    ))
                })?;
            feat.participant_paths = raw_paths;
            let out = feat.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredAssemblyFeature, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&AssemblyFeatureResult {
        feature: updated.to_wire(),
    })
}

fn set_suppressed<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetAssemblyFeaturesSuppressedArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED)?;
    let ids = args.i_ds.unwrap_or_default();
    let (reps, eof) = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Suppress Assembly Feature", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            for feat in &mut state.features {
                if ids.contains(&feat.id) {
                    feat.suppressed = args.suppressed;
                }
            }
            let api = read_state(snapshot)?;
            write_reps_state(snapshot, &state)?;
            Ok::<(AssemblyRepsState, i64), Error>((state, api.end_of_features))
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&features_result(&reps, eof))
}
