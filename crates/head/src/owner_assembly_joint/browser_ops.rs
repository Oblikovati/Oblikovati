// SPDX-License-Identifier: GPL-2.0-only
//! Browser context-menu toggles and auxiliary GUI snapshots for Assembly Joints.
use super::{ActiveJointConflictDraft, ActiveJointDriveDraft, ActiveJointModifyDraft};
use oblikovati_gui::{GuiJointConflictKind, GuiJointDriveSnapshot, GuiJointModifySnapshot};
use oblikovati_model::assembly_constraint::AssemblyConstraintUnit;
use oblikovati_model::assembly_joint::{
    AssemblyJointType, format_joint_deg, format_joint_mm, solver,
};

impl_desktop_owner! {
    pub(super) fn toggle_joint_lock(&mut self, document: u64, id: u64) -> Result<bool, String> {
        self.mutate_joint_recipe(document, id, "Toggle Joint Lock", |rel| {
            let j = rel.joint.get_or_insert_with(Default::default);
            j.locked = !j.locked;
        })?;
        Ok(true)
    }

    pub(super) fn toggle_joint_protect(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(recipe) = self.find_joint_recipe(document, id)? else {
            return Ok(false);
        };
        let was_locked = recipe.joint.as_ref().is_some_and(|j| j.locked);
        let was_protected = recipe.joint.as_ref().is_some_and(|j| j.protected);
        if was_locked && !was_protected {
            self.create_features.assembly_joint.conflict = Some(ActiveJointConflictDraft {
                kind: GuiJointConflictKind::ProtectLocked,
                message: "The assembly cannot be solved because the relationship conflicts with existing relationships.".into(),
                pending_recipe: None,
                close_after_commit: true,
                from_modify: false,
                target_id: Some(id),
            });
            return Ok(false);
        }
        self.mutate_joint_recipe(document, id, "Toggle Joint Protect", |rel| {
            let j = rel.joint.get_or_insert_with(Default::default);
            j.protected = !j.protected;
        })?;
        self.set_ready_notice();
        Ok(true)
    }

    pub(super) fn toggle_joint_suppress(&mut self, document: u64, id: u64) -> Result<bool, String> {
        let Some(mut recipe) = self.find_joint_recipe(document, id)? else {
            return Ok(false);
        };
        let new_suppressed = !recipe.suppressed;
        recipe.suppressed = new_suppressed;
        let existing = self.collect_all_relationships(document)?;
        if !new_suppressed && let Some(message) = solver::detect_joint_conflict(&existing, &recipe)
        {
            self.mutate_joint_recipe(document, id, "Unsuppress Joint", |rel| {
                rel.suppressed = false;
                rel.inconsistent = true;
            })?;
            self.create_features.assembly_joint.conflict = Some(ActiveJointConflictDraft {
                kind: GuiJointConflictKind::UnsuppressConflicting,
                message,
                pending_recipe: None,
                close_after_commit: true,
                from_modify: false,
                target_id: Some(id),
            });
            return Ok(true);
        }
        self.mutate_joint_recipe(document, id, "Suppress Joint", |rel| {
            rel.suppressed = new_suppressed;
            if new_suppressed {
                rel.inconsistent = false;
            }
        })?;
        Ok(true)
    }

    pub(super) fn toggle_joint_visibility(
        &mut self,
        document: u64,
        id: u64,
    ) -> Result<bool, String> {
        self.mutate_joint_recipe(document, id, "Toggle Joint Visibility", |rel| {
            rel.visible = !rel.visible;
        })?;
        Ok(true)
    }

    pub(super) fn joint_other_half(
        &mut self,
        document: u64,
        id: u64,
        from_occurrence: Option<&str>,
    ) -> Result<bool, String> {
        self.navigate_other_half(document, id, from_occurrence)
    }
}

pub(super) fn drive_snapshot(d: &ActiveJointDriveDraft) -> GuiJointDriveSnapshot {
    let unit = d.selected_parameter.unit();
    let position_text = match unit {
        AssemblyConstraintUnit::Degrees => format_joint_deg(d.position_value),
        _ => format_joint_mm(d.position_value),
    };
    GuiJointDriveSnapshot {
        relationship_id: d.relationship_id,
        relationship_name: d.relationship_name.clone(),
        joint_type: crate::runtime::gui_dto_bridge::joint_type_to_gui(d.joint_type),
        available_parameters: d
            .available_parameters
            .iter()
            .copied()
            .map(crate::runtime::gui_dto_bridge::joint_drive_param_to_gui)
            .collect(),
        selected_parameter: crate::runtime::gui_dto_bridge::joint_drive_param_to_gui(
            d.selected_parameter,
        ),
        start_text: d.start_text.clone(),
        end_text: d.end_text.clone(),
        position_value: d.position_value,
        position_text,
        pause_delay_text: d.pause_delay_text.clone(),
        minimize_during_recording: d.minimize_during_recording,
        expanded: d.expanded,
        drive_adaptivity: d.drive_adaptivity,
        collision_detection: d.collision_detection,
        increment_mode: crate::runtime::gui_dto_bridge::drive_increment_to_gui(d.increment_mode),
        increment_value_text: d.increment_value_text.clone(),
        increment_steps_text: d.increment_steps_text.clone(),
        repetition_mode: crate::runtime::gui_dto_bridge::drive_repetition_to_gui(d.repetition_mode),
        repetition_value_text: d.repetition_value_text.clone(),
        avi_rate_text: d.avi_rate_text.clone(),
        ok_enabled: true,
    }
}

pub(super) fn modify_snapshot(m: &ActiveJointModifyDraft) -> GuiJointModifySnapshot {
    let show_gap = matches!(
        m.joint_type,
        AssemblyJointType::Rigid | AssemblyJointType::Planar
    );
    let show_angular = matches!(
        m.joint_type,
        AssemblyJointType::Rotational | AssemblyJointType::Cylindrical
    );
    let show_linear = matches!(
        m.joint_type,
        AssemblyJointType::Slider | AssemblyJointType::Cylindrical
    );
    let accept_enabled = (!show_gap || !m.gap_invalid)
        && (!show_angular || !m.angular_invalid)
        && (!show_linear || !m.linear_invalid);
    GuiJointModifySnapshot {
        relationship_id: m.relationship_id,
        joint_type: crate::runtime::gui_dto_bridge::joint_type_to_gui(m.joint_type),
        show_gap,
        gap_text: m.gap_text.clone(),
        gap_invalid: m.gap_invalid,
        show_angular,
        angular_text: m.angular_text.clone(),
        angular_invalid: m.angular_invalid,
        show_linear,
        linear_text: m.linear_text.clone(),
        linear_invalid: m.linear_invalid,
        accept_enabled,
        options_menu_open: m.options_menu_open,
        pin_position: m.pin_position,
        auto_fade: m.auto_fade,
        viewport_angular_annotation: m.viewport_angular_annotation.clone(),
        viewport_linear_annotation: m.viewport_linear_annotation.clone(),
    }
}
