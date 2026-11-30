// SPDX-License-Identifier: GPL-2.0-only
//! Additional When step bindings for Apply/OK/Cancel, Conflict choices, and Edit reopening.
use super::super::*;
use super::setup::*;
use cucumber::when;
use oblikovati_gui::{GuiAssemblyConstraintAction, GuiConflictChoice, GuiRecoverTreatment};
use oblikovati_model::assembly::AssemblyRelationshipKind;

#[when("the user chooses Apply")]
#[when("the user chooses Apply with the first Assembly type and first solution")]
fn when_apply(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_apply(world) {
        return;
    }
    dispatch(world, GuiAssemblyConstraintAction::Apply);
}

#[when("the user confirms the placement with OK")]
#[when("the user confirms placement with OK")]
#[when("the user confirms the constraint")]
#[when("confirms the edit")]
#[when("the user confirms the edit without clearing Suppress")]
fn when_accept(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_confirm_edit(world) {
        return;
    }
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[when("the user cancels Place Constraint")]
#[when("the user cancels Edit Constraint")]
#[when("the user cancels the editor")]
fn when_close_dialog(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::Close);
}

#[when("the user chooses Edit the relationship")]
#[when("the user chooses Edit the relationships")]
fn when_conflict_edit(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_edit_relationship(world) {
        return;
    }
    dispatch(
        world,
        GuiAssemblyConstraintAction::ConflictChoice(GuiConflictChoice::Edit),
    );
}

#[when("the user chooses Cancel the operation")]
fn when_conflict_cancel(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_cancel_operation(world) {
        return;
    }
    dispatch(
        world,
        GuiAssemblyConstraintAction::ConflictChoice(GuiConflictChoice::Cancel),
    );
}

#[when("the user chooses Undo this change to suppression status")]
fn when_conflict_undo_suppression(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_undo_suppression(world) {
        return;
    }
    dispatch(
        world,
        GuiAssemblyConstraintAction::ConflictChoice(GuiConflictChoice::UndoSuppression),
    );
}

#[when("the user chooses Cancel the operation and reopens the relationship editor")]
fn when_conflict_cancel_and_reopen(world: &mut ApplicationWorld) {
    when_conflict_cancel(world);
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
}

#[when("the user double-clicks the Flush relationship in the browser")]
#[when("the user double-clicks the relationship")]
#[when("the user double-clicks the relationship again")]
#[when("the user double-clicks the relationship under Relationships")]
#[when("the user double-clicks the Angle relationship under Relationships")]
#[when("the user double-clicks the Rotation relationship under Relationships")]
#[when("the user double-clicks that relationship")]
#[when("the user opens the Insert relationship for editing")]
#[when("the user opens the relationship for editing")]
#[when("the user opens the same relationship for editing again")]
#[when("the user opens the Tangent relationship from the Relationships browser")]
#[when("the user opens the Tangent relationship again")]
#[when("the user opens the Tangent relationship for editing")]
#[when("the user opens the Tangent relationship for editing again")]
#[when("the user reopens the Tangent editor")]
#[when("reopens the Tangent relationship for editing")]
#[when("the user reopens the relationship for editing")]
#[when("the user opens the relationship for editing again")]
#[when("the user opens the Symmetry relationship for editing")]
#[when("the user edits that relationship from the browser")]
#[when("the user reopens the relationship editor")]
#[when("the user opens Edit Constraint for the Angle relationship")]
#[when("the user opens Edit Constraint for the relationship")]
#[when("the user opens Edit Constraint")]
#[when("the user reopens Edit Constraint")]
#[when("reopens Edit Constraint")]
#[when("the user reopens the constraint")]
fn when_open_edit_last(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
}

#[when("the user opens the relationship for editing and expands the editor")]
#[when("the user opens the Tangent relationship for editing and expands the editor")]
#[when("the user opens Edit Constraint and expands the additional controls")]
fn when_open_edit_and_expand(world: &mut ApplicationWorld) {
    when_open_edit_last(world);
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
}

#[when("the user opens Edit Constraint and enables Use Angle As Resting Position")]
fn when_open_edit_enable_resting(world: &mut ApplicationWorld) {
    when_open_edit_last(world);
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(true));
    dispatch(world, GuiAssemblyConstraintAction::SetUseResting(true));
}

#[when("the user confirms the edit and opens the relationship again")]
#[when("the user confirms and reopens Edit Constraint")]
#[when("the user confirms the edit and reopens the constraint")]
fn when_confirm_and_reopen(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::Accept);
    when_open_edit_last(world);
}

#[when("the user cancels the editor and opens the relationship again")]
#[when("the user cancels the edit and reopens the constraint")]
fn when_cancel_and_reopen(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::Close);
    when_open_edit_last(world);
}

#[when("the user dismisses the warning and cancels the constraint edit")]
fn when_dismiss_and_cancel(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::AcknowledgeWarning);
    dispatch(world, GuiAssemblyConstraintAction::Close);
}

