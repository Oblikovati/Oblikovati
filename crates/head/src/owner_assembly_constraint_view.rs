// SPDX-License-Identifier: GPL-2.0-only
//! GUI state projection for Assembly Constraints, Drive, Modify, Conflict, and Recover.
use super::owner_assembly_constraint::{ActiveDriveDraft, AssemblyConstraintOwnerState};
use super::{DocumentFiles, FileWorkspace, TransactionObserver, WorkspaceObserver};
use oblikovati_gui::{
    GuiAssemblyConstraintState, GuiConflictDialogSnapshot, GuiConstraintUcsEntry,
    GuiDriveDialogSnapshot, GuiModifyDialogSnapshot, GuiRecoverDialogSnapshot,
    GuiRelationshipEntry,
};
use oblikovati_model::assembly::{AssemblyOccurrenceRecipe, AssemblyRelationshipKind};
use oblikovati_model::assembly_constraint::{
    AssemblyConstraintRef, AssemblyConstraintUnit, format_constraint_value,
};
use oblikovati_model::feature::part::PartFeatureDefinition;
use std::collections::BTreeMap;

pub(super) fn build_gui_state<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner_state: &AssemblyConstraintOwnerState,
    document: u64,
    occurrences: &[AssemblyOccurrenceRecipe],
) -> GuiAssemblyConstraintState {
    if owner_state.document.is_some() && owner_state.document != Some(document) {
        return GuiAssemblyConstraintState::default();
    }
    let mut by_id: BTreeMap<u64, GuiRelationshipEntry> = BTreeMap::new();
    let mut fallback_id = 10_000u64;
    for occ in occurrences {
        for rel in &occ.relationships {
            let id = if rel.id != 0 {
                rel.id
            } else {
                fallback_id += 1;
                fallback_id
            };
            let entry = by_id.entry(id).or_insert_with(|| GuiRelationshipEntry {
                id,
                name: rel.name.clone(),
                display_label: rel.browser_label(),
                kind: crate::runtime::gui_dto_bridge::assembly_relationship_kind_to_gui(rel.kind),
                offset: rel.offset,
                solution: rel.solution,
                suppressed: rel.suppressed,
                visible: rel.visible,
                lock_rotation: rel.lock_rotation,
                locked: rel.joint.as_ref().is_some_and(|j| j.locked),
                protected: rel.joint.as_ref().is_some_and(|j| j.protected),
                inconsistent: rel.inconsistent,
                has_limits: rel.limits.any_enabled()
                    || rel.joint.as_ref().is_some_and(|j| j.limits.any_enabled()),
                occurrences: Vec::new(),
            });
            if !entry.occurrences.iter().any(|n| n == &occ.name) {
                entry.occurrences.push(occ.name.clone());
            }
        }
    }
    let mut highlighted_refs = Vec::new();
    if let Some(d) = owner_state.dialog.as_ref() {
        if let Some(r) = &d.first_ref {
            highlighted_refs.push(r.clone());
        }
        highlighted_refs.extend(d.second_refs.iter().cloned());
        if let Some(r) = &d.third_ref {
            highlighted_refs.push(r.clone());
        }
    }
    let relationships: Vec<GuiRelationshipEntry> = by_id.into_values().collect();
    let visible_glyphs = relationships
        .iter()
        .filter(|r| r.visible)
        .map(|r| r.id)
        .collect();
    let (assembly_ucs, occurrence_ucs) = collect_ucs_entries(files, document, occurrences);
    GuiAssemblyConstraintState {
        dialog: owner_state
            .dialog
            .as_ref()
            .map(|d| d.to_snapshot(owner_state.session_expanded)),
        drive: owner_state.drive.as_ref().map(drive_snapshot),
        modify: owner_state
            .modify
            .as_ref()
            .map(|m| GuiModifyDialogSnapshot {
                relationship_id: m.relationship_id,
                value_text: m.value_text.clone(),
                invalid: m.invalid,
                warning: m.warning.clone(),
            }),
        conflict: owner_state
            .conflict
            .as_ref()
            .map(|c| GuiConflictDialogSnapshot {
                kind: c.kind,
                message: c.message.clone(),
            }),
        recover: owner_state
            .recover
            .as_ref()
            .map(|r| GuiRecoverDialogSnapshot {
                relationship_id: r.relationship_id,
                relationship_name: r.relationship_name.clone(),
                occurrences: r.occurrences.clone(),
                stage: r.stage,
                problem_highlighted: r.problem_highlighted,
                treatment: r.treatment,
            }),
        relationships,
        work_planes: owner_state
            .work_planes
            .iter()
            .cloned()
            .map(crate::runtime::gui_dto_bridge::assembly_work_plane_to_gui)
            .collect(),
        assembly_ucs,
        occurrence_ucs,
        preview_transforms: owner_state.preview_transforms.clone(),
        expanded_occurrences: owner_state.expanded_occurrences.clone(),
        selected_relationship: owner_state.selected_relationship.clone(),
        highlighted_refs: highlighted_refs
            .into_iter()
            .map(crate::runtime::gui_dto_bridge::constraint_ref_to_gui)
            .collect(),
        visible_glyphs,
    }
}

