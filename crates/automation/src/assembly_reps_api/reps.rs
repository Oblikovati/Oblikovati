// SPDX-License-Identifier: GPL-2.0-only
//! Handlers for `designReps.*` (7) and shared representation helpers.

use super::reps_pos_lod;
use super::state::{StoredDesignView, read_reps_state, write_reps_state};
use crate::{assembly_api::state::active_assembly, decode, encode};
use oblikovati_api::{Error, wire::*};
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_DESIGN_REPS_CAPTURE => design_capture(files, decode(method, request)?),
        METHOD_DESIGN_REPS_ACTIVATE => design_activate(files, decode(method, request)?),
        METHOD_DESIGN_REPS_LIST => design_list(files),
        METHOD_DESIGN_REPS_DELETE => design_delete(files, decode(method, request)?),
        METHOD_DESIGN_REPS_SET_VISIBILITY => design_set_visibility(files, decode(method, request)?),
        METHOD_DESIGN_REPS_SET_APPEARANCE => design_set_appearance(files, decode(method, request)?),
        METHOD_DESIGN_REPS_ADD_SECTION => design_add_section(files, decode(method, request)?),
        _ => reps_pos_lod::apply(files, method, request),
    }
}

fn design_capture<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: CaptureRepArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DESIGN_REPS_CAPTURE)?;
    let created = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Capture Design View", |snapshot, _| {
            let rows = asm_rows(snapshot, owner, METHOD_DESIGN_REPS_CAPTURE)?;
            let hidden: BTreeSet<String> = rows
                .iter()
                .filter(|r| r.hidden)
                .map(|r| r.name.clone())
                .collect();
            let mut state = read_reps_state(snapshot)?;
            let id = alloc_rep_id(&mut state.next_rep_id);
            let name = rep_name(&args.name, "DesignView", state.design_views.len() + 1);
            let rep = StoredDesignView {
                id,
                name,
                active: false,
                hidden,
                appearance: BTreeMap::new(),
                sections: Vec::new(),
            };
            state.design_views.push(rep.clone());
            write_reps_state(snapshot, &state)?;
            Ok::<StoredDesignView, Error>(rep)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DesignViewResult {
        representation: design_info(&created),
    })
}

fn design_activate<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: RepRef,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DESIGN_REPS_ACTIVATE)?;
    let activated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Activate Design View", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let hidden = state
                .design_views
                .iter()
                .find(|d| d.id == args.id)
                .map(|d| d.hidden.clone())
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_DESIGN_REPS_ACTIVATE}: no design-view representation with id {}",
                        args.id
                    ))
                })?;
            if let Some(rows) = snapshot.assembly.as_mut() {
                for row in rows.iter_mut() {
                    row.hidden = hidden.contains(&row.name);
                }
            }
            let mut out = None;
            for d in &mut state.design_views {
                d.active = d.id == args.id;
                if d.active {
                    out = Some(d.clone());
                }
            }
            write_reps_state(snapshot, &state)?;
            out.ok_or_else(|| Error(format!("no design-view representation with id {}", args.id)))
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DesignViewResult {
        representation: design_info(&activated),
    })
}

fn design_list<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DESIGN_REPS_LIST)?;
    let session = files
        .workspace()
        .session(owner)
        .map_err(|cause| Error(cause.to_string()))?;
    let state = read_reps_state(session.snapshot())?;
    encode(&DesignViewsResult {
        representations: Some(state.design_views.iter().map(design_info).collect()),
    })
}

fn design_delete<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: RepRef,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DESIGN_REPS_DELETE)?;
    let remaining = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Delete Design View", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            state.design_views.retain(|d| d.id != args.id);
            let out = state.design_views.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<Vec<StoredDesignView>, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DesignViewsResult {
        representations: Some(remaining.iter().map(design_info).collect()),
    })
}

