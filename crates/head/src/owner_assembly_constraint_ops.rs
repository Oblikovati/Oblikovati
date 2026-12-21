// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner command dispatch and undoable document mutations for Assembly Constraints.
use super::owner_assembly_constraint::{ActiveConflictDraft, ActiveConstraintDraft};
use super::owner_assembly_constraint_view::build_gui_state;
use super::*;
use oblikovati_gui::{
    GuiAssemblyConstraintAction, GuiAssemblyConstraintMode, GuiAssemblyConstraintState,
    GuiConflictKind,
};
use oblikovati_model::assembly_constraint::{
    AssemblyConstraintTab, AssemblyWorkPlane, LimitViolationField, format_constraint_value,
    parse_constraint_expression,
};

impl_desktop_owner! {
    pub(in crate::owner) fn gui_assembly_constraint_state(
        &self,
        document: u64,
    ) -> Option<GuiAssemblyConstraintState> {
        let session = self.files.workspace().session(document).ok()?;
        let rows = session.snapshot().assembly.as_ref()?;
        Some(build_gui_state(
            &self.files,
            &self.create_features.assembly_constraint,
            document,
            rows,
        ))
    }

    pub(in crate::owner) fn assembly_constraint_command(
        &mut self,
        action: GuiAssemblyConstraintAction,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        if self.create_features.assembly_constraint.document != Some(document) {
            let expanded = self.create_features.assembly_constraint.session_expanded;
            self.create_features.assembly_constraint = Default::default();
            self.create_features.assembly_constraint.document = Some(document);
            self.create_features.assembly_constraint.session_expanded = expanded;
        }
        match action {
            GuiAssemblyConstraintAction::OpenPlace => {
                self.restore_constraint_preview(document)?;
                self.create_features.assembly_constraint.dialog =
                    Some(ActiveConstraintDraft::new_place());
                self.create_features.assembly_constraint.conflict = None;
                self.command_notice = None;
                Ok(false)
            }
            GuiAssemblyConstraintAction::OpenEdit(id) => self.open_edit_constraint(document, id),
            GuiAssemblyConstraintAction::RepeatFrom(_) => {
                self.restore_constraint_preview(document)?;
                self.create_features.assembly_constraint.dialog =
                    Some(ActiveConstraintDraft::new_place());
                self.command_notice = None;
                Ok(false)
            }
            GuiAssemblyConstraintAction::Close => {
                self.restore_constraint_preview(document)?;
                self.create_features.assembly_constraint.dialog = None;
                self.create_features.assembly_constraint.conflict = None;
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiAssemblyConstraintAction::SelectTab(tab) => {
                self.restore_constraint_preview(document)?;
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.reset_for_type(tab, 0);
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::SelectType(type_index) => {
                self.restore_constraint_preview(document)?;
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    let tab = d.tab;
                    d.reset_for_type(tab, type_index);
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::SelectSolution(solution) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    let prev_sol = d.solution;
                    d.solution = solution;
                    if d.tab == AssemblyConstraintTab::Assembly && d.type_index == 1 {
                        if solution == 2
                            && d.first_ref.is_some()
                            && !d.second_refs.is_empty()
                            && d.third_ref.is_none()
                        {
                            d.active_selector = 2;
                        } else if solution == 0 && prev_sol == 2 {
                            d.third_ref = None;
                            d.active_selector = 0;
                        } else if solution == 1 && prev_sol == 0 {
                            d.max_enabled = false;
                            d.min_enabled = false;
                        }
                    }
                }
                self.apply_constraint_preview(document)?;
                Ok(true)
            }
            GuiAssemblyConstraintAction::SetActiveSelector(idx) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.active_selector = idx;
                    if matches!(d.mode, GuiAssemblyConstraintMode::Edit(_)) {
                        match idx {
                            1 => d.second_refs.clear(),
                            2 => d.third_ref = None,
                            _ => {}
                        }
                    }
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetMultiselect(enabled) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.multiselect = enabled;
                    if enabled {
                        d.active_selector = 1;
                    }
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetValueText(text) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.value_text = text;
                    d.value_invalid = false;
                    d.last_edited_limit = Some(LimitViolationField::Value);
                }
                self.apply_constraint_preview(document)?;
                Ok(true)
            }
            GuiAssemblyConstraintAction::SetName(name) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.name_text = name;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetSuppress(suppressed) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.suppress = suppressed;
                }
                if suppressed {
                    self.restore_constraint_preview(document)?;
                } else {
                    self.apply_constraint_preview(document)?;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetPreview(preview) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.preview = preview;
                }
                if preview {
                    self.apply_constraint_preview(document)?;
                } else {
                    self.restore_constraint_preview(document)?;
                }
                Ok(true)
            }
            GuiAssemblyConstraintAction::SetExpanded(expanded) => {
                self.create_features.assembly_constraint.session_expanded = expanded;
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetUseResting(use_resting) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.use_resting = use_resting;
                    d.refresh_resting_validity();
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetMaxEnabled(enabled) => {
                self.toggle_limit_flag(true, enabled);
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetMaxText(text) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.max_text = text;
                    d.max_invalid = false;
                    d.last_edited_limit = Some(LimitViolationField::Maximum);
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetMinEnabled(enabled) => {
                self.toggle_limit_flag(false, enabled);
                Ok(false)
            }
            GuiAssemblyConstraintAction::SetMinText(text) => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.min_text = text;
                    d.min_invalid = false;
                    d.last_edited_limit = Some(LimitViolationField::Minimum);
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::PickReference(reference) => {
                let accepted = self
                    .create_features
                    .assembly_constraint
                    .dialog
                    .as_mut()
                    .is_some_and(|d| d.pick_reference(reference));
                if accepted {
                    self.apply_constraint_preview(document)?;
                }
                Ok(accepted)
            }
            GuiAssemblyConstraintAction::Apply => self.submit_constraint_dialog(document, false),
            GuiAssemblyConstraintAction::Accept => self.submit_constraint_dialog(document, true),
            GuiAssemblyConstraintAction::AcknowledgeWarning => {
                if let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() {
                    d.warning = None;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::ConflictChoice(choice) => {
                self.handle_conflict_choice(document, choice)
            }
            GuiAssemblyConstraintAction::SetSuppressed { id, suppressed } => {
                self.set_relationship_suppressed(document, id, suppressed)
            }
            GuiAssemblyConstraintAction::ToggleVisibility(id) => {
                self.toggle_relationship_flag(document, id, true)
            }
            GuiAssemblyConstraintAction::ToggleLockRotation(id) => {
                self.toggle_relationship_flag(document, id, false)
            }
            GuiAssemblyConstraintAction::OtherHalf {
                id,
                from_occurrence,
            } => self.navigate_other_half(document, id, from_occurrence.as_deref()),
            GuiAssemblyConstraintAction::Delete(id) => self.delete_relationship(document, id),
            GuiAssemblyConstraintAction::AddWorkPlane {
                base_plane,
                offset_mm,
            } => {
                let idx = self.create_features.assembly_constraint.work_planes.len() + 1;
                self.create_features
                    .assembly_constraint
                    .work_planes
                    .push(AssemblyWorkPlane {
                        name: format!("Work Plane{idx}"),
                        base_plane,
                        offset_mm,
                    });
                Ok(true)
            }
            GuiAssemblyConstraintAction::AddRotationalJoint {
                first,
                second,
                suppressed,
            } => self.add_rotational_joint(document, &first, &second, suppressed),
            GuiAssemblyConstraintAction::SeedInconsistentTransitional {
                first_occ,
                second_occ,
            } => self.seed_inconsistent_transitional(document, &first_occ, &second_occ),
            other => self.assembly_constraint_auxiliary_command(document, other),
        }
    }

    fn toggle_limit_flag(&mut self, is_max: bool, enabled: bool) {
        let Some(d) = self.create_features.assembly_constraint.dialog.as_mut() else {
            return;
        };
        let paired_angle =
            d.tab == AssemblyConstraintTab::Assembly && d.type_index == 1 && d.solution == 1;
        let is_edit = matches!(d.mode, GuiAssemblyConstraintMode::Edit(_));
        let unit = d.unit();
        let current_val = parse_constraint_expression(&d.value_text, unit).unwrap_or(0.0);
        if is_max {
            if enabled && is_edit && !d.max_enabled {
                let prev = parse_constraint_expression(&d.max_text, unit).unwrap_or(0.0);
                if prev.abs() < 1e-9 && current_val.abs() > 1e-9 {
                    d.max_text = format_constraint_value(current_val, unit);
                }
            }
            d.max_enabled = enabled;
            if paired_angle && enabled {
                d.min_enabled = true;
            }
        } else {
            if enabled && is_edit && !d.min_enabled {
                let prev = parse_constraint_expression(&d.min_text, unit).unwrap_or(0.0);
                if prev.abs() < 1e-9 && current_val.abs() > 1e-9 {
                    d.min_text = format_constraint_value(current_val, unit);
                }
            }
            d.min_enabled = enabled;
            if paired_angle && !enabled {
                d.max_enabled = false;
            }
        }
        d.refresh_resting_validity();
    }

    pub(super) fn open_edit_constraint(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(recipe) = self.find_relationship(document, id)? else {
            return Ok(false);
        };
        self.restore_constraint_preview(document)?;
        self.create_features.assembly_constraint.dialog =
            Some(ActiveConstraintDraft::from_recipe(&recipe));
        self.create_features.assembly_constraint.conflict = None;
        for occ in self.cloned_assembly_rows(document)? {
            if occ.transform.len() == 16 {
                let mut m = [0.0; 16];
                m.copy_from_slice(&occ.transform);
                self.create_features
                    .assembly_constraint
                    .preview_transforms
                    .insert(occ.name, m);
            }
        }
        Ok(false)
    }

    fn set_relationship_suppressed(
        &mut self,
        document: u64,
        id: u64,
        suppressed: bool,
    ) -> Result<bool, String> {
        let Some(mut recipe) = self.find_relationship(document, id)? else {
            return Ok(false);
        };
        if !suppressed && recipe.inconsistent {
            self.create_features.assembly_constraint.conflict = Some(ActiveConflictDraft {
                kind: GuiConflictKind::UnsuppressInconsistent,
                message: "The assembly cannot be solved because the relationship conflicts with existing relationships.".into(),
                unsuppress_id: Some(id),
                pending_recipes: vec![],
            });
            return Ok(false);
        }
        recipe.suppressed = suppressed;
        self.commit_relationship_recipe(document, recipe, true)?;
        Ok(true)
    }

    fn toggle_relationship_flag(
        &mut self,
        document: u64,
        id: u64,
        is_visibility: bool,
    ) -> Result<bool, String> {
        let Some(mut recipe) = self.find_relationship(document, id)? else {
            return Ok(false);
        };
        if is_visibility {
            recipe.visible = !recipe.visible;
        } else {
            recipe.lock_rotation = !recipe.lock_rotation;
        }
        self.commit_relationship_recipe(document, recipe, true)?;
        Ok(true)
    }

    pub(in crate::owner) fn navigate_other_half(
        &mut self,
        document: u64,
        id: u64,
        from_occurrence: Option<&str>,
    ) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        let Some(rows) = session.snapshot().assembly.as_ref() else {
            return Ok(false);
        };
        let occs: Vec<String> = rows
            .iter()
            .filter(|occ| occ.relationships.iter().any(|r| r.id == id))
            .map(|occ| occ.name.clone())
            .collect();
        for name in &occs {
            if !self
                .create_features
                .assembly_constraint
                .expanded_occurrences
                .contains(name)
            {
                self.create_features
                    .assembly_constraint
                    .expanded_occurrences
                    .push(name.clone());
            }
        }
        let target = match from_occurrence {
            Some(current) => occs
                .iter()
                .find(|name| name.as_str() != current)
                .or_else(|| occs.first())
                .cloned(),
            None => occs.last().cloned(),
        };
        self.create_features
            .assembly_constraint
            .selected_relationship = Some((id, target));
        Ok(true)
    }

    fn delete_relationship(&mut self, document: u64, id: u64) -> Result<bool, String> {
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Delete Relationship", |snapshot, _| {
                if let Some(rows) = snapshot.assembly.as_mut() {
                    for occ in rows.iter_mut() {
                        occ.relationships.retain(|r| r.id != id);
                    }
                }
                Ok::<(), String>(())
            })
            .map_err(|e| e.to_string())?;
        Ok(true)
    }

    pub(in crate::owner) fn pick_assembly_constraint_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if self.create_features.assembly_constraint.dialog.is_none() {
            return Ok(None);
        }
        let hits = self
            .part_scenes
            .occurrences_on_line(&mut self.files, document, line)
            .unwrap_or_default();
        let hit_names: Vec<String> = self
            .resolve_candidate_names(document, &hits)?
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        let Some(candidate) = self.build_picked_constraint_ref(document, &hit_names, line)? else {
            return Ok(Some(false));
        };
        let accepted = self.assembly_constraint_command(
            GuiAssemblyConstraintAction::PickReference(candidate),
        )?;
        Ok(Some(accepted))
    }

    fn build_picked_constraint_ref(
        &self,
        document: u64,
        hit_names: &[String],
        line: [[f64; 3]; 2],
    ) -> Result<Option<oblikovati_model::assembly_constraint::AssemblyConstraintRef>, String> {
        use super::owner_assembly_constraint_view::{
            build_viewport_constraint_ref, resolve_viewport_pick_occurrence,
        };
        let d = self
            .create_features
            .assembly_constraint
            .dialog
            .as_ref()
            .ok_or("expected active constraint dialog")?;
        let rows = self.cloned_assembly_rows(document)?;
        let curved = self.occurrence_curved_flags(document, &rows);
        let Some((occ, origin, has_curved)) =
            resolve_viewport_pick_occurrence(&rows, &curved, hit_names, d, line)
        else {
            return Ok(None);
        };
        Ok(Some(build_viewport_constraint_ref(
            d,
            occ.to_owned(),
            origin,
            has_curved,
        )))
    }

    fn occurrence_curved_flags(
        &self,
        doc: u64,
        rows: &[oblikovati_model::assembly::AssemblyOccurrenceRecipe],
    ) -> Vec<bool> {
        use super::owner_assembly_constraint_view::component_has_curved_geometry;
        rows.iter()
            .map(|o| {
                self.files
                    .document_reference(doc, &o.component)
                    .and_then(|cid| self.files.workspace().session(cid).ok())
                    .is_some_and(|s| component_has_curved_geometry(s.snapshot()))
            })
            .collect()
    }
}