fn push_visible_ucs_entries(
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    occurrence: Option<&str>,
    out: &mut Vec<GuiConstraintUcsEntry>,
) {
    for feature in snapshot.work_geometry.features() {
        let PartFeatureDefinition::Ucs(def) = feature.definition() else {
            continue;
        };
        if !(feature.is_visible() && def.is_visible()) {
            continue;
        }
        let name = feature.name().to_owned();
        let reference = match occurrence {
            None => AssemblyConstraintRef::AssemblyUcs {
                name: name.clone(),
                origin: def.origin(),
                x_dir: def.x_dir(),
                y_dir: def.y_dir(),
                z_dir: def.z_dir(),
            },
            Some(occ_name) => AssemblyConstraintRef::OccurrenceUcs {
                occurrence: occ_name.to_owned(),
                name: name.clone(),
                origin: def.origin(),
                x_dir: def.x_dir(),
                y_dir: def.y_dir(),
                z_dir: def.z_dir(),
            },
        };
        out.push(GuiConstraintUcsEntry {
            occurrence: occurrence.map(str::to_owned),
            name,
            reference: crate::runtime::gui_dto_bridge::constraint_ref_to_gui(reference),
        });
    }
}

fn collect_ucs_entries<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    document: u64,
    occurrences: &[AssemblyOccurrenceRecipe],
) -> (Vec<GuiConstraintUcsEntry>, Vec<GuiConstraintUcsEntry>) {
    let mut assembly_ucs = Vec::new();
    if let Ok(session) = files.workspace().session(document) {
        push_visible_ucs_entries(session.snapshot(), None, &mut assembly_ucs);
    }
    let mut occurrence_ucs = Vec::new();
    for occ in occurrences {
        if occ.suppressed || occ.hidden || occ.virtual_ {
            continue;
        }
        let Some(comp_doc) = files.document_reference(document, &occ.component) else {
            continue;
        };
        if let Ok(comp_session) = files.workspace().session(comp_doc) {
            push_visible_ucs_entries(
                comp_session.snapshot(),
                Some(&occ.name),
                &mut occurrence_ucs,
            );
        }
    }
    (assembly_ucs, occurrence_ucs)
}

fn drive_snapshot(d: &ActiveDriveDraft) -> GuiDriveDialogSnapshot {
    let parameter_name = if d.unit == AssemblyConstraintUnit::Degrees {
        "Angle".into()
    } else {
        "Offset".into()
    };
    let ok_enabled = (d.position - d.initial_value).abs() > 1e-6
        && !(d.kind == AssemblyRelationshipKind::Angle && d.has_limits && d.position.abs() < 1e-6);
    GuiDriveDialogSnapshot {
        relationship_id: d.relationship_id,
        relationship_name: d.relationship_name.clone(),
        parameter_name,
        unit: crate::runtime::gui_dto_bridge::constraint_unit_to_gui(d.unit),
        start_text: d.start_text.clone(),
        end_text: d.end_text.clone(),
        position_value: d.position,
        position_text: format_constraint_value(d.position, d.unit),
        pause_delay_text: d.pause_delay_text.clone(),
        minimize_during_recording: d.settings.minimize_during_recording,
        expanded: d.expanded,
        drive_adaptivity: d.settings.drive_adaptivity,
        collision_detection: d.settings.collision_detection,
        increment_mode: crate::runtime::gui_dto_bridge::drive_increment_to_gui(
            d.settings.increment_mode,
        ),
        increment_value_text: format_constraint_value(d.settings.increment_value, d.unit),
        increment_steps_text: d.settings.increment_steps.to_string(),
        repetition_mode: crate::runtime::gui_dto_bridge::drive_repetition_to_gui(
            d.settings.repetition_mode,
        ),
        avi_rate_text: d.settings.avi_rate.to_string(),
        ok_enabled,
        warning: d.warning.clone(),
    }
}