fn design_set_visibility<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetVisibilityArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DESIGN_REPS_SET_VISIBILITY)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Design View", |snapshot, _| {
            let occ_name = find_occ_name(
                snapshot,
                owner,
                args.occurrence,
                METHOD_DESIGN_REPS_SET_VISIBILITY,
            )?;
            let mut state = read_reps_state(snapshot)?;
            let rep = state
                .design_views
                .iter_mut()
                .find(|d| d.id == args.rep)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_DESIGN_REPS_SET_VISIBILITY}: no design-view representation with id {}",
                        args.rep
                    ))
                })?;
            if args.visible {
                rep.hidden.remove(&occ_name);
            } else {
                rep.hidden.insert(occ_name);
            }
            let out = rep.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredDesignView, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DesignViewResult {
        representation: design_info(&updated),
    })
}

fn design_set_appearance<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetAppearanceArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DESIGN_REPS_SET_APPEARANCE)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit Design View", |snapshot, _| {
            let occ_name = find_occ_name(
                snapshot,
                owner,
                args.occurrence,
                METHOD_DESIGN_REPS_SET_APPEARANCE,
            )?;
            let mut state = read_reps_state(snapshot)?;
            let rep = state
                .design_views
                .iter_mut()
                .find(|d| d.id == args.rep)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_DESIGN_REPS_SET_APPEARANCE}: no design-view representation with id {}",
                        args.rep
                    ))
                })?;
            if args.appearance_id.is_empty() {
                rep.appearance.remove(&occ_name);
            } else {
                rep.appearance.insert(occ_name, args.appearance_id);
            }
            let out = rep.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredDesignView, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DesignViewResult {
        representation: design_info(&updated),
    })
}

fn design_add_section<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: AddSectionArgs,
) -> Result<Vec<u8>, Error> {
    let owner = active_assembly(files, METHOD_DESIGN_REPS_ADD_SECTION)?;
    let updated = files
        .commands(owner)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Add Section View", |snapshot, _| {
            let mut state = read_reps_state(snapshot)?;
            let rep = state
                .design_views
                .iter_mut()
                .find(|d| d.id == args.rep)
                .ok_or_else(|| {
                    Error(format!(
                        "{METHOD_DESIGN_REPS_ADD_SECTION}: no design-view representation with id {}",
                        args.rep
                    ))
                })?;
            rep.sections.push(args.plane);
            let out = rep.clone();
            write_reps_state(snapshot, &state)?;
            Ok::<StoredDesignView, Error>(out)
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&DesignViewResult {
        representation: design_info(&updated),
    })
}

fn design_info(d: &StoredDesignView) -> DesignViewInfo {
    let section_planes = if d.sections.is_empty() {
        None
    } else {
        Some(d.sections.clone())
    };
    DesignViewInfo {
        representation_info: RepresentationInfo {
            id: d.id,
            name: d.name.clone(),
            kind: "designView".into(),
            active: d.active,
        },
        hidden_count: d.hidden.len() as i64,
        appearance_count: d.appearance.len() as i64,
        section_planes,
        camera: None,
    }
}

pub(super) fn alloc_rep_id(next: &mut u64) -> u64 {
    let id = *next;
    *next = id.saturating_add(1);
    id
}

pub(super) fn rep_name(raw: &str, prefix: &str, ordinal: usize) -> String {
    if raw.trim().is_empty() {
        format!("{prefix}:{ordinal}")
    } else {
        raw.to_string()
    }
}

pub(super) fn asm_rows<'a>(
    snapshot: &'a oblikovati_model::history::DocumentSnapshot,
    owner: u64,
    method: &str,
) -> Result<&'a [AssemblyOccurrenceRecipe], Error> {
    snapshot
        .assembly
        .as_deref()
        .ok_or_else(|| Error(format!("{method}: document {owner} is not an assembly")))
}

pub(super) fn find_occ_name(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    owner: u64,
    occ_id: u64,
    method: &str,
) -> Result<String, Error> {
    let rows = asm_rows(snapshot, owner, method)?;
    rows.iter()
        .find(|r| r.session_id == occ_id)
        .map(|r| r.name.clone())
        .ok_or_else(|| {
            Error(format!(
                "{method}: no occurrence with id {occ_id} in the assembly"
            ))
        })
}
