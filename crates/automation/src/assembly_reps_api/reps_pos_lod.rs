// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `positionalReps.*` (6) and `lodReps.*` (5).

use super::reps::{alloc_rep_id, asm_rows, find_occ_name, rep_name};
use super::state::{StoredLod, StoredPositional, read_reps_state, write_reps_state};
use crate::{
    assembly_api::state::{active_assembly, read_state, write_state},
    decode, encode,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_POSITIONAL_REPS_CAPTURE => pos_capture(files, decode(method, request)?),
        METHOD_POSITIONAL_REPS_ACTIVATE => pos_activate(files, decode(method, request)?),
        METHOD_POSITIONAL_REPS_LIST => pos_list(files),
        METHOD_POSITIONAL_REPS_DELETE => pos_delete(files, decode(method, request)?),
        METHOD_POSITIONAL_REPS_SET_OVERRIDE => pos_set_override(files, decode(method, request)?),
        METHOD_POSITIONAL_REPS_SET_FLEXIBLE => pos_set_flexible(files, decode(method, request)?),
        METHOD_LOD_REPS_CAPTURE => lod_capture(files, decode(method, request)?),
        METHOD_LOD_REPS_ACTIVATE => lod_activate(files, decode(method, request)?),
        METHOD_LOD_REPS_LIST => lod_list(files),
        METHOD_LOD_REPS_DELETE => lod_delete(files, decode(method, request)?),
        METHOD_LOD_REPS_SET_SUPPRESSED => lod_set_suppressed(files, decode(method, request)?),
        _ => Err(Error(format!(
            "unsupported representation method {method:?}"
        ))),
    }
}

fn pos_capture<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: CaptureRepArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_POSITIONAL_REPS_CAPTURE)?;
    let created = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Capture Positional Rep", |snapshot, _| {
            let api = read_state(snapshot)?;
            let constraint_values: BTreeMap<u64, f64> =
                api.constraints.iter().map(|c| (c.id, c.value)).collect();
            let mut state = read_reps_state(snapshot)?;
            let id = alloc_rep_id(&mut state.next_rep_id);
            let name = rep_name(&args.name, "Position", state.positionals.len() + 1);
            let rep = StoredPositional {
                id,
                name,
                active: false,
                constraint_values,
                joint_values: BTreeMap::new(),
                flexible: BTreeMap::new(),
            };
            state.positionals.push(rep.clone());
            write_reps_state(snapshot, &state)?;
            Ok::<StoredPositional, Error>(rep)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&PositionalResult {
        representation: positional_info(&created),
    })
}

fn pos_activate<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: RepRef,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_POSITIONAL_REPS_ACTIVATE)?;
    let activated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Activate Positional Rep", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let found = state
                .positionals
                .iter()
                .find(|p| p.id == args.id)
                .cloned()
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_POSITIONAL_REPS_ACTIVATE}: no positional representation with id {}",
                        args.id
                    ))
                })?;
            let mut api = read_state(snapshot)?;
            for c in &mut api.constraints {
                if let Some(&val) = found.constraint_values.get(&c.id) {
                    c.value = val;
                }
            }
            for j in &mut api.joints {
                if let Some(&val) = found.joint_values.get(&j.id) {
                    if j.kind == "slider" {
                        j.linear_position = val;
                    } else {
                        j.angular_position = val;
                    }
                }
            }
            write_state(snapshot, &api)?;
            if let Some(rows) = snapshot.assembly.as_mut() {
                for row in rows.iter_mut() {
                    if let Some(&flex) = found.flexible.get(&row.name) {
                        row.flexible = flex;
                    }
                }
            }
            let mut out = None;
            for p in &mut state.positionals {
                p.active = p.id == args.id;
                if p.active {
                    out = Some(p.clone());
                }
            }
            write_reps_state(snapshot, &state)?;
            out.ok_or_else(|| Error(format!("no positional representation with id {}", args.id)))
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&PositionalResult {
        representation: positional_info(&activated),
    })
}

fn pos_list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_POSITIONAL_REPS_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_reps_state(session.snapshot())?;
    encode(&PositionalsResult {
        representations: Some(state.positionals.iter().map(positional_info).collect()),
    })
}

fn pos_delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: RepRef,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_POSITIONAL_REPS_DELETE)?;
    let remaining = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete Positional Rep", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            state.positionals.retain(|p| p.id != args.id);
            let out = state.positionals.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<Vec<StoredPositional>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&PositionalsResult {
        representations: Some(remaining.iter().map(positional_info).collect()),
    })
}

fn pos_set_override<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetPositionalOverrideArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_POSITIONAL_REPS_SET_OVERRIDE)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Positional Rep", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let rep = state
                .positionals
                .iter_mut()
                .find(|p| p.id == args.rep)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_POSITIONAL_REPS_SET_OVERRIDE}: no positional representation with id {}",
                        args.rep
                    ))
                })?;
            if args.is_joint {
                rep.joint_values.insert(args.relationship, args.value);
            } else {
                rep.constraint_values.insert(args.relationship, args.value);
            }
            let out = rep.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredPositional, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&PositionalResult {
        representation: positional_info(&updated),
    })
}

