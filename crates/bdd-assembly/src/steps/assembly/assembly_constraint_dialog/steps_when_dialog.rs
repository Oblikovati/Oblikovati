// SPDX-License-Identifier: GPL-2.0-only
//! Additional When step bindings for Apply/OK/Cancel, Conflict choices, and Edit reopening.

use super::{
    actions::{
        accept_dialog, acknowledge_warning, apply_dialog, close_dialog, conflict_choice,
        open_edit_last, set_expanded, set_use_resting,
    },
    actions_drive::{
        drive_accept, drive_cancel, drive_go_end, drive_play_backward, drive_play_forward,
        drive_redo, drive_set_end, drive_set_expanded, drive_set_start, drive_undo, modify_accept,
        modify_cancel, modify_set_text, open_drive_for, open_drive_last, open_modify_last,
        open_recover_last, recover_finish_edit, recover_next, recover_toggle_highlight,
        toggle_suppress_last,
    },
};
use crate::world::BddWorld;
use cucumber::when;
use oblikovati_bdd_core::{BddArea, KEYSYM_CONTROL_L};

#[when("the user chooses Apply")]
#[when("the user chooses Apply with the first Assembly type and first solution")]
fn when_apply(world: &mut BddWorld) {
    apply_dialog(world);
}

#[when("the user confirms the placement with OK")]
#[when("the user confirms placement with OK")]
#[when("the user confirms the constraint")]
#[when("confirms the edit")]
#[when("the user confirms the edit without clearing Suppress")]
fn when_accept(world: &mut BddWorld) {
    accept_dialog(world);
}

#[when("the user cancels Place Constraint")]
#[when("the user cancels Edit Constraint")]
#[when("the user cancels the editor")]
fn when_close_dialog(world: &mut BddWorld) {
    close_dialog(world);
}

#[when("the user chooses Edit the relationship")]
#[when("the user chooses Edit the relationships")]
fn when_conflict_edit(world: &mut BddWorld) {
    conflict_choice(world, "edit");
}

#[when("the user chooses Cancel the operation")]
fn when_conflict_cancel(world: &mut BddWorld) {
    conflict_choice(world, "cancel");
}

#[when("the user chooses Undo this change to suppression status")]
fn when_conflict_undo_suppression(world: &mut BddWorld) {
    conflict_choice(world, "undo_suppression");
}

