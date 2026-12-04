// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step module and shared-step delegation hooks for `assembly/assembly-joint-dialog`.
mod setup;
mod steps_browser;
mod steps_given;
mod steps_then;
mod steps_then_drive_modify;
mod steps_then_viewport;
mod steps_when;
mod steps_when_drive_modify;

use super::*;
use oblikovati_gui::{GuiAssemblyJointAction, GuiJointConflictChoice, GuiJointPromptKind};
use oblikovati_model::assembly_constraint::{DriveIncrementMode, DriveRepetitionMode};
pub(super) use setup::{
    aj_state, create_joint_movable_to_grounded, create_rigid_corner_joint,
    dispatch as dispatch_joint, last_joint, occurrence_names,
};
use setup::{dialog_snap, dispatch, drive_snap, prompt_snap};

pub(super) fn is_joint_feature(world: &ApplicationWorld) -> bool {
    world.scenario_feature_path.as_ref().is_some_and(|p| {
        p.ends_with("features/assembly/assembly-joint-dialog/assembly-joint-dialog.feature")
    })
}

pub(super) fn handle_ok(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    let aj = aj_state(world);
    if aj.drive.is_some() {
        dispatch(world, GuiAssemblyJointAction::DriveAccept);
        return true;
    }
    if aj.modify.is_some() {
        dispatch(world, GuiAssemblyJointAction::ModifyAccept);
        return true;
    }
    if aj.dialog.is_some() {
        dispatch(world, GuiAssemblyJointAction::Accept);
        return true;
    }
    false
}

pub(super) fn handle_confirm_edit(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyJointAction::Accept);
    true
}

pub(super) fn handle_cancel_edit(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyJointAction::Close);
    true
}

pub(super) fn handle_choose_edit(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    true
}

pub(super) fn handle_choose_no(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyJointAction::PromptAnswer(false));
    true
}

pub(super) fn handle_choose_lock_again(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleLock(id));
    true
}

pub(super) fn handle_lock_unchecked(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    assert!(!last_joint(world).locked, "expected Lock unchecked");
    true
}

pub(super) fn handle_open_type_list(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyJointAction::SetTypeDropdownOpen(true));
    true
}

pub(super) fn handle_ok_apply_enabled(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    let d = dialog_snap(world);
    assert!(
        d.ok_enabled && d.apply_enabled,
        "expected OK and Apply enabled"
    );
    true
}

pub(super) fn handle_ok_apply_disabled(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    let d = dialog_snap(world);
    assert!(
        !d.ok_enabled && !d.apply_enabled,
        "expected OK and Apply disabled"
    );
    true
}

pub(super) fn handle_ok_enabled(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    assert!(dialog_snap(world).ok_enabled, "expected OK enabled");
    true
}

pub(super) fn handle_confirmation_closes(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    assert!(
        aj_state(world).prompt.is_none(),
        "expected confirmation closed"
    );
    true
}

pub(super) fn handle_confirmation_yes_no(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    let p = prompt_snap(world);
    assert!(
        matches!(
            p.kind,
            GuiJointPromptKind::GroundedFirstComponent | GuiJointPromptKind::AlreadyConnected
        ),
        "expected Yes/No confirmation prompt"
    );
    true
}

pub(super) fn handle_apply(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyJointAction::Apply);
    true
}

pub(super) fn handle_cancel_drive(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyJointAction::DriveCancel);
    true
}

pub(super) fn handle_cancel_operation(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) && aj_state(world).conflict.is_none() {
        return false;
    }
    dispatch(
        world,
        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Cancel),
    );
    true
}

pub(super) fn handle_edit_relationship(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) && aj_state(world).conflict.is_none() {
        return false;
    }
    dispatch(
        world,
        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Edit),
    );
    true
}

pub(super) fn handle_undo_suppression(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(
        world,
        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::UndoSuppression),
    );
    true
}

pub(super) fn handle_play_forward(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyJointAction::DrivePlayForward);
    true
}

pub(super) fn handle_clear_suppress_confirm(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    dispatch(world, GuiAssemblyJointAction::SetSuppress(false));
    dispatch(world, GuiAssemblyJointAction::Accept);
    true
}

pub(super) fn handle_drive_increment_offers(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    let d = drive_snap(world);
    assert!(d.expanded);
    assert!(matches!(
        d.increment_mode,
        DriveIncrementMode::AmountOfValue | DriveIncrementMode::TotalSteps
    ));
    true
}

pub(super) fn handle_drive_minimize_checked(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    assert!(drive_snap(world).minimize_during_recording);
    true
}

pub(super) fn handle_drive_repetitions_offers(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    let d = drive_snap(world);
    assert!(d.expanded);
    assert!(matches!(
        d.repetition_mode,
        DriveRepetitionMode::StartEnd | DriveRepetitionMode::StartEndStart
    ));
    true
}

pub(super) fn handle_editor_closes_ready(world: &mut ApplicationWorld) -> bool {
    if !is_joint_feature(world) {
        return false;
    }
    assert!(aj_state(world).dialog.is_none());
    true
}