fn pos_set_flexible<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetFlexibleArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_POSITIONAL_REPS_SET_FLEXIBLE)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Positional Rep", |snapshot, _| {
            let occ_name = find_occ_name(
                snapshot,
                owner,
                args.occurrence,
                METHOD_POSITIONAL_REPS_SET_FLEXIBLE,
            )?;
            let mut state = read_reps_state(snapshot)?;
            let rep = state
                .positionals
                .iter_mut()
                .find(|p| p.id == args.rep)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_POSITIONAL_REPS_SET_FLEXIBLE}: no positional representation with id {}",
                        args.rep
                    ))
                })?;
            rep.flexible.insert(occ_name, args.flexible);
            let out = rep.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredPositional, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&PositionalResult {
        representation: positional_info(&updated),
    })
}

fn lod_capture<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: CaptureRepArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_LOD_REPS_CAPTURE)?;
    let created = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Capture LOD Rep", |snapshot, _| {
            let rows = asm_rows(snapshot, owner, METHOD_LOD_REPS_CAPTURE)?;
            let suppressed: BTreeSet<String> = rows
                .iter()
                .filter(|r| r.suppressed)
                .map(|r| r.name.clone())
                .collect();
            let mut state = read_reps_state(snapshot)?;
            let id = alloc_rep_id(&mut state.next_rep_id);
            let name = rep_name(&args.name, "LevelOfDetail", state.lods.len() + 1);
            let rep = StoredLod {
                id,
                name,
                active: false,
                suppressed,
            };
            state.lods.push(rep.clone());
            write_reps_state(snapshot, &state)?;
            Ok::<StoredLod, Error>(rep)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&LODResult {
        representation: lod_info(&created),
    })
}

fn lod_activate<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: RepRef,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_LOD_REPS_ACTIVATE)?;
    let activated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Activate LOD Rep", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let suppressed = state
                .lods
                .iter()
                .find(|l| l.id == args.id)
                .map(|l| l.suppressed.clone())
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_LOD_REPS_ACTIVATE}: no level-of-detail representation with id {}",
                        args.id
                    ))
                })?;
            if let Some(rows) = snapshot.assembly.as_mut() {
                for row in rows.iter_mut() {
                    row.suppressed = suppressed.contains(&row.name);
                }
            }
            let mut out = None;
            for l in &mut state.lods {
                l.active = l.id == args.id;
                if l.active {
                    out = Some(l.clone());
                }
            }
            write_reps_state(snapshot, &state)?;
            out.ok_or_else(|| {
                Error(format!(
                    "no level-of-detail representation with id {}",
                    args.id
                ))
            })
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&LODResult {
        representation: lod_info(&activated),
    })
}

fn lod_list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_LOD_REPS_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_reps_state(session.snapshot())?;
    encode(&LODsResult {
        representations: Some(state.lods.iter().map(lod_info).collect()),
    })
}

fn lod_delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: RepRef,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_LOD_REPS_DELETE)?;
    let remaining = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete LOD Rep", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            state.lods.retain(|l| l.id != args.id);
            let out = state.lods.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<Vec<StoredLod>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&LODsResult {
        representations: Some(remaining.iter().map(lod_info).collect()),
    })
}

fn lod_set_suppressed<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetSuppressedArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_LOD_REPS_SET_SUPPRESSED)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit LOD Rep", |snapshot, _| {
            let occ_name = find_occ_name(
                snapshot,
                owner,
                args.occurrence,
                METHOD_LOD_REPS_SET_SUPPRESSED,
            )?;
            let mut state = read_reps_state(snapshot)?;
            let rep = state
                .lods
                .iter_mut()
                .find(|l| l.id == args.rep)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_LOD_REPS_SET_SUPPRESSED}: no level-of-detail representation with id {}",
                        args.rep
                    ))
                })?;
            if args.suppressed {
                rep.suppressed.insert(occ_name);
            } else {
                rep.suppressed.remove(&occ_name);
            }
            let out = rep.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredLod, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&LODResult {
        representation: lod_info(&updated),
    })
}

fn positional_info(p: &StoredPositional) -> PositionalInfo {
    PositionalInfo {
        representation_info: RepresentationInfo {
            id: p.id,
            name: p.name.clone(),
            kind: "positional".into(),
            active: p.active,
        },
        override_count: (p.constraint_values.len() + p.joint_values.len()) as i64,
    }
}

fn lod_info(l: &StoredLod) -> LODInfo {
    LODInfo {
        representation_info: RepresentationInfo {
            id: l.id,
            name: l.name.clone(),
            kind: "levelOfDetail".into(),
            active: l.active,
        },
        suppressed_count: l.suppressed.len() as i64,
    }
}