#[when("the user chooses Cancel the operation and reopens the relationship editor")]
fn when_conflict_cancel_and_reopen(world: &mut BddWorld) {
    conflict_choice(world, "cancel");
    open_edit_last(world);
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
#[when("reopens Edit Constraint")]
#[when("the user reopens the constraint")]
fn when_open_edit_last(world: &mut BddWorld) {
    open_edit_last(world);
}

#[when("the user opens the relationship for editing and expands the editor")]
#[when("the user opens the Tangent relationship for editing and expands the editor")]
#[when("the user opens Edit Constraint and expands the additional controls")]
fn when_open_edit_and_expand(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
}

#[when("the user opens Edit Constraint and enables Use Angle As Resting Position")]
fn when_open_edit_enable_resting(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
    set_use_resting(world, true);
}

#[when("the user confirms the edit and opens the relationship again")]
#[when("the user confirms and reopens Edit Constraint")]
#[when("the user confirms the edit and reopens the constraint")]
fn when_confirm_and_reopen(world: &mut BddWorld) {
    accept_dialog(world);
    open_edit_last(world);
}

#[when("the user cancels the editor and opens the relationship again")]
#[when("the user cancels the edit and reopens the constraint")]
fn when_cancel_and_reopen(world: &mut BddWorld) {
    close_dialog(world);
    open_edit_last(world);
}

#[when("the user dismisses the warning and cancels the constraint edit")]
fn when_dismiss_and_cancel(world: &mut BddWorld) {
    acknowledge_warning(world);
    close_dialog(world);
}

#[when("the user chooses Drive")]
#[when("the user chooses Drive from the Tangent browser context menu")]
#[when("the user chooses Drive from the Angle relationship context menu")]
#[when("the user opens Drive")]
fn when_open_drive(world: &mut BddWorld) {
    open_drive_last(world);
}

#[when("the user expands the Drive dialog")]
fn when_expand_drive(world: &mut BddWorld) {
    drive_set_expanded(world, true);
}

#[when("the user chooses the end-position transport control")]
fn when_drive_go_end(world: &mut BddWorld) {
    drive_go_end(world);
}

#[when("the user chooses forward play")]
#[when("the user plays forward")]
#[when("plays forward")]
fn when_drive_play_forward(world: &mut BddWorld) {
    drive_play_forward(world);
}

#[when("plays forward until Position is 40 degrees")]
fn when_drive_play_forward_40(world: &mut BddWorld) {
    drive_play_forward(world);
    super::state::assert_accessible_contains(world, "Position: 40");
}

#[when("the user plays backward")]
#[when("plays in reverse")]
fn when_drive_play_backward(world: &mut BddWorld) {
    drive_play_backward(world);
}

#[when("the user opens Drive and plays from Start 40 degrees to End 50 degrees")]
fn when_open_drive_play_40_50(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_start(world, "40 deg");
    drive_set_end(world, "50 deg");
    drive_play_forward(world);
}

#[when("the user drives the Angle to 50 degrees and accepts the Drive position")]
fn when_drive_50_accept(world: &mut BddWorld) {
    when_open_drive_play_40_50(world);
    super::state::assert_accessible_contains(world, "Position: 50");
    drive_accept(world);
}

#[when("the user opens Drive and sets End to 90 degrees")]
fn when_open_drive_end_90(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_end(world, "90 deg");
}

#[when("the user opens Drive and plays forward to Position 90 degrees")]
fn when_open_drive_play_90(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_play_forward(world);
}

#[when("the user opens Drive and sets End to 0 degrees")]
fn when_open_drive_end_0(world: &mut BddWorld) {
    open_drive_for(world, "Angle");
    drive_set_end(world, "0 deg");
}

#[when("the user sets Drive End to 5 degrees and plays in reverse")]
fn when_drive_end_5_reverse(world: &mut BddWorld) {
    drive_set_end(world, "5 deg");
    drive_play_backward(world);
}

#[when("the user accepts Drive at that position")]
#[when("the user accepts Drive")]
fn when_drive_accept(world: &mut BddWorld) {
    drive_accept(world);
}

#[when("the user accepts Drive and reopens Edit Constraint")]
fn when_drive_accept_and_reopen(world: &mut BddWorld) {
    drive_accept(world);
    open_edit_last(world);
}

#[when("the user cancels Drive")]
fn when_drive_cancel(world: &mut BddWorld) {
    drive_cancel(world);
}

#[when("the user cancels Drive and clears Suppress from the relationship context menu")]
fn when_drive_cancel_and_unsuppress(world: &mut BddWorld) {
    drive_cancel(world);
    toggle_suppress_last(world);
}

#[when("the user undoes the accepted Drive change")]
fn when_undo_drive(world: &mut BddWorld) {
    drive_undo(world);
}

#[when("the user cancels the editor and undoes the accepted Drive change")]
fn when_cancel_and_undo_drive(world: &mut BddWorld) {
    close_dialog(world);
    drive_undo(world);
}

#[when("the user redoes the change")]
fn when_redo_drive(world: &mut BddWorld) {
    // The scenarios for Project to 3D Sketch have the same words for a part.
    if world.area.is_none_or(|area| area == BddArea::Assembly) {
        return drive_redo(world);
    }
    let pressed = world.key_combo(&[KEYSYM_CONTROL_L], u32::from(b'y'));
    pressed.expect("press Ctrl+Y");
}

#[when("the user chooses Modify from the Angle relationship context menu")]
fn when_open_modify(world: &mut BddWorld) {
    open_modify_last(world);
}

#[when("the user enters 70 degrees")]
fn when_modify_70(world: &mut BddWorld) {
    modify_set_text(world, "70 deg");
}

#[when("replaces the selected value with an unevaluable expression")]
fn when_modify_invalid(world: &mut BddWorld) {
    modify_set_text(world, "bad_expr");
}

#[when("the user chooses the green check")]
fn when_modify_accept(world: &mut BddWorld) {
    modify_accept(world);
}

#[when("the user closes the compact editor")]
fn when_modify_cancel(world: &mut BddWorld) {
    modify_cancel(world);
}

#[when("the user chooses Recover")]
fn when_open_recover(world: &mut BddWorld) {
    open_recover_last(world);
}

#[when("the user proceeds to Examine")]
#[when("the user proceeds to Treat")]
fn when_recover_next(world: &mut BddWorld) {
    recover_next(world);
}

#[when("the user chooses Unhighlight Problem")]
fn when_recover_toggle_highlight(world: &mut BddWorld) {
    recover_toggle_highlight(world);
}

#[when("the user accepts with the green check")]
fn when_modify_accept_green_check(world: &mut BddWorld) {
    modify_accept(world);
}

#[when("the user finishes with Edit selected")]
fn when_recover_finish_edit(world: &mut BddWorld) {
    recover_finish_edit(world);
}
