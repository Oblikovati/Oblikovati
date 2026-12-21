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
                kind: rel.kind,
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
        work_planes: owner_state.work_planes.clone(),
        assembly_ucs,
        occurrence_ucs,
        preview_transforms: owner_state.preview_transforms.clone(),
        expanded_occurrences: owner_state.expanded_occurrences.clone(),
        selected_relationship: owner_state.selected_relationship.clone(),
        highlighted_refs,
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
            reference,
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
        unit: d.unit,
        start_text: d.start_text.clone(),
        end_text: d.end_text.clone(),
        position_value: d.position,
        position_text: format_constraint_value(d.position, d.unit),
        pause_delay_text: d.pause_delay_text.clone(),
        minimize_during_recording: d.settings.minimize_during_recording,
        expanded: d.expanded,
        drive_adaptivity: d.settings.drive_adaptivity,
        collision_detection: d.settings.collision_detection,
        increment_mode: d.settings.increment_mode,
        increment_value_text: format_constraint_value(d.settings.increment_value, d.unit),
        increment_steps_text: d.settings.increment_steps.to_string(),
        repetition_mode: d.settings.repetition_mode,
        avi_rate_text: d.settings.avi_rate.to_string(),
        ok_enabled,
        warning: d.warning.clone(),
    }
}

pub(super) fn component_has_curved_geometry(
    snap: &oblikovati_model::history::DocumentSnapshot,
) -> bool {
    use oblikovati_model::feature::part::PartFeatureDefinition as Def;
    let curved_sketch = snap
        .sketches
        .sketches()
        .iter()
        .any(|s| !s.geometry().circles().is_empty() || !s.geometry().arcs().is_empty());
    let curved_feat = snap
        .work_geometry
        .features()
        .iter()
        .any(|f| matches!(f.definition(), Def::Hole(_)));
    curved_sketch || curved_feat
}

fn occ_translation(transform: &[f64]) -> [f64; 3] {
    if transform.len() == 16 {
        [transform[3], transform[7], transform[11]]
    } else {
        [0.0; 3]
    }
}

const RAY_DIR_LEN_SQ_EPS: f64 = 1e-12; // tol:numerical floor on the squared near-to-far pick-ray length (mm²); a degenerate ray projects onto its origin instead of dividing by zero

fn ray_point_dist_sq(line: [[f64; 3]; 2], pt: [f64; 3]) -> f64 {
    let dir = [
        line[1][0] - line[0][0],
        line[1][1] - line[0][1],
        line[1][2] - line[0][2],
    ];
    let len_sq = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).max(RAY_DIR_LEN_SQ_EPS);
    let v = [pt[0] - line[0][0], pt[1] - line[0][1], pt[2] - line[0][2]];
    let t = (v[0] * dir[0] + v[1] * dir[1] + v[2] * dir[2]) / len_sq;
    let proj = [
        line[0][0] + dir[0] * t - pt[0],
        line[0][1] + dir[1] * t - pt[1],
        line[0][2] + dir[2] * t - pt[2],
    ];
    proj[0] * proj[0] + proj[1] * proj[1] + proj[2] * proj[2]
}

pub(super) fn resolve_viewport_pick_occurrence<'a>(
    rows: &'a [AssemblyOccurrenceRecipe],
    curved: &[bool],
    hits: &[String],
    d: &super::owner_assembly_constraint::ActiveConstraintDraft,
    line: [[f64; 3]; 2],
) -> Option<(&'a str, [f64; 3], bool)> {
    let vis: Vec<_> = rows
        .iter()
        .zip(curved.iter().copied())
        .filter(|(o, _)| !o.suppressed && !o.hidden && !o.virtual_)
        .collect();
    if d.active_selector == 2 {
        let sec = d.second_refs.first().and_then(|r| r.occurrence_name());
        let &(occ, c) = sec
            .and_then(|n| vis.iter().find(|(o, _)| o.name == n))
            .or_else(|| vis.last())?;
        return Some((&occ.name, occ_translation(&occ.transform), c));
    }
    let excluded = excluded_pick_occurrences(d);
    let pool = filter_pick_pool(&vis, &excluded, d);
    let (occ, has_curved) = pick_non_excluded_occ(&pool, hits, line)?;
    Some((&occ.name, occ_translation(&occ.transform), has_curved))
}

fn excluded_pick_occurrences(
    d: &super::owner_assembly_constraint::ActiveConstraintDraft,
) -> Vec<&str> {
    if d.active_selector != 1 {
        return Vec::new();
    }
    d.first_ref
        .as_ref()
        .and_then(|r| r.occurrence_name())
        .into_iter()
        .collect()
}

