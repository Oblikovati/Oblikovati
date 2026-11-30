// SPDX-License-Identifier: GPL-2.0-only
//! Browser context-menu toggles and auxiliary GUI snapshots for Assembly Joints.
use super::{ActiveJointConflictDraft, ActiveJointDriveDraft, ActiveJointModifyDraft};
use crate::owner::*;
use oblikovati_gui::{GuiJointConflictKind, GuiJointDriveSnapshot, GuiJointModifySnapshot};
use oblikovati_model::assembly_constraint::AssemblyConstraintUnit;
use oblikovati_model::assembly_joint::{
    AssemblyJointType, format_joint_deg, format_joint_mm, solver,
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
            .filter(|o| o.relationships.iter().any(|r| r.id == id))
            .map(|o| o.name.clone())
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
            Some(curr) => occs
                .iter()
                .find(|n| n.as_str() != curr)
                .or_else(|| occs.first())
                .cloned(),
            None => occs.last().cloned(),
        };
        self.create_features
            .assembly_constraint
            .selected_relationship = Some((id, target));
        Ok(true)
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
        joint_type: d.joint_type,
        available_parameters: d.available_parameters.clone(),
        selected_parameter: d.selected_parameter,
        start_text: d.start_text.clone(),
        end_text: d.end_text.clone(),
        position_value: d.position_value,
        position_text,
        pause_delay_text: d.pause_delay_text.clone(),
        minimize_during_recording: d.minimize_during_recording,
        expanded: d.expanded,
        drive_adaptivity: d.drive_adaptivity,
        collision_detection: d.collision_detection,
        increment_mode: d.increment_mode,
        increment_value_text: d.increment_value_text.clone(),
        increment_steps_text: d.increment_steps_text.clone(),
        repetition_mode: d.repetition_mode,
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
        joint_type: m.joint_type,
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
