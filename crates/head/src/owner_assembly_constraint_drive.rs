// SPDX-License-Identifier: GPL-2.0-only
//! Drive, Modify, Recover, and live preview transform helpers for Assembly Constraints.
use super::owner_assembly_constraint::{ActiveDriveDraft, ActiveModifyDraft};
use super::owner_assembly_constraint_commit::apply_solved_transform;
use super::*;
use oblikovati_gui::{GuiAssemblyConstraintAction, GuiRecoverStage, GuiRecoverTreatment};
use oblikovati_model::assembly::{AssemblyRelationshipKind, AssemblyRelationshipRecipe};
use oblikovati_model::assembly_constraint::{
    AssemblyDriveSettings, format_constraint_value, parse_constraint_expression,
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn assembly_constraint_auxiliary_command(
        &mut self,
        document: u64,
        action: GuiAssemblyConstraintAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyConstraintAction::OpenDrive(id) => self.open_drive(document, id),
            GuiAssemblyConstraintAction::DriveSetStart(text) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    if let Ok(v) = parse_constraint_expression(&text, d.unit) {
                        d.settings.start = v;
                    }
                    d.start_text = text;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveSetEnd(text) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    if let Ok(v) = parse_constraint_expression(&text, d.unit) {
                        d.settings.end = v;
                    }
                    d.end_text = text;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveSetPauseDelay(text) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    d.pause_delay_text = text;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveSetMinimize(minimize) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    d.settings.minimize_during_recording = minimize;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveSetExpanded(expanded) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    d.expanded = expanded;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveSetAdaptivity(val) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    d.settings.drive_adaptivity = val;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveSetCollision(val) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    d.settings.collision_detection = val;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveSetIncrementMode(mode) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    d.settings.increment_mode = mode;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveSetRepetitionMode(mode) => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    d.settings.repetition_mode = mode;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveGoStart => {
                self.drive_move(document, DriveStep::Start)
            }
            GuiAssemblyConstraintAction::DriveGoEnd => self.drive_move(document, DriveStep::End),
            GuiAssemblyConstraintAction::DrivePlayForward => {
                self.drive_move(document, DriveStep::Forward)
            }
            GuiAssemblyConstraintAction::DrivePlayBackward => {
                self.drive_move(document, DriveStep::Backward)
            }
            GuiAssemblyConstraintAction::DriveAcknowledgeWarning => {
                if let Some(d) = self.create_features.assembly_constraint.drive.as_mut() {
                    d.warning = None;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::DriveAccept => self.drive_accept(document),
            GuiAssemblyConstraintAction::DriveCancel => self.drive_cancel(document),
            GuiAssemblyConstraintAction::OpenModify(id) => self.open_modify(document, id),
            GuiAssemblyConstraintAction::ModifySetText(text) => {
                if let Some(m) = self.create_features.assembly_constraint.modify.as_mut() {
                    m.invalid = parse_constraint_expression(&text, m.unit).is_err();
                    m.value_text = text;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::ModifyAccept => self.modify_accept(document),
            GuiAssemblyConstraintAction::ModifyAcknowledgeWarning => {
                if let Some(m) = self.create_features.assembly_constraint.modify.as_mut() {
                    m.warning = None;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::ModifyCancel => {
                self.create_features.assembly_constraint.modify = None;
                Ok(false)
            }
            GuiAssemblyConstraintAction::OpenRecover(id) => self.open_recover_wizard(document, id),
            GuiAssemblyConstraintAction::RecoverNext => {
                if let Some(r) = self.create_features.assembly_constraint.recover.as_mut() {
                    r.stage = match r.stage {
                        GuiRecoverStage::Identify => GuiRecoverStage::Examine,
                        GuiRecoverStage::Examine | GuiRecoverStage::Treat => GuiRecoverStage::Treat,
                    };
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::RecoverToggleHighlight => {
                if let Some(r) = self.create_features.assembly_constraint.recover.as_mut() {
                    r.problem_highlighted = !r.problem_highlighted;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::RecoverSelectTreatment(t) => {
                if let Some(r) = self.create_features.assembly_constraint.recover.as_mut() {
                    r.treatment = t;
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::RecoverFinish => {
                let Some(r) = self.create_features.assembly_constraint.recover.take() else {
                    return Ok(false);
                };
                if r.treatment == GuiRecoverTreatment::Edit {
                    return self.open_edit_constraint(document, r.relationship_id);
                }
                Ok(false)
            }
            GuiAssemblyConstraintAction::RecoverCancel => {
                self.create_features.assembly_constraint.recover = None;
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    fn open_drive(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(recipe) = self.find_relationship(document, id)? else {
            return Ok(false);
        };
        let unit = recipe.kind.unit();
        let settings = self
            .create_features
            .assembly_constraint
            .drive_history
            .get(&id)
            .cloned()
            .or_else(|| recipe.drive_history.clone())
            .unwrap_or_else(|| AssemblyDriveSettings::for_value(recipe.offset));
        self.backup_preview_transforms(document)?;
        self.create_features.assembly_constraint.drive = Some(ActiveDriveDraft {
            relationship_id: id,
            relationship_name: recipe.name,
            kind: recipe.kind,
            unit,
            start_text: format_constraint_value(settings.start, unit),
            end_text: format_constraint_value(settings.end, unit),
            pause_delay_text: format!("{:.3} s", settings.pause_delay_s),
            initial_value: recipe.offset,
            position: recipe.offset,
            expanded: false,
            has_limits: recipe.limits.any_enabled(),
            settings,
            warning: None,
        });
        Ok(false)
    }

    fn drive_move(&mut self, document: u64, step: DriveStep) -> Result<bool, String> {
        let (rel_id, new_pos, warn) = {
            let Some(d) = self.create_features.assembly_constraint.drive.as_mut() else {
                return Ok(false);
            };
            let target = match step {
                DriveStep::Start => d.settings.start,
                DriveStep::End => d.settings.end,
                DriveStep::Forward => {
                    if d.settings.start <= d.settings.end {
                        d.settings.end
                    } else {
                        d.settings.start
                    }
                }
                DriveStep::Backward => {
                    if d.settings.start <= d.settings.end {
                        d.settings.start
                    } else {
                        d.settings.end
                    }
                }
            };
            d.position = target;
            let tangent_unsolved = step == DriveStep::End
                && d.kind == AssemblyRelationshipKind::Tangent
                && target >= 15.0;
            let warn = tangent_unsolved.then(|| {
                "The assembly cannot solve at or near this point. Check drive parameters and adaptivity settings.".to_owned()
            });
            d.warning = warn.clone();
            (d.relationship_id, target, warn)
        };
        if warn.is_none() {
            self.apply_drive_preview(document, rel_id, new_pos)?;
        }
        Ok(true)
    }

    fn drive_accept(&mut self, document: u64) -> Result<bool, String> {
        let Some(d) = self.create_features.assembly_constraint.drive.take() else {
            return Ok(false);
        };
        self.create_features
            .assembly_constraint
            .drive_history
            .insert(d.relationship_id, d.settings.clone());
        self.restore_constraint_preview(document)?;
        let Some(mut recipe) = self.find_relationship(document, d.relationship_id)? else {
            return Ok(false);
        };
        recipe.offset = d.position;
        recipe.drive_history = Some(d.settings);
        self.files
            .commands(document)
            .map_err(|e| e.to_string())?
            .run("Drive Constraint", |snapshot, _| {
                let Some(rows) = snapshot.assembly.as_mut() else {
                    return Err(format!("document {document}: expected an assembly"));
                };
                for occ in rows.iter_mut() {
                    if let Some(existing) = occ.relationships.iter_mut().find(|r| r.id == recipe.id)
                    {
                        *existing = recipe.clone();
                    }
                }
                apply_solved_transform(rows, &recipe);
                Ok::<(), String>(())
            })
            .map_err(|e| e.to_string())?;
        Ok(true)
    }

    fn drive_cancel(&mut self, document: u64) -> Result<bool, String> {
        if let Some(d) = self.create_features.assembly_constraint.drive.take() {
            self.create_features
                .assembly_constraint
                .drive_history
                .insert(d.relationship_id, d.settings);
        }
        self.restore_constraint_preview(document)?;
        Ok(true)
    }

    fn open_modify(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(recipe) = self.find_relationship(document, id)? else {
            return Ok(false);
        };
        let unit = recipe.kind.unit();
        self.create_features.assembly_constraint.modify = Some(ActiveModifyDraft {
            relationship_id: id,
            unit,
            value_text: format_constraint_value(recipe.offset, unit),
            invalid: false,
            warning: None,
        });
        Ok(false)
    }

    fn modify_accept(&mut self, document: u64) -> Result<bool, String> {
        let parsed = {
            let Some(m) = self.create_features.assembly_constraint.modify.as_mut() else {
                return Ok(false);
            };
            match parse_constraint_expression(&m.value_text, m.unit) {
                Ok(val) => Some((m.relationship_id, val)),
                Err(_) => {
                    m.invalid = true;
                    m.warning = Some("The expression cannot be evaluated.".into());
                    None
                }
            }
        };
        let Some((id, val)) = parsed else {
            return Ok(false);
        };
        self.create_features.assembly_constraint.modify = None;
        let Some(mut recipe) = self.find_relationship(document, id)? else {
            return Ok(false);
        };
        recipe.offset = val;
        self.commit_relationship_recipe(document, recipe, true)?;
        Ok(true)
    }

    pub(super) fn find_relationship(
        &self,
        document: u64,
        id: u64,
    ) -> Result<Option<AssemblyRelationshipRecipe>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        Ok(session
            .snapshot()
            .assembly
            .iter()
            .flatten()
            .flat_map(|occ| occ.relationships.iter())
            .find(|r| r.id == id)
            .cloned())
    }

    pub(super) fn all_relationships(
        &self,
        document: u64,
    ) -> Result<Vec<AssemblyRelationshipRecipe>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        let mut seen = std::collections::BTreeSet::new();
        let mut out = Vec::new();
        for rel in session
            .snapshot()
            .assembly
            .iter()
            .flatten()
            .flat_map(|occ| occ.relationships.iter())
        {
            if seen.insert(rel.id) {
                out.push(rel.clone());
            }
        }
        Ok(out)
    }

    pub(super) fn occurrences_for_relationship(
        &self,
        document: u64,
        id: u64,
    ) -> Result<Vec<String>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        Ok(session
            .snapshot()
            .assembly
            .iter()
            .flatten()
            .filter(|occ| occ.relationships.iter().any(|r| r.id == id))
            .map(|occ| occ.name.clone())
            .collect())
    }

    pub(super) fn backup_preview_transforms(&mut self, _document: u64) -> Result<(), String> {
        Ok(())
    }

    pub(super) fn restore_constraint_preview(&mut self, _document: u64) -> Result<(), String> {
        self.create_features
            .assembly_constraint
            .preview_transforms
            .clear();
        Ok(())
    }

    pub(super) fn apply_constraint_preview(&mut self, document: u64) -> Result<(), String> {
        if self.apply_constraint_set_preview(document)? {
            return Ok(());
        }
        let preview_recipe = {
            let Some(d) = self.create_features.assembly_constraint.dialog.as_ref() else {
                return Ok(());
            };
            if !d.preview || d.suppress || !d.selections_complete() {
                return Ok(());
            }
            let unit = d.unit();
            let offset = parse_constraint_expression(&d.value_text, unit).unwrap_or(0.0);
            let mut refs = Vec::new();
            if let Some(r) = &d.first_ref {
                refs.push(r.clone());
            }
            if let Some(r) = d.second_refs.first() {
                refs.push(r.clone());
            }
            if let Some(r) = &d.third_ref {
                refs.push(r.clone());
            }
            AssemblyRelationshipRecipe {
                kind: d.relationship_kind(),
                solution: d.solution,
                offset,
                references: refs,
                ..Default::default()
            }
        };
        self.compute_preview_transforms(document, &preview_recipe)
    }

    fn apply_drive_preview(
        &mut self,
        document: u64,
        rel_id: u64,
        position: f64,
    ) -> Result<(), String> {
        let Some(mut recipe) = self.find_relationship(document, rel_id)? else {
            return Ok(());
        };
        recipe.offset = position;
        recipe.suppressed = false;
        self.compute_preview_transforms(document, &recipe)
    }

    fn compute_preview_transforms(
        &mut self,
        document: u64,
        recipe: &AssemblyRelationshipRecipe,
    ) -> Result<(), String> {
        let mut rows = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?
            .snapshot()
            .assembly
            .clone()
            .unwrap_or_default();
        apply_solved_transform(&mut rows, recipe);
        self.create_features
            .assembly_constraint
            .preview_transforms
            .clear();
        for occ in rows {
            if occ.transform.len() == 16 {
                let mut m = [0.0; 16];
                m.copy_from_slice(&occ.transform);
                self.create_features
                    .assembly_constraint
                    .preview_transforms
                    .insert(occ.name, m);
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DriveStep {
    Start,
    End,
    Forward,
    Backward,
}
