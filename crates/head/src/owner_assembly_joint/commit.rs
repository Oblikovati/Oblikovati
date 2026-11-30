// SPDX-License-Identifier: GPL-2.0-only
//! Commit, conflict recovery, diagnosis, and browser operations for Assembly Joints.
use super::{ActiveJointConflictDraft, ActiveJointDiagnoseDraft};
use crate::owner::*;
use oblikovati_gui::{
    GuiAssemblyJointAction, GuiJointConflictChoice, GuiJointConflictKind, GuiJointMode,
};
use oblikovati_model::assembly::{AssemblyOccurrenceRecipe, AssemblyRelationshipRecipe};
use oblikovati_model::assembly_joint::solver;

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn dispatch_joint_commit_or_aux(
        &mut self,
        document: u64,
        action: GuiAssemblyJointAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyJointAction::Accept => self.commit_joint_dialog(document, true),
            GuiAssemblyJointAction::Apply => self.commit_joint_dialog(document, false),
            GuiAssemblyJointAction::ConflictChoice(choice) => {
                self.handle_joint_conflict_choice(document, choice)
            }
            GuiAssemblyJointAction::DiagnoseSetDisplayOnlyConflicting(only) => {
                if let Some(d) = self.create_features.assembly_joint.diagnose.as_mut() {
                    d.display_only_conflicting = only;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::DiagnoseCancel => {
                self.create_features.assembly_joint.diagnose = None;
                self.set_ready_notice();
                Ok(false)
            }
            GuiAssemblyJointAction::ToggleLock(id) => self.toggle_joint_lock(document, id),
            GuiAssemblyJointAction::ToggleProtect(id) => self.toggle_joint_protect(document, id),
            GuiAssemblyJointAction::ToggleSuppress(id) => self.toggle_joint_suppress(document, id),
            GuiAssemblyJointAction::ToggleVisibility(id) => {
                self.toggle_joint_visibility(document, id)
            }
            GuiAssemblyJointAction::OtherHalf {
                id,
                from_occurrence,
            } => self.joint_other_half(document, id, from_occurrence.as_deref()),
            other => self.dispatch_joint_drive_or_modify(document, other),
        }
    }

    pub(super) fn find_joint_recipe(
        &self,
        document: u64,
        id: u64,
    ) -> Result<Option<AssemblyRelationshipRecipe>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        Ok(session.snapshot().assembly.as_ref().and_then(|rows| {
            rows.iter()
                .flat_map(|o| o.relationships.iter())
                .find(|r| r.id == id)
                .cloned()
        }))
    }

    pub(super) fn collect_all_relationships(
        &self,
        document: u64,
    ) -> Result<Vec<AssemblyRelationshipRecipe>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        if let Some(rows) = session.snapshot().assembly.as_ref() {
            for occ in rows {
                for rel in &occ.relationships {
                    if !out
                        .iter()
                        .any(|r: &AssemblyRelationshipRecipe| r.id == rel.id)
                    {
                        out.push(rel.clone());
                    }
                }
            }
        }
        Ok(out)
    }

    fn allocate_joint_id(&mut self, existing: &[AssemblyRelationshipRecipe]) -> u64 {
        let max_existing = existing.iter().map(|r| r.id).max().unwrap_or(0);
        let next = self
            .create_features
            .assembly_constraint
            .next_relationship_id
            .max(max_existing)
            + 1;
        self.create_features
            .assembly_constraint
            .next_relationship_id = next;
        next
    }

    fn commit_joint_dialog(&mut self, document: u64, close_after: bool) -> Result<bool, String> {
        let existing = self.collect_all_relationships(document)?;
        let allocated_id = self.allocate_joint_id(&existing);
        let (mode, recipe) = {
            let Some(d) = self.create_features.assembly_joint.dialog.as_ref() else {
                return Ok(false);
            };
            if !d.both_origins_selected() || d.gap_invalid {
                return Ok(false);
            }
            let (id, existing_name) = match d.mode {
                GuiJointMode::Edit(id) => (
                    id,
                    existing.iter().find(|r| r.id == id).map(|r| r.name.clone()),
                ),
                GuiJointMode::Place => (allocated_id, None),
            };
            let kind = d.joint_type.resolved_kind();
            let count = existing.iter().filter(|r| r.kind == kind).count();
            (d.mode, d.build_recipe(id, existing_name, count))
        };

        if let Some(message) = solver::detect_joint_conflict(&existing, &recipe) {
            self.create_features.assembly_joint.conflict = Some(ActiveJointConflictDraft {
                kind: GuiJointConflictKind::PlaceOrEdit,
                message,
                pending_recipe: Some(recipe),
                close_after_commit: close_after,
                from_modify: false,
                target_id: None,
            });
            return Ok(false);
        }

        self.persist_joint_recipe(document, recipe, matches!(mode, GuiJointMode::Edit(_)))?;
        if close_after {
            self.create_features
                .assembly_joint
                .preview_transforms
                .clear();
            self.create_features.assembly_joint.dialog = None;
            self.set_ready_notice();
        } else if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
            d.first_origin = None;
            d.second_origin = None;
            d.active_selector = 0;
            d.name_text.clear();
            self.backup_joint_preview_transforms(document)?;
        }
        Ok(true)
    }

    fn handle_joint_conflict_choice(
        &mut self,
        document: u64,
        choice: GuiJointConflictChoice,
    ) -> Result<bool, String> {
        let Some(conflict) = self.create_features.assembly_joint.conflict.take() else {
            return Ok(false);
        };
        match choice {
            GuiJointConflictChoice::Edit => {
                if let Some(id) = conflict.target_id {
                    return self.open_edit_joint(document, id);
                }
                Ok(false)
            }
            GuiJointConflictChoice::Cancel => {
                self.restore_joint_preview_transforms(document)?;
                if conflict.from_modify {
                    self.create_features.assembly_joint.modify = None;
                    self.set_ready_notice();
                } else if conflict.close_after_commit {
                    self.create_features.assembly_joint.dialog = None;
                    self.set_ready_notice();
                } else if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.first_origin = None;
                    d.second_origin = None;
                    d.active_selector = 0;
                }
                Ok(false)
            }
            GuiJointConflictChoice::Accept => {
                if let Some(mut recipe) = conflict.pending_recipe {
                    recipe.inconsistent = true;
                    let is_edit = self
                        .create_features
                        .assembly_joint
                        .dialog
                        .as_ref()
                        .is_some_and(|d| matches!(d.mode, GuiJointMode::Edit(_)));
                    self.persist_joint_recipe(document, recipe, is_edit)?;
                }
                self.create_features.assembly_joint.dialog = None;
                self.create_features.assembly_joint.modify = None;
                self.create_features
                    .assembly_joint
                    .preview_transforms
                    .clear();
                self.set_ready_notice();
                Ok(true)
            }
            GuiJointConflictChoice::Diagnose => {
                let mut rel_id = conflict.target_id.unwrap_or(0);
                let mut rel_name = String::new();
                if let Some(mut recipe) = conflict.pending_recipe {
                    recipe.inconsistent = true;
                    rel_id = recipe.id;
                    rel_name = recipe.name.clone();
                    let is_edit = self
                        .create_features
                        .assembly_joint
                        .dialog
                        .as_ref()
                        .is_some_and(|d| matches!(d.mode, GuiJointMode::Edit(_)));
                    self.persist_joint_recipe(document, recipe, is_edit)?;
                } else if let Some(existing) = self.find_joint_recipe(document, rel_id)? {
                    rel_name = existing.name;
                }
                self.create_features.assembly_joint.dialog = None;
                self.create_features.assembly_joint.modify = None;
                self.create_features
                    .assembly_joint
                    .preview_transforms
                    .clear();
                self.open_diagnose_window(document, rel_id, rel_name)?;
                Ok(true)
            }
            GuiJointConflictChoice::UndoOperation | GuiJointConflictChoice::UndoSuppression => {
                if let Some(id) = conflict.target_id {
                    self.mutate_joint_recipe(document, id, "Undo Joint Operation", |rel| {
                        match conflict.kind {
                            GuiJointConflictKind::ProtectLocked => {
                                if let Some(j) = rel.joint.as_mut() {
                                    j.protected = false;
                                }
                            }
                            GuiJointConflictKind::UnsuppressConflicting => {
                                rel.suppressed = true;
                            }
                            GuiJointConflictKind::PlaceOrEdit => {}
                        }
                    })?;
                }
                self.set_ready_notice();
                Ok(true)
            }
            GuiJointConflictChoice::Continue => {
                self.set_ready_notice();
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn open_diagnose_window(
        &mut self,
        document: u64,
        rel_id: u64,
        rel_name: String,
    ) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        let mut all_entries = Vec::new();
        let mut conflicting_entries = Vec::new();
        if let Some(rows) = session.snapshot().assembly.as_ref() {
            for occ in rows {
                for rel in &occ.relationships {
                    all_entries.push((occ.name.clone(), rel.name.clone()));
                    if rel.id == rel_id || rel.inconsistent || rel.kind.is_joint() {
                        conflicting_entries.push((occ.name.clone(), rel.name.clone()));
                    }
                }
            }
        }
        self.create_features.assembly_joint.document = Some(document);
        self.create_features.assembly_joint.diagnose = Some(ActiveJointDiagnoseDraft {
            relationship_id: rel_id,
            relationship_name: rel_name,
            display_only_conflicting: false,
            all_entries,
            conflicting_entries,
        });
        Ok(())
    }

    pub(super) fn persist_joint_recipe(
        &mut self,
        document: u64,
        recipe: AssemblyRelationshipRecipe,
        is_edit: bool,
    ) -> Result<(), String> {
        let label = if is_edit { "Edit Joint" } else { "Place Joint" };
        let saved_pre = self
            .create_features
            .assembly_joint
            .preview_transforms
            .clone();
        let pair = solver::joint_occurrences(&recipe).map(|(a, b)| (a.to_owned(), b.to_owned()));
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run(label, |snapshot, _| {
                let Some(rows) = snapshot.assembly.as_mut() else {
                    return Err(format!("document {document}: expected an assembly"));
                };
                for occ in rows.iter_mut() {
                    occ.relationships.retain(|r| r.id != recipe.id);
                    if let Some((a, b)) = pair.as_ref()
                        && (occ.name == *a || occ.name == *b)
                    {
                        occ.relationships.push(recipe.clone());
                    }
                }
                if recipe.suppressed {
                    for occ in rows.iter_mut() {
                        if let Some(tr) = saved_pre.get(&occ.name) {
                            occ.transform = tr.clone();
                        }
                    }
                } else {
                    apply_joint_transform_to_rows(rows, &recipe);
                }
                Ok::<(), String>(())
            })
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(super) fn mutate_joint_recipe(
        &mut self,
        document: u64,
        id: u64,
        label: &str,
        mutate: impl Fn(&mut AssemblyRelationshipRecipe),
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run(label, |snapshot, _| {
                if let Some(rows) = snapshot.assembly.as_mut() {
                    let mut updated = None;
                    for occ in rows.iter_mut() {
                        for rel in &mut occ.relationships {
                            if rel.id == id {
                                mutate(rel);
                                updated = Some(rel.clone());
                            }
                        }
                    }
                    if let Some(rel) = updated
                        && !rel.suppressed
                    {
                        apply_joint_transform_to_rows(rows, &rel);
                    }
                }
                Ok::<(), String>(())
            })
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

pub(super) fn apply_joint_transform_to_rows(
    rows: &mut [AssemblyOccurrenceRecipe],
    recipe: &AssemblyRelationshipRecipe,
) {
    let Some((first_name, second_name)) = solver::joint_occurrences(recipe) else {
        return;
    };
    let first_idx = rows.iter().position(|o| o.name == first_name);
    let second_idx = rows.iter().position(|o| o.name == second_name);
    let (Some(i1), Some(i2)) = (first_idx, second_idx) else {
        return;
    };
    let target_is_first = !rows[i1].grounded || rows[i2].grounded;
    let (mov_idx, stat_idx) = if target_is_first { (i1, i2) } else { (i2, i1) };
    let stat_mat = to_matrix(&rows[stat_idx].transform);
    let mov_mat = to_matrix(&rows[mov_idx].transform);
    let solved = solver::solve_joint_transform(recipe, stat_mat, mov_mat, target_is_first);
    rows[mov_idx].transform = solved.to_vec();
}

fn to_matrix(cells: &[f64]) -> [f64; 16] {
    if cells.len() == 16 {
        let mut out = IDENTITY;
        out.copy_from_slice(cells);
        out
    } else {
        IDENTITY
    }
}
