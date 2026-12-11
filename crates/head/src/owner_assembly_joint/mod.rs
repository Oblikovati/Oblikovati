// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state machine and GUI projection for Assembly Joints.
mod browser_ops;
mod commit;
mod dialog_ops;
mod drive_modify;

use crate::owner::*;
use browser_ops::{drive_snapshot, modify_snapshot};
use oblikovati_gui::{
    GuiAssemblyJointAction, GuiAssemblyJointState, GuiJointConflictKind, GuiJointConflictSnapshot,
    GuiJointDiagnoseSnapshot, GuiJointDialogSnapshot, GuiJointMode, GuiJointPromptKind,
    GuiJointPromptSnapshot,
};
use oblikovati_model::assembly::{AssemblyOccurrenceRecipe, AssemblyRelationshipRecipe};
use oblikovati_model::assembly_constraint::{
    AssemblyConstraintUnit, DriveIncrementMode, DriveRepetitionMode,
};
use oblikovati_model::assembly_joint::{
    AssemblyJointDriveMemory, AssemblyJointLimits, AssemblyJointRecipe, AssemblyJointType,
    JointDialogTab, JointDriveParameter, JointOriginRef, format_joint_deg, format_joint_mm,
    parse_joint_expression,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub(super) struct ActiveJointDraft {
    pub(super) mode: GuiJointMode,
    pub(super) tab: JointDialogTab,
    pub(super) joint_type: AssemblyJointType,
    pub(super) type_dropdown_open: bool,
    pub(super) gap_text: String,
    pub(super) gap_invalid: bool,
    pub(super) name_text: String,
    pub(super) suppress: bool,
    pub(super) active_selector: u8,
    pub(super) first_origin: Option<JointOriginRef>,
    pub(super) second_origin: Option<JointOriginRef>,
    pub(super) connect_flip: bool,
    pub(super) align_flip: bool,
    pub(super) limits: AssemblyJointLimits,
    pub(super) angular_start_text: String,
    pub(super) angular_end_text: String,
    pub(super) angular_current_text: String,
    pub(super) linear_start_text: String,
    pub(super) linear_end_text: String,
    pub(super) linear_current_text: String,
    pub(super) viewport_angle_annotation: Option<String>,
    pub(super) viewport_linear_annotation: Option<String>,
    pub(super) locked: bool,
    pub(super) protected: bool,
    pub(super) visible: bool,
    pub(super) angular_cleared_in_edit: bool,
    pub(super) linear_cleared_in_edit: bool,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveJointDriveDraft {
    pub(super) relationship_id: u64,
    pub(super) relationship_name: String,
    pub(super) joint_type: AssemblyJointType,
    pub(super) available_parameters: Vec<JointDriveParameter>,
    pub(super) selected_parameter: JointDriveParameter,
    pub(super) start_value: f64,
    pub(super) end_value: f64,
    pub(super) start_text: String,
    pub(super) end_text: String,
    pub(super) position_value: f64,
    pub(super) pause_delay_text: String,
    pub(super) minimize_during_recording: bool,
    pub(super) expanded: bool,
    pub(super) drive_adaptivity: bool,
    pub(super) collision_detection: bool,
    pub(super) increment_mode: DriveIncrementMode,
    pub(super) increment_value_text: String,
    pub(super) increment_steps_text: String,
    pub(super) repetition_mode: DriveRepetitionMode,
    pub(super) repetition_value_text: String,
    pub(super) avi_rate_text: String,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveJointModifyDraft {
    pub(super) relationship_id: u64,
    pub(super) joint_type: AssemblyJointType,
    pub(super) gap_text: String,
    pub(super) gap_value: f64,
    pub(super) gap_invalid: bool,
    pub(super) angular_text: String,
    pub(super) angular_value: f64,
    pub(super) angular_invalid: bool,
    pub(super) linear_text: String,
    pub(super) linear_value: f64,
    pub(super) linear_invalid: bool,
    pub(super) options_menu_open: bool,
    pub(super) pin_position: bool,
    pub(super) auto_fade: bool,
    pub(super) viewport_angular_annotation: Option<String>,
    pub(super) viewport_linear_annotation: Option<String>,
    pub(super) limits: AssemblyJointLimits,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveJointPromptDraft {
    pub(super) kind: GuiJointPromptKind,
    pub(super) message: String,
    pub(super) pending_origin: JointOriginRef,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveJointConflictDraft {
    pub(super) kind: GuiJointConflictKind,
    pub(super) message: String,
    pub(super) pending_recipe: Option<AssemblyRelationshipRecipe>,
    pub(super) close_after_commit: bool,
    pub(super) from_modify: bool,
    pub(super) target_id: Option<u64>,
}

#[derive(Clone, Debug)]
pub(super) struct ActiveJointDiagnoseDraft {
    pub(super) relationship_id: u64,
    pub(super) relationship_name: String,
    pub(super) display_only_conflicting: bool,
    pub(super) all_entries: Vec<(String, String)>,
    pub(super) conflicting_entries: Vec<(String, String)>,
}

pub(in crate::owner) struct AssemblyJointOwnerState {
    pub(super) document: Option<u64>,
    pub(super) automatic_playing: bool,
    pub(super) dialog: Option<ActiveJointDraft>,
    pub(super) drive: Option<ActiveJointDriveDraft>,
    pub(super) modify: Option<ActiveJointModifyDraft>,
    pub(super) prompt: Option<ActiveJointPromptDraft>,
    pub(super) conflict: Option<ActiveJointConflictDraft>,
    pub(super) diagnose: Option<ActiveJointDiagnoseDraft>,
    pub(super) tooltip_hovered: bool,
    pub(super) drive_memory: BTreeMap<u64, AssemblyJointDriveMemory>,
    pub(super) preview_transforms: BTreeMap<String, Vec<f64>>,
}

impl Default for AssemblyJointOwnerState {
    fn default() -> Self {
        Self {
            document: None,
            automatic_playing: true,
            dialog: None,
            drive: None,
            modify: None,
            prompt: None,
            conflict: None,
            diagnose: None,
            tooltip_hovered: false,
            drive_memory: BTreeMap::new(),
            preview_transforms: BTreeMap::new(),
        }
    }
}

impl ActiveJointDraft {
    pub(super) fn new_place() -> Self {
        Self {
            mode: GuiJointMode::Place,
            tab: JointDialogTab::Joint,
            joint_type: AssemblyJointType::Automatic,
            type_dropdown_open: false,
            gap_text: format_joint_mm(0.0),
            gap_invalid: false,
            name_text: String::new(),
            suppress: false,
            active_selector: 0,
            first_origin: None,
            second_origin: None,
            connect_flip: false,
            align_flip: false,
            limits: AssemblyJointLimits::default(),
            angular_start_text: format_joint_deg(0.0),
            angular_end_text: format_joint_deg(0.0),
            angular_current_text: format_joint_deg(0.0),
            linear_start_text: format_joint_mm(0.0),
            linear_end_text: format_joint_mm(0.0),
            linear_current_text: format_joint_mm(0.0),
            viewport_angle_annotation: None,
            viewport_linear_annotation: None,
            locked: false,
            protected: false,
            visible: false,
            angular_cleared_in_edit: false,
            linear_cleared_in_edit: false,
        }
    }

    pub(super) fn from_recipe(recipe: &AssemblyRelationshipRecipe) -> Self {
        let joint = recipe.joint.clone().unwrap_or_default();
        let jt = AssemblyJointType::from_kind(recipe.kind).unwrap_or(AssemblyJointType::Rigid);
        let lim = &joint.limits;
        let has_custom_name = !recipe
            .name
            .starts_with(&format!("{}:", recipe.kind.name_prefix()));
        Self {
            mode: GuiJointMode::Edit(recipe.id),
            tab: JointDialogTab::Joint,
            joint_type: jt,
            type_dropdown_open: false,
            gap_text: format_joint_mm(recipe.offset),
            gap_invalid: false,
            name_text: if has_custom_name {
                recipe.name.clone()
            } else {
                String::new()
            },
            suppress: recipe.suppressed,
            active_selector: 0,
            first_origin: joint.first_origin.clone(),
            second_origin: joint.second_origin.clone(),
            connect_flip: joint.connect_flip,
            align_flip: joint.align_flip,
            limits: lim.clone(),
            angular_start_text: format_joint_deg(lim.angular_start_deg),
            angular_end_text: format_joint_deg(lim.angular_end_deg),
            angular_current_text: format_joint_deg(lim.angular_current_deg),
            linear_start_text: format_joint_mm(lim.linear_start_mm),
            linear_end_text: format_joint_mm(lim.linear_end_mm),
            linear_current_text: format_joint_mm(lim.linear_current_mm),
            viewport_angle_annotation: None,
            viewport_linear_annotation: None,
            locked: joint.locked,
            protected: joint.protected,
            visible: recipe.visible,
            angular_cleared_in_edit: false,
            linear_cleared_in_edit: false,
        }
    }

    pub(super) fn both_origins_selected(&self) -> bool {
        self.first_origin.is_some() && self.second_origin.is_some()
    }

    pub(super) fn to_snapshot(&self, automatic_playing: bool) -> GuiJointDialogSnapshot {
        let ready = self.both_origins_selected();
        let gap_enabled = ready && self.joint_type.supports_gap();
        let ok_enabled = ready && !self.gap_invalid;
        let apply_enabled = matches!(self.mode, GuiJointMode::Place) && ok_enabled;
        let status_prompt = if self.active_selector == 0 || self.first_origin.is_none() {
            "Select origin on first component".into()
        } else {
            "Select origin on next component".into()
        };
        let angular_active = self.joint_type.supports_angular_limits();
        let linear_active = self.joint_type.supports_linear_limits();
        GuiJointDialogSnapshot {
            mode: self.mode,
            tab: crate::runtime::gui_dto_bridge::joint_tab_to_gui(self.tab),
            joint_type: crate::runtime::gui_dto_bridge::joint_type_to_gui(self.joint_type),
            type_dropdown_open: self.type_dropdown_open,
            gap_text: self.gap_text.clone(),
            gap_enabled,
            gap_invalid: self.gap_invalid,
            name_text: self.name_text.clone(),
            suppress: self.suppress,
            automatic_playing,
            active_selector: self.active_selector,
            first_origin: self
                .first_origin
                .clone()
                .map(crate::runtime::gui_dto_bridge::joint_origin_to_gui),
            second_origin: self
                .second_origin
                .clone()
                .map(crate::runtime::gui_dto_bridge::joint_origin_to_gui),
            connect_flip: self.connect_flip,
            align_flip: self.align_flip,
            align_controls_active: ready,
            play_control_active: ready,
            angular_active,
            angular_start_checked: self.limits.angular_start_enabled,
            angular_start_text: self.angular_start_text.clone(),
            angular_end_checked: self.limits.angular_end_enabled,
            angular_end_text: self.angular_end_text.clone(),
            angular_current_text: self.angular_current_text.clone(),
            linear_active,
            linear_start_checked: self.limits.linear_start_enabled,
            linear_start_text: self.linear_start_text.clone(),
            linear_end_checked: self.limits.linear_end_enabled,
            linear_end_text: self.linear_end_text.clone(),
            linear_current_text: self.linear_current_text.clone(),
            ok_enabled,
            apply_enabled,
            status_prompt,
            status_guidance: "Hold Ctrl to lock selection on highlighted geometry.".into(),
            translucent_preview: ready,
            angular_manipulator_visible: ready && angular_active,
            linear_manipulator_visible: ready && linear_active,
            viewport_angle_annotation: self.viewport_angle_annotation.clone(),
            viewport_linear_annotation: self.viewport_linear_annotation.clone(),
        }
    }

    pub(super) fn build_recipe(
        &self,
        id: u64,
        existing_name: Option<String>,
        existing_count: usize,
    ) -> AssemblyRelationshipRecipe {
        let kind = self.joint_type.resolved_kind();
        let gap = parse_joint_expression(&self.gap_text, AssemblyConstraintUnit::Millimeters)
            .unwrap_or(0.0);
        let mut limits = self.limits.clone();
        if self.angular_cleared_in_edit && self.linear_cleared_in_edit {
            limits.angular_start_enabled = false;
            limits.angular_end_enabled = false;
        }
        limits.normalize_on_commit(kind);
        let name = if !self.name_text.trim().is_empty() {
            self.name_text.trim().to_owned()
        } else if let Some(prev) = existing_name
            && prev.starts_with(&format!("{}:", kind.name_prefix()))
        {
            prev
        } else {
            format!("{}:{}", kind.name_prefix(), existing_count + 1)
        };
        AssemblyRelationshipRecipe {
            id,
            name,
            kind,
            plane: "Joint".into(),
            offset: if self.joint_type.supports_gap() {
                gap
            } else {
                0.0
            },
            suppressed: self.suppress,
            visible: self.visible,
            joint: Some(AssemblyJointRecipe {
                first_origin: self.first_origin.clone(),
                second_origin: self.second_origin.clone(),
                connect_flip: self.connect_flip,
                align_flip: self.align_flip,
                locked: self.locked,
                protected: self.protected,
                limits,
                drive_memory: AssemblyJointDriveMemory::default(),
            }),
            ..Default::default()
        }
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn gui_assembly_joint_state(
        &self,
        doc: u64,
    ) -> Option<GuiAssemblyJointState> {
        let session = self.files.workspace().session(doc).ok()?;
        let occurrences = session.snapshot().assembly.as_ref()?;
        let st = &self.create_features.assembly_joint;
        if st.document.is_some() && st.document != Some(doc) {
            return Some(GuiAssemblyJointState::default());
        }
        let visible_glyphs = collect_visible_joint_glyphs(occurrences);
        Some(GuiAssemblyJointState {
            dialog: st
                .dialog
                .as_ref()
                .map(|d| d.to_snapshot(st.automatic_playing)),
            drive: st.drive.as_ref().map(drive_snapshot),
            modify: st.modify.as_ref().map(modify_snapshot),
            prompt: st.prompt.as_ref().map(|p| GuiJointPromptSnapshot {
                kind: p.kind,
                message: p.message.clone(),
            }),
            conflict: st.conflict.as_ref().map(|c| GuiJointConflictSnapshot {
                kind: c.kind,
                message: c.message.clone(),
            }),
            diagnose: st.diagnose.as_ref().map(|d| GuiJointDiagnoseSnapshot {
                relationship_id: d.relationship_id,
                relationship_name: d.relationship_name.clone(),
                solve_failed: true,
                suppress_broken_selected: true,
                display_only_conflicting: d.display_only_conflicting,
                tree_entries: if d.display_only_conflicting {
                    d.conflicting_entries.clone()
                } else {
                    d.all_entries.clone()
                },
            }),
            tooltip_hovered: st.tooltip_hovered,
            visible_glyphs,
        })
    }

    #[cfg(all(any(test, feature = "test-support"), target_os = "linux"))]
    #[allow(dead_code)]
    pub fn assembly_joint_preview_transform(&self, occurrence: &str) -> Option<[f64; 16]> {
        let raw = self
            .create_features
            .assembly_joint
            .preview_transforms
            .get(occurrence)?;
        if raw.len() != 16 {
            return None;
        }
        let mut out = [0.0; 16];
        out.copy_from_slice(raw);
        Some(out)
    }

    pub(in crate::owner) fn assembly_joint_command(
        &mut self,
        action: GuiAssemblyJointAction,
    ) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        if self.create_features.assembly_joint.document != Some(document) {
            let auto_play = self.create_features.assembly_joint.automatic_playing;
            self.create_features.assembly_joint = AssemblyJointOwnerState {
                document: Some(document),
                automatic_playing: auto_play,
                ..Default::default()
            };
        }
        if matches!(action, GuiAssemblyJointAction::SetTooltipHovered(_)) {
            if let GuiAssemblyJointAction::SetTooltipHovered(hovered) = action {
                self.create_features.assembly_joint.tooltip_hovered = hovered;
            }
            return Ok(false);
        }
        self.dispatch_joint_action(document, action)
    }

    pub(super) fn set_ready_notice(&mut self) {
        self.command_notice = Some(DesktopCommandNotice::Ready);
    }
}

fn collect_visible_joint_glyphs(occurrences: &[AssemblyOccurrenceRecipe]) -> Vec<u64> {
    let mut ids = Vec::new();
    for occ in occurrences {
        for rel in &occ.relationships {
            if rel.kind.is_joint() && rel.visible && !ids.contains(&rel.id) {
                ids.push(rel.id);
            }
        }
    }
    ids
}