#[when("the user chooses Drive")]
#[when("the user chooses Drive from the Tangent browser context menu")]
#[when("the user chooses Drive from the Angle relationship context menu")]
#[when("the user opens Drive")]
fn when_open_drive(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
}

#[when("the user expands the Drive dialog")]
fn when_expand_drive(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::DriveSetExpanded(true));
}

#[when("the user chooses the end-position transport control")]
fn when_drive_go_end(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::DriveGoEnd);
}

#[when("the user chooses forward play")]
#[when("the user plays forward")]
#[when("plays forward")]
#[when("plays forward until Position is 40 degrees")]
fn when_drive_play_forward(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_play_forward(world) {
        return;
    }
    dispatch(world, GuiAssemblyConstraintAction::DrivePlayForward);
}

#[when("the user plays backward")]
#[when("plays in reverse")]
fn when_drive_play_backward(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::DrivePlayBackward);
}

#[when("the user opens Drive and plays from Start 40 degrees to End 50 degrees")]
fn when_open_drive_play_40_50(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetStart("40 deg".into()),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetEnd("50 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::DrivePlayForward);
}

#[when("the user drives the Angle to 50 degrees and accepts the Drive position")]
fn when_drive_50_accept(world: &mut ApplicationWorld) {
    when_open_drive_play_40_50(world);
    dispatch(world, GuiAssemblyConstraintAction::DriveAccept);
}

#[when("the user opens Drive and sets End to 90 degrees")]
fn when_open_drive_end_90(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetEnd("90 deg".into()),
    );
}

#[when("the user opens Drive and plays forward to Position 90 degrees")]
fn when_open_drive_play_90(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(world, GuiAssemblyConstraintAction::DrivePlayForward);
}

#[when("the user opens Drive and sets End to 0 degrees")]
fn when_open_drive_end_0(world: &mut ApplicationWorld) {
    let id = relationship_by_kind(world, AssemblyRelationshipKind::Angle).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetEnd("0 deg".into()),
    );
}

#[when("the user sets Drive End to 5 degrees and plays in reverse")]
fn when_drive_end_5_reverse(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::DriveSetEnd("5 deg".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::DrivePlayBackward);
}

#[when("the user accepts Drive at that position")]
#[when("the user accepts Drive")]
fn when_drive_accept(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::DriveAccept);
}

#[when("the user accepts Drive and reopens Edit Constraint")]
fn when_drive_accept_and_reopen(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::DriveAccept);
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
}

#[when("the user cancels Drive")]
fn when_drive_cancel(world: &mut ApplicationWorld) {
    if super::super::common_relationship_drive::handle_cancel_drive(world)
        || super::super::assembly_joint_dialog::handle_cancel_drive(world)
    {
        return;
    }
    dispatch(world, GuiAssemblyConstraintAction::DriveCancel);
}

#[when("the user cancels Drive and clears Suppress from the relationship context menu")]
fn when_drive_cancel_and_unsuppress(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::DriveCancel);
    let id = last_relationship(world).id;
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetSuppressed {
            id,
            suppressed: false,
        },
    );
}

#[when("the user undoes the accepted Drive change")]
fn when_undo_drive(world: &mut ApplicationWorld) {
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Key {
            key: oblikovati_viewport::ViewportKey::Undo,
            pressed: true,
        },
    )]);
    world.pump(Vec::new());
}

#[when("the user cancels the editor and undoes the accepted Drive change")]
fn when_cancel_and_undo_drive(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::Close);
    when_undo_drive(world);
}

#[when("the user redoes the change")]
fn when_redo_drive(world: &mut ApplicationWorld) {
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Key {
            key: oblikovati_viewport::ViewportKey::Redo,
            pressed: true,
        },
    )]);
    world.pump(Vec::new());
}

#[when("the user chooses Modify from the Angle relationship context menu")]
fn when_open_modify(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenModify(id));
}

#[when("the user enters 70 degrees")]
fn when_modify_70(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::ModifySetText("70 deg".into()),
    );
}

#[when("replaces the selected value with an unevaluable expression")]
fn when_modify_invalid(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::ModifySetText("bad_expr".into()),
    );
}

#[when("the user chooses the green check")]
fn when_modify_accept(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::ModifyAccept);
}

#[when("the user closes the compact editor")]
fn when_modify_cancel(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::ModifyCancel);
}

#[when("the user chooses Recover")]
fn when_open_recover(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenRecover(id));
}

#[when("the user proceeds to Examine")]
#[when("the user proceeds to Treat")]
fn when_recover_next(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::RecoverNext);
}

#[when("the user chooses Unhighlight Problem")]
fn when_recover_toggle_highlight(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyConstraintAction::RecoverToggleHighlight);
}

#[when("the user finishes with Edit selected")]
fn when_recover_finish_edit(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyConstraintAction::RecoverSelectTreatment(GuiRecoverTreatment::Edit),
    );
    dispatch(world, GuiAssemblyConstraintAction::RecoverFinish);
}
