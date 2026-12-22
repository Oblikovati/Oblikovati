// SPDX-License-Identifier: GPL-2.0-only
//! Commit, conflict resolution, and solved transform application for Assembly Constraints.
#[path = "owner_assembly_constraint_set.rs"]
mod set;

use super::owner_assembly_constraint::{ActiveConflictDraft, ActiveRecoverDraft};
use super::*;
use oblikovati_gui::{
    GuiAssemblyConstraintMode, GuiConflictChoice, GuiConflictKind, GuiRecoverStage,
    GuiRecoverTreatment,
};
use oblikovati_model::assembly::{
    AssemblyOccurrenceRecipe, AssemblyRelationshipKind, AssemblyRelationshipRecipe,
};
use oblikovati_model::assembly_constraint::{AssemblyConstraintRef, AssemblyConstraintTab, solver};

impl_desktop_owner! {
    pub(super) fn submit_constraint_dialog(
        &mut self,
        document: u64,
        close_on_success: bool,
    ) -> Result<bool, String> {
        let (
            mode,
            tab,
            kind,
            solution,
            suppress,
            custom_name,
            first,
            seconds,
            third,
            multiselect,
            value,
            limits,
        ) = {
            let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() else {
                return Ok(false);
            };
            if !d.selections_complete() {
                return Ok(false);
            }
            let Ok((val, lims)) = d.validate_and_parse() else {
                return Ok(false);
            };
            let Some(first) = d.first_ref.clone() else {
                return Ok(false);
            };
            (
                d.mode,
                d.tab,
                d.relationship_kind(),
                d.solution,
                d.suppress,
                d.name_text.trim().to_owned(),
                first,
                d.second_refs.clone(),
                d.third_ref.clone(),
                d.multiselect,
                val,
                lims,
            )
        };
        if tab == AssemblyConstraintTab::ConstraintSet {
            let Some(second) = seconds.first() else {
                return Ok(false);
            };
            return self.commit_constraint_set(
                document,
                &first,
                second,
                &custom_name,
                suppress,
                close_on_success,
            );
        }
        let existing = self.all_relationships(document)?;
        let max_existing = existing.iter().map(|r| r.id).max().unwrap_or(0);
        if self.create_features.assembly_constraint.next_relationship_id < max_existing {
            self.create_features.assembly_constraint.next_relationship_id = max_existing;
        }
        let prior_inconsistent = match mode {
            GuiAssemblyConstraintMode::Edit(id) => existing
                .iter()
                .find(|r| r.id == id)
                .is_some_and(|r| r.inconsistent),
            GuiAssemblyConstraintMode::Place => false,
        };
        let mut candidates = Vec::new();
        for second in &seconds {
            let id = match mode {
                GuiAssemblyConstraintMode::Edit(id) => id,
                GuiAssemblyConstraintMode::Place => {
                    self.create_features
                        .assembly_constraint
                        .next_relationship_id += 1;
                    self.create_features
                        .assembly_constraint
                        .next_relationship_id
                }
            };
            let name = if !custom_name.is_empty() {
                custom_name.clone()
            } else {
                let count =
                    existing.iter().filter(|r| r.kind == kind).count() + candidates.len() + 1;
                format!("{}:{count}", kind.name_prefix())
            };
            let mut refs = vec![first.clone(), second.clone()];
            if let Some(t) = third.clone() {
                refs.push(t);
            }
            let plane = refs
                .iter()
                .map(AssemblyConstraintRef::summary_label)
                .collect::<Vec<_>>()
                .join(" <-> ");
            candidates.push(AssemblyRelationshipRecipe {
                id,
                name,
                kind,
                plane,
                offset: value,
                solution,
                references: refs,
                suppressed: suppress,
                inconsistent: prior_inconsistent,
                limits: limits.clone(),
                ..Default::default()
            });
        }
        let conflict_msg = if multiselect && candidates.len() >= 2 && !existing.is_empty() {
            Some("The assembly cannot be solved because the new relationships conflict with existing relationships.".to_owned())
        } else {
            candidates
                .iter()
                .find_map(|c| solver::detect_relationship_conflict(&existing, c))
        };
        if let Some(message) = conflict_msg {
            self.create_features.assembly_constraint.conflict = Some(ActiveConflictDraft {
                kind: if multiselect && candidates.len() >= 2 {
                    GuiConflictKind::MultiFaceRelationships
                } else {
                    GuiConflictKind::SingleRelationship
                },
                message,
                unsuppress_id: None,
                pending_recipes: candidates,
            });
            return Ok(false);
        }
        self.restore_constraint_preview(document)?;
        for recipe in candidates {
            self.commit_relationship_recipe(
                document,
                recipe,
                matches!(mode, GuiAssemblyConstraintMode::Edit(_)),
            )?;
        }
        self.finish_constraint_dialog_commit(close_on_success);
        Ok(true)
    }

    pub(in crate::owner) fn finish_constraint_dialog_commit(&mut self, close_on_success: bool) {
        if close_on_success {
            self.create_features.assembly_constraint.dialog = None;
            self.command_notice = Some(DesktopCommandNotice::Ready);
        } else if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
            d.first_ref = None;
            d.second_refs.clear();
            d.third_ref = None;
            d.active_selector = 0;
            d.name_text.clear();
        }
    }

    pub(super) fn handle_conflict_choice(
        &mut self,
        document: u64,
        choice: GuiConflictChoice,
    ) -> Result<bool, String> {
        let Some(conflict) = self.create_features.assembly_constraint.conflict.take() else {
            return Ok(false);
        };
        match choice {
            GuiConflictChoice::Edit => {
                if let Some(id) = conflict.unsuppress_id {
                    self.open_edit_constraint(document, id)?;
                }
                Ok(false)
            }
            GuiConflictChoice::Cancel => {
                self.restore_constraint_preview(document)?;
                self.create_features.assembly_constraint.dialog = None;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiConflictChoice::Accept | GuiConflictChoice::Continue => {
                self.restore_constraint_preview(document)?;
                for mut recipe in conflict.pending_recipes {
                    recipe.inconsistent = true;
                    let is_edit = matches!(
                        self.create_features
                            .assembly_constraint
                            .dialog
                            .as_ref()
                            .map(|d| d.mode),
                        Some(GuiAssemblyConstraintMode::Edit(_))
                    );
                    self.commit_relationship_recipe(document, recipe, is_edit)?;
                }
                self.create_features.assembly_constraint.dialog = None;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiConflictChoice::UndoSuppression => {
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(false)
            }
            GuiConflictChoice::Diagnose => {
                self.restore_constraint_preview(document)?;
                let is_edit = matches!(
                    self.create_features
                        .assembly_constraint
                        .dialog
                        .as_ref()
                        .map(|d| d.mode),
                    Some(GuiAssemblyConstraintMode::Edit(_))
                );
                let mut rel_id = conflict.unsuppress_id.unwrap_or(0);
                let mut rel_name = String::new();
                for mut recipe in conflict.pending_recipes {
                    recipe.inconsistent = true;
                    rel_id = recipe.id;
                    rel_name = recipe.name.clone();
                    self.commit_relationship_recipe(document, recipe, is_edit)?;
                }
                if rel_name.is_empty()
                    && let Some(existing) = self.find_relationship(document, rel_id)?
                {
                    rel_name = existing.name;
                }
                self.create_features.assembly_constraint.dialog = None;
                self.open_diagnose_window(document, rel_id, rel_name)?;
                Ok(true)
            }
        }
    }

    pub(super) fn commit_relationship_recipe(
        &mut self,
        document: u64,
        recipe: AssemblyRelationshipRecipe,
        is_edit: bool,
    ) -> Result<(), String> {
        let label = if is_edit {
            "Edit Constraint"
        } else {
            "Place Constraint"
        };
        let target_occs = target_occurrences_for_recipe(&recipe);
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run(label, |snapshot, _| {
                let Some(rows) = snapshot.assembly.as_mut() else {
                    return Err(format!("document {document}: expected an assembly"));
                };
                for occ in rows.iter_mut() {
                    if let Some(existing) = occ.relationships.iter_mut().find(|r| r.id == recipe.id)
                    {
                        *existing = recipe.clone();
                    } else if target_occs.iter().any(|n| n == &occ.name) {
                        occ.relationships.push(recipe.clone());
                    }
                }
                apply_solved_transform(rows, &recipe);
                sync_wire_constraint_name(snapshot, recipe.id, &recipe.name);
                Ok::<(), String>(())
            })
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(super) fn add_rotational_joint(
        &mut self,
        document: u64,
        first: &str,
        second: &str,
        suppressed: bool,
    ) -> Result<bool, String> {
        self.create_features
            .assembly_constraint
            .next_relationship_id += 1;
        let id = self
            .create_features
            .assembly_constraint
            .next_relationship_id;
        let recipe = AssemblyRelationshipRecipe {
            id,
            name: format!("Rotational:{id}"),
            kind: AssemblyRelationshipKind::Rotational,
            plane: format!("{first} <-> {second}"),
            suppressed,
            references: vec![
                AssemblyConstraintRef::OccurrenceOriginAxis {
                    occurrence: first.to_owned(),
                    axis: "Z Axis".into(),
                },
                AssemblyConstraintRef::OccurrenceOriginAxis {
                    occurrence: second.to_owned(),
                    axis: "Z Axis".into(),
                },
            ],
            ..Default::default()
        };
        self.commit_relationship_recipe(document, recipe, false)?;
        Ok(true)
    }

    pub(super) fn seed_inconsistent_transitional(
        &mut self,
        document: u64,
        first_occ: &str,
        second_occ: &str,
    ) -> Result<bool, String> {
        self.create_features
            .assembly_constraint
            .next_relationship_id += 1;
        let id = self
            .create_features
            .assembly_constraint
            .next_relationship_id;
        let recipe = AssemblyRelationshipRecipe {
            id,
            name: "Transitional:1".into(),
            kind: AssemblyRelationshipKind::Transitional,
            plane: format!("{first_occ} Opening <-> {second_occ} Opening"),
            inconsistent: true,
            references: vec![
                AssemblyConstraintRef::OccurrenceCurvedFace {
                    occurrence: first_occ.to_owned(),
                    face_id: "OpeningFace:1".into(),
                    axis: [0.0, 0.0, 1.0],
                    center: [0.0, 0.0, 0.0],
                    radius: 5.0,
                },
                AssemblyConstraintRef::OccurrenceCurvedFace {
                    occurrence: second_occ.to_owned(),
                    face_id: "OpeningFace:2".into(),
                    axis: [0.0, 0.0, 1.0],
                    center: [20.0, 0.0, 0.0],
                    radius: 5.0,
                },
            ],
            ..Default::default()
        };
        self.commit_relationship_recipe(document, recipe, false)?;
        Ok(true)
    }

    pub(super) fn open_recover_wizard(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(recipe) = self.find_relationship(document, id)? else {
            return Ok(false);
        };
        let occs = self.occurrences_for_relationship(document, id)?;
        self.create_features.assembly_constraint.recover = Some(ActiveRecoverDraft {
            relationship_id: id,
            relationship_name: recipe.name,
            occurrences: occs,
            stage: GuiRecoverStage::Identify,
            problem_highlighted: true,
            treatment: GuiRecoverTreatment::Edit,
        });
        Ok(false)
    }

    pub(in crate::owner) fn chosen_model_edge_keys(&self, document: u64) -> Vec<Vec<u8>> {
        self.chosen_model_edges(document)
            .iter()
            .map(|e| e.key.clone())
            .collect()
    }
}

pub(super) fn target_occurrences_for_recipe(recipe: &AssemblyRelationshipRecipe) -> Vec<String> {
    let mut names = Vec::new();
    for r in &recipe.references {
        if let Some(occ) = r.occurrence_name()
            && !names.iter().any(|existing: &String| existing == occ)
        {
            names.push(occ.to_owned());
        }
    }
    names
}

pub(super) fn apply_solved_transform(
    rows: &mut [AssemblyOccurrenceRecipe],
    recipe: &AssemblyRelationshipRecipe,
) {
    let names = target_occurrences_for_recipe(recipe);
    let Some(idx) = rows
        .iter()
        .position(|occ| !occ.grounded && names.iter().any(|n| n == &occ.name))
    else {
        return;
    };
    let mut base = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    if rows[idx].transform.len() == 16 {
        base.copy_from_slice(&rows[idx].transform);
    }
    let movable_name = rows[idx].name.clone();
    let solved = solver::solve_occurrence_transform_in_assembly(rows, &base, recipe, &movable_name);
    rows[idx].transform = solved.to_vec();
}

fn sync_wire_constraint_name(
    snapshot: &mut oblikovati_model::history::DocumentSnapshot,
    id: u64,
    name: &str,
) {
    use oblikovati_model::resource::ResourceContents;
    let Some(res) = snapshot
        .resources
        .get_mut("__oblikovati_assembly_api_state__")
    else {
        return;
    };
    let ResourceContents::Utf8(json) = &mut res.contents else {
        return;
    };
    let Ok(mut root) = serde_json::from_str::<serde_json::Value>(json) else {
        return;
    };
    let Some(items) = root.get_mut("constraints").and_then(|v| v.as_array_mut()) else {
        return;
    };
    for item in items.iter_mut() {
        if item.get("id").and_then(|v| v.as_u64()) == Some(id) {
            item["name"] = serde_json::Value::String(name.to_owned());
        }
    }
    if let Ok(updated) = serde_json::to_string(&root) {
        *json = updated;
    }
}
