// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step module and shared-step delegation hooks for `assembly/assembly-constraint-dialog`.
mod setup;
mod steps_given;
mod steps_given_extra;
mod steps_then;
mod steps_then_drive;
mod steps_then_extra;
mod steps_then_viewport;
mod steps_when;
mod steps_when_dialog;
mod steps_when_extra;

use super::*;
use oblikovati_gui::GuiAssemblyConstraintAction;
use setup::dispatch;
pub(super) use setup::{
    PLACE_TITLE as PLACE_CONSTRAINT_TITLE, ac_state, circular_edge, create_origin_constraint,
    curved_face, dispatch as dispatch_constraint, first_occurrence, last_relationship,
    movable_occurrence, open_place_on, planar_face, stage_and_open_curved_unique,
    stage_and_open_insert_openings, stage_and_open_rigid_separated,
};

pub(super) fn is_constraint_feature(world: &ApplicationWorld) -> bool {
    world.scenario_feature_path.as_ref().is_some_and(|p| {
        p.ends_with(
            "features/assembly/assembly-constraint-dialog/assembly-constraint-dialog.feature",
        ) || p
            .ends_with("features/assembly/assembly-constraint-set/assembly-constraint-set.feature")
    })
}

pub(super) fn handle_cancel(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    let ac = ac_state(world);
    if ac.drive.is_some() {
        dispatch(world, GuiAssemblyConstraintAction::DriveCancel);
        return true;
    }
    if ac.modify.is_some() {
        dispatch(world, GuiAssemblyConstraintAction::ModifyCancel);
        return true;
    }
    if ac.recover.is_some() {
        dispatch(world, GuiAssemblyConstraintAction::RecoverCancel);
        return true;
    }
    if ac.dialog.is_some() {
        dispatch(world, GuiAssemblyConstraintAction::Close);
        return true;
    }
    false
}

pub(super) fn handle_ok(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    let ac = ac_state(world);
    if ac.drive.is_some() {
        dispatch(world, GuiAssemblyConstraintAction::DriveAccept);
        return true;
    }
    if ac.modify.is_some() {
        dispatch(world, GuiAssemblyConstraintAction::ModifyAccept);
        return true;
    }
    if ac.dialog.is_some() {
        dispatch(world, GuiAssemblyConstraintAction::Accept);
        return true;
    }
    false
}

pub(super) fn handle_confirm_edit(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyConstraintAction::Accept);
    true
}

pub(super) fn handle_acknowledge_warning(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    let ac = ac_state(world);
    if ac.drive.as_ref().is_some_and(|d| d.warning.is_some()) {
        dispatch(world, GuiAssemblyConstraintAction::DriveAcknowledgeWarning);
        return true;
    }
    if ac.modify.as_ref().is_some_and(|m| m.warning.is_some()) {
        dispatch(world, GuiAssemblyConstraintAction::ModifyAcknowledgeWarning);
        return true;
    }
    if ac.dialog.as_ref().is_some_and(|d| d.warning.is_some()) {
        dispatch(world, GuiAssemblyConstraintAction::AcknowledgeWarning);
        return true;
    }
    false
}

pub(super) fn handle_visibility_checked(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    let rel = last_relationship(world);
    assert!(rel.visible, "expected relationship Visibility checked");
    true
}

pub(super) fn handle_choose_visibility_again(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    let rel = last_relationship(world);
    dispatch(world, GuiAssemblyConstraintAction::ToggleVisibility(rel.id));
    true
}

pub(super) fn handle_reopen_context_menu(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    world.pump(Vec::new());
    true
}

pub(super) fn handle_edge_highlighted_ok_enabled(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    let d = setup::dialog_snap(world);
    assert!(d.third_ref.is_some(), "expected edge highlighted");
    assert!(d.ok_enabled, "expected OK enabled");
    true
}

pub(super) fn handle_accept_green_check(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyConstraintAction::ModifyAccept);
    true
}