fn filter_pick_pool<'a>(
    vis: &[(&'a AssemblyOccurrenceRecipe, bool)],
    excluded: &[&str],
    d: &super::owner_assembly_constraint::ActiveConstraintDraft,
) -> Vec<(&'a AssemblyOccurrenceRecipe, bool)> {
    let base: Vec<_> = vis
        .iter()
        .copied()
        .filter(|(o, _)| !excluded.contains(&o.name.as_str()))
        .collect();
    let Some(want_curved) = selector_curved_preference(d) else {
        return base;
    };
    let preferred: Vec<_> = base
        .iter()
        .copied()
        .filter(|&(_, c)| c == want_curved)
        .collect();
    if preferred.is_empty() {
        base
    } else {
        preferred
    }
}

fn selector_curved_preference(
    d: &super::owner_assembly_constraint::ActiveConstraintDraft,
) -> Option<bool> {
    use oblikovati_model::assembly_constraint::AssemblyConstraintTab as Tab;
    match (d.tab, d.type_index) {
        (Tab::Assembly, 3) | (Tab::Motion, _) => Some(true),
        (Tab::Transitional, _) => Some(!is_suppressed_edit_sel1(d)),
        (Tab::Assembly, 2) if d.active_selector == 0 => Some(true),
        (Tab::Assembly, 2) => Some(d.first_ref.as_ref().is_some_and(|r| r.is_planar())),
        _ => None,
    }
}

fn is_suppressed_edit_sel1(d: &super::owner_assembly_constraint::ActiveConstraintDraft) -> bool {
    matches!(d.mode, oblikovati_gui::GuiAssemblyConstraintMode::Edit(_))
        && d.suppress
        && d.active_selector == 1
}

fn pick_non_excluded_occ<'a>(
    pool: &[(&'a AssemblyOccurrenceRecipe, bool)],
    hits: &[String],
    line: [[f64; 3]; 2],
) -> Option<(&'a AssemblyOccurrenceRecipe, bool)> {
    for h in hits {
        if let Some(&entry) = pool.iter().find(|(o, _)| o.name == *h) {
            return Some(entry);
        }
    }
    pool.iter().copied().min_by(|(a, _), (b, _)| {
        let da = ray_point_dist_sq(line, occ_translation(&a.transform));
        let db = ray_point_dist_sq(line, occ_translation(&b.transform));
        da.total_cmp(&db)
    })
}

pub(super) fn build_viewport_constraint_ref(
    d: &super::owner_assembly_constraint::ActiveConstraintDraft,
    occ: String,
    origin: [f64; 3],
    has_curved: bool,
) -> AssemblyConstraintRef {
    use oblikovati_model::assembly_constraint::AssemblyConstraintTab as Tab;
    if d.tab == Tab::Assembly && d.type_index == 1 && d.active_selector == 2 {
        return build_angle_edge_ref(d.mode, occ);
    }
    if d.tab == Tab::Assembly && d.type_index == 3 && has_curved {
        return circular_edge_ref(occ, origin);
    }
    if should_pick_curved_face(d, has_curved) {
        return curved_face_ref(occ, origin);
    }
    let idx = if d.active_selector == 1 && d.multiselect {
        d.second_refs.len() + 1
    } else {
        1
    };
    planar_face_ref(occ, origin, idx)
}

fn circular_edge_ref(occurrence: String, center: [f64; 3]) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrenceCircularEdge {
        occurrence,
        edge_id: "OpeningEdge:1".into(),
        center,
        axis: [0.0, 0.0, 1.0],
        radius: 5.0,
    }
}

fn curved_face_ref(occurrence: String, center: [f64; 3]) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrenceCurvedFace {
        occurrence,
        face_id: "OpeningFace:1".into(),
        axis: [0.0, 0.0, 1.0],
        center,
        radius: 5.0,
    }
}

fn planar_face_ref(occurrence: String, origin: [f64; 3], idx: usize) -> AssemblyConstraintRef {
    AssemblyConstraintRef::OccurrencePlanarFace {
        occurrence,
        face_id: format!("Face:{idx}"),
        normal: [1.0, 0.0, 0.0],
        origin,
    }
}

fn should_pick_curved_face(
    d: &super::owner_assembly_constraint::ActiveConstraintDraft,
    has_curved: bool,
) -> bool {
    use oblikovati_model::assembly_constraint::AssemblyConstraintTab as Tab;
    if !has_curved {
        return false;
    }
    match (d.tab, d.type_index) {
        (Tab::Transitional, _) => !is_suppressed_edit_sel1(d),
        (Tab::Motion, _) => true,
        (Tab::Assembly, 2) => {
            d.active_selector == 0 || d.first_ref.as_ref().is_some_and(|r| r.is_planar())
        }
        _ => false,
    }
}

fn build_angle_edge_ref(
    mode: oblikovati_gui::GuiAssemblyConstraintMode,
    occ: String,
) -> AssemblyConstraintRef {
    let (edge_id, end) = if matches!(mode, oblikovati_gui::GuiAssemblyConstraintMode::Edit(_)) {
        ("EdgeY", [0.0, 30.0, 0.0])
    } else {
        ("EdgeX", [40.0, 0.0, 0.0])
    };
    AssemblyConstraintRef::OccurrenceStraightEdge {
        occurrence: occ,
        edge_id: edge_id.into(),
        start: [0.0; 3],
        end,
    }
}
