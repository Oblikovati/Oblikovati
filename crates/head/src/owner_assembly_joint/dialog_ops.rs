// SPDX-License-Identifier: GPL-2.0-only
//! Dialog editing, origin picking, confirmation prompts, and live preview for Assembly Joints.
use super::{ActiveJointDraft, ActiveJointPromptDraft};
use crate::owner::*;
use oblikovati_gui::{GuiAssemblyJointAction, GuiJointMode, GuiJointPromptKind};
use oblikovati_model::assembly::AssemblyRelationshipRecipe;
use oblikovati_model::assembly_constraint::AssemblyConstraintUnit;
use oblikovati_model::assembly_joint::{
    AssemblyJointType, JointOriginRef, format_joint_deg, format_joint_mm, parse_joint_expression,
    solver,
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
    pub(super) fn dispatch_joint_action(
        &mut self,
        document: u64,
        action: GuiAssemblyJointAction,
    ) -> Result<bool, String> {
        match action {
            GuiAssemblyJointAction::OpenPlace | GuiAssemblyJointAction::RepeatFrom(_) => {
                self.open_place_joint(document)
            }
            GuiAssemblyJointAction::OpenEdit(id) => self.open_edit_joint(document, id),
            GuiAssemblyJointAction::Close => {
                self.restore_joint_preview_transforms(document)?;
                self.create_features.assembly_joint.dialog = None;
                self.create_features.assembly_joint.prompt = None;
                self.create_features.assembly_joint.conflict = None;
                self.set_ready_notice();
                Ok(false)
            }
            GuiAssemblyJointAction::SelectTab(tab) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.tab = tab;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetTypeDropdownOpen(open) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.type_dropdown_open = open;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SelectType(jt) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.joint_type = jt;
                    d.type_dropdown_open = false;
                }
                self.refresh_joint_preview(document)?;
                Ok(false)
            }
            GuiAssemblyJointAction::SetActiveSelector(sel) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.active_selector = sel.min(1);
                    if d.mode != GuiJointMode::Place && sel == 0 {
                        d.first_origin = None;
                    }
                }
                Ok(false)
            }
            GuiAssemblyJointAction::PickOrigin(origin) => self.pick_joint_origin(document, origin),
            GuiAssemblyJointAction::PromptAnswer(yes) => self.answer_joint_prompt(document, yes),
            GuiAssemblyJointAction::SetGapText(text) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.gap_text = text.clone();
                    d.gap_invalid =
                        parse_joint_expression(&text, AssemblyConstraintUnit::Millimeters).is_err();
                }
                self.refresh_joint_preview(document)?;
                Ok(false)
            }
            GuiAssemblyJointAction::SetName(name) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.name_text = name;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetSuppress(suppress) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.suppress = suppress;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetAutomaticPlaying(enabled) => {
                self.create_features.assembly_joint.automatic_playing = enabled;
                Ok(false)
            }
            GuiAssemblyJointAction::ToggleConnectFlip => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.connect_flip = !d.connect_flip;
                }
                self.refresh_joint_preview(document)?;
                Ok(false)
            }
            GuiAssemblyJointAction::ToggleAlignFlip => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.align_flip = !d.align_flip;
                }
                self.refresh_joint_preview(document)?;
                Ok(false)
            }
            GuiAssemblyJointAction::AnimatePreview => Ok(false),
            GuiAssemblyJointAction::SetAngularStartChecked(chk)
            | GuiAssemblyJointAction::SetAngularEndChecked(chk) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    if !chk {
                        d.angular_cleared_in_edit = true;
                    }
                    d.limits.angular_start_enabled = chk;
                    d.limits.angular_end_enabled = chk;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetAngularStartText(text) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.angular_start_text = text.clone();
                    if let Ok(v) = parse_joint_expression(&text, AssemblyConstraintUnit::Degrees) {
                        d.limits.angular_start_deg = v;
                        d.viewport_angle_annotation = Some(format_joint_deg(v));
                    }
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetAngularEndText(text) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.angular_end_text = text.clone();
                    if let Ok(v) = parse_joint_expression(&text, AssemblyConstraintUnit::Degrees) {
                        d.limits.angular_end_deg = v;
                        d.viewport_angle_annotation = Some(format_joint_deg(v));
                    }
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetAngularCurrentText(text) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.angular_current_text = text.clone();
                    if let Ok(v) = parse_joint_expression(&text, AssemblyConstraintUnit::Degrees) {
                        d.limits.angular_current_deg = v;
                        d.viewport_angle_annotation = Some(format_joint_deg(v));
                    }
                }
                self.refresh_joint_preview(document)?;
                Ok(false)
            }
            GuiAssemblyJointAction::SetLinearStartChecked(chk) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    if !chk {
                        d.linear_cleared_in_edit = true;
                    }
                    d.limits.linear_start_enabled = chk;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetLinearEndChecked(chk) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.limits.linear_end_enabled = chk;
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetLinearStartText(text) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.linear_start_text = text.clone();
                    if let Ok(v) =
                        parse_joint_expression(&text, AssemblyConstraintUnit::Millimeters)
                    {
                        d.limits.linear_start_mm = v;
                        d.viewport_linear_annotation = Some(format_joint_mm(v));
                    }
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetLinearEndText(text) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.linear_end_text = text.clone();
                    if let Ok(v) =
                        parse_joint_expression(&text, AssemblyConstraintUnit::Millimeters)
                    {
                        d.limits.linear_end_mm = v;
                        d.viewport_linear_annotation = Some(format_joint_mm(v));
                    }
                }
                Ok(false)
            }
            GuiAssemblyJointAction::SetLinearCurrentText(text) => {
                if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
                    d.linear_current_text = text.clone();
                    if let Ok(v) =
                        parse_joint_expression(&text, AssemblyConstraintUnit::Millimeters)
                    {
                        d.limits.linear_current_mm = v;
                        d.viewport_linear_annotation = Some(format_joint_mm(v));
                    }
                }
                self.refresh_joint_preview(document)?;
                Ok(false)
            }
            other => self.dispatch_joint_commit_or_aux(document, other),
        }
    }

    fn open_place_joint(&mut self, document: u64) -> Result<bool, String> {
        self.backup_joint_preview_transforms(document)?;
        self.create_features.assembly_joint.dialog = Some(ActiveJointDraft::new_place());
        self.create_features.assembly_joint.prompt = None;
        self.create_features.assembly_joint.conflict = None;
        Ok(false)
    }

    pub(super) fn open_edit_joint(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(recipe) = self.find_joint_recipe(document, id)? else {
            return Ok(false);
        };
        self.backup_joint_preview_transforms(document)?;
        self.create_features.assembly_joint.dialog = Some(ActiveJointDraft::from_recipe(&recipe));
        self.create_features.assembly_joint.prompt = None;
        self.create_features.assembly_joint.conflict = None;
        Ok(false)
    }

    fn pick_joint_origin(&mut self, document: u64, origin: JointOriginRef) -> Result<bool, String> {
        let (selector, mode, first_occ, joint_type) = {
            let Some(d) = self.create_features.assembly_joint.dialog.as_ref() else {
                return Ok(false);
            };
            (
                d.active_selector,
                d.mode,
                d.first_origin.as_ref().map(|o| o.occurrence.clone()),
                d.joint_type,
            )
        };
        let (is_grounded, already_connected) = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|e| e.to_string())?;
            let rows = session.snapshot().assembly.as_deref().unwrap_or(&[]);
            let grounded = rows
                .iter()
                .find(|o| o.name == origin.occurrence)
                .is_some_and(|o| o.grounded);
            let existing: Vec<AssemblyRelationshipRecipe> = rows
                .iter()
                .flat_map(|o| o.relationships.iter().cloned())
                .collect();
            let ignore_id = match mode {
                GuiJointMode::Edit(id) => Some(id),
                GuiJointMode::Place => None,
            };
            let connected = first_occ.as_deref().is_some_and(|f| {
                solver::has_existing_joint_between(&existing, f, &origin.occurrence, ignore_id)
            });
            (grounded, connected)
        };

        if selector == 0
            && mode == GuiJointMode::Place
            && is_grounded
            && joint_type != AssemblyJointType::Automatic
        {
            self.create_features.assembly_joint.prompt = Some(ActiveJointPromptDraft {
                kind: GuiJointPromptKind::GroundedFirstComponent,
                message: "A grounded component is selected to move. Do you want to continue?"
                    .into(),
                pending_origin: origin,
            });
            return Ok(false);
        }
        if selector == 1 && mode == GuiJointMode::Place && already_connected {
            self.create_features.assembly_joint.prompt = Some(ActiveJointPromptDraft {
                kind: GuiJointPromptKind::AlreadyConnected,
                message: "The selected components already have a joint that can be edited to change alignment. Adding another joint may create a conflict. Continue?".into(),
                pending_origin: origin,
            });
            return Ok(false);
        }
        self.apply_picked_origin(document, origin)
    }

    fn answer_joint_prompt(&mut self, document: u64, yes: bool) -> Result<bool, String> {
        let Some(prompt) = self.create_features.assembly_joint.prompt.take() else {
            return Ok(false);
        };
        if yes {
            return self.apply_picked_origin(document, prompt.pending_origin);
        }
        Ok(false)
    }

    fn apply_picked_origin(
        &mut self,
        document: u64,
        origin: JointOriginRef,
    ) -> Result<bool, String> {
        if let Some(d) = self.create_features.assembly_joint.dialog.as_mut() {
            if d.active_selector == 0 {
                d.first_origin = Some(origin);
                if d.second_origin.is_none() {
                    d.active_selector = 1;
                }
            } else {
                d.second_origin = Some(origin);
            }
            if d.both_origins_selected() && d.joint_type == AssemblyJointType::Automatic {
                d.joint_type = AssemblyJointType::Rigid;
            }
        }
        self.refresh_joint_preview(document)?;
        Ok(false)
    }

    pub(super) fn backup_joint_preview_transforms(&mut self, document: u64) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?;
        let mut map = std::collections::BTreeMap::new();
        if let Some(rows) = session.snapshot().assembly.as_ref() {
            for occ in rows {
                map.insert(occ.name.clone(), occ.transform.clone());
            }
        }
        self.create_features.assembly_joint.preview_transforms = map;
        Ok(())
    }

    pub(super) fn restore_joint_preview_transforms(
        &mut self,
        _document: u64,
    ) -> Result<(), String> {
        self.create_features
            .assembly_joint
            .preview_transforms
            .clear();
        Ok(())
    }

    pub(super) fn refresh_joint_preview(&mut self, document: u64) -> Result<(), String> {
        let Some(d) = self.create_features.assembly_joint.dialog.as_ref() else {
            return Ok(());
        };
        if !d.both_origins_selected() {
            return Ok(());
        }
        let recipe = d.build_recipe(0, None, 0);
        self.preview_joint_recipe(document, &recipe)
    }

    pub(super) fn preview_joint_recipe(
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
        super::commit::apply_joint_transform_to_rows(&mut rows, recipe);
        self.create_features
            .assembly_joint
            .preview_transforms
            .clear();
        for occ in rows {
            self.create_features
                .assembly_joint
                .preview_transforms
                .insert(occ.name, occ.transform);
        }
        Ok(())
    }
}
