// SPDX-License-Identifier: GPL-2.0-only
//! Additional When step bindings (values, limits, Suppress, Visibility, Lock Rotation, Repeat, Other Half).

use super::{
    actions::{
        accept_dialog, acknowledge_warning, close_dialog, open_edit_last, select_solution,
        set_active_selector, set_expanded, set_max_text, set_min_enabled, set_min_text, set_name,
        set_suppress, set_use_resting, set_value_text,
    },
    actions_drive::{
        other_half_last, repeat_constraint_last, toggle_lock_rotation_last, toggle_suppress_last,
        toggle_visibility_last,
    },
};
use crate::world::BddWorld;
use cucumber::when;

#[when("the user enters 30 degrees for Angle and chooses OK")]
fn when_angle_30_ok(world: &mut BddWorld) {
    set_value_text(world, "30 deg");
    accept_dialog(world);
}

#[when("the user enters 30 degrees in Angle")]
#[when("the user enters 30 degrees")]
fn when_angle_30(world: &mut BddWorld) {
    set_value_text(world, "30 deg");
}

#[when("replaces its Offset with 5 mm in Edit Constraint")]
#[when("sets Offset to 5 mm")]
fn when_offset_5(world: &mut BddWorld) {
    set_value_text(world, "5 mm");
}

#[when("the user sets Offset to 5 mm and confirms the edit")]
fn when_offset_5_confirm(world: &mut BddWorld) {
    set_value_text(world, "5 mm");
    accept_dialog(world);
}

#[when("the user sets Offset to 3 mm and confirms the edit")]
fn when_offset_3_confirm(world: &mut BddWorld) {
    set_value_text(world, "3 mm");
    accept_dialog(world);
}

#[when("sets Offset to 15 mm and confirms the edit")]
fn when_offset_15_confirm(world: &mut BddWorld) {
    set_value_text(world, "15 mm");
    accept_dialog(world);
}

#[when("the user replaces Offset with 7 mm")]
fn when_offset_7(world: &mut BddWorld) {
    set_value_text(world, "7 mm");
}

#[when("the user enters 2 for Ratio and selects the second solution")]
fn when_ratio_2_sol2(world: &mut BddWorld) {
    set_value_text(world, "2 ul");
    select_solution(world, 1);
}

#[when("the user enters 5 mm for Distance and chooses OK")]
fn when_distance_5_ok(world: &mut BddWorld) {
    set_value_text(world, "5 mm");
    accept_dialog(world);
}

#[when("the user changes Maximum to 10 mm")]
fn when_max_10(world: &mut BddWorld) {
    set_max_text(world, "10 mm");
}

#[when("the user sets Maximum to 10 mm and Minimum to 0 mm")]
fn when_max_10_min_0(world: &mut BddWorld) {
    set_max_text(world, "10 mm");
    set_min_text(world, "0 mm");
}

#[when("sets Minimum to 15 mm while Maximum remains 10 mm")]
fn when_min_15(world: &mut BddWorld) {
    set_min_text(world, "15 mm");
}

#[when("enters Contact clearance in Name and confirms the edit")]
fn when_name_contact_clearance(world: &mut BddWorld) {
    set_name(world, "Contact clearance");
    accept_dialog(world);
}

#[when("the user replaces Name with Temporary name and cancels the editor")]
fn when_name_temp_cancel(world: &mut BddWorld) {
    set_name(world, "Temporary name");
    close_dialog(world);
}

#[when("enters \"AngleCapture\" in Name and confirms")]
fn when_name_angle_capture(world: &mut BddWorld) {
    set_name(world, "AngleCapture");
    accept_dialog(world);
}

#[when("enters 60 degrees for Maximum and 10 degrees for Minimum")]
fn when_angle_max_60_min_10(world: &mut BddWorld) {
    set_max_text(world, "60 deg");
    set_min_text(world, "10 deg");
}

#[when("the user edits the constraint and checks Use Angle As Resting Position")]
fn when_edit_check_resting_angle(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
    set_use_resting(world, true);
}

#[when("the user enters 40 degrees and confirms")]
fn when_angle_40_confirm(world: &mut BddWorld) {
    set_value_text(world, "40 deg");
    accept_dialog(world);
}

#[when("the user edits the constraint and enters 90 degrees for Angle")]
fn when_edit_angle_90(world: &mut BddWorld) {
    open_edit_last(world);
    set_value_text(world, "90 deg");
}

#[when("the user edits the constraint and enters 0 degrees for Angle")]
fn when_edit_angle_0(world: &mut BddWorld) {
    open_edit_last(world);
    set_value_text(world, "0 deg");
}

#[when("the user acknowledges the warning")]
fn when_acknowledge_warning_only(world: &mut BddWorld) {
    acknowledge_warning(world);
}

#[when("the user acknowledges the warning and replaces the selected Angle with 40 degrees")]
fn when_ack_and_angle_40(world: &mut BddWorld) {
    acknowledge_warning(world);
    set_value_text(world, "40 deg");
}

#[when("the user edits the constraint and clears Use Angle As Resting Position")]
fn when_edit_clear_resting(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
    set_use_resting(world, false);
}

#[when("changes Maximum to 5 degrees and confirms")]
fn when_max_5_confirm(world: &mut BddWorld) {
    set_max_text(world, "5 deg");
    accept_dialog(world);
}

#[when("the user acknowledges the warning and replaces the selected Maximum with 10 degrees")]
fn when_ack_and_max_10(world: &mut BddWorld) {
    acknowledge_warning(world);
    set_max_text(world, "10 deg");
}

#[when("the user edits the constraint and sets Minimum to 60 degrees")]
fn when_edit_min_60(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
    set_min_text(world, "60 deg");
}

#[when("the user edits the constraint and selects the third Angle solution")]
fn when_edit_select_sol3(world: &mut BddWorld) {
    open_edit_last(world);
    select_solution(world, 2);
}

#[when("the user edits the constraint and activates the third geometry selector")]
fn when_edit_activate_sel3(world: &mut BddWorld) {
    open_edit_last(world);
    set_active_selector(world, 2);
}

#[when("the user edits the constraint and selects the first solution")]
fn when_edit_select_sol1(world: &mut BddWorld) {
    open_edit_last(world);
    select_solution(world, 0);
}

#[when("the user edits the constraint and selects the second solution")]
fn when_edit_select_sol2(world: &mut BddWorld) {
    open_edit_last(world);
    select_solution(world, 1);
}

#[when("the user edits the constraint and clears Minimum")]
fn when_edit_clear_min(world: &mut BddWorld) {
    open_edit_last(world);
    set_expanded(world, true);
    set_min_enabled(world, false);
}

#[when("the user clears Minimum and confirms the edit")]
fn when_clear_min_confirm(world: &mut BddWorld) {
    set_min_enabled(world, false);
    accept_dialog(world);
}

#[when("the user enables Use Angle As Resting Position and confirms the edit")]
fn when_enable_resting_confirm(world: &mut BddWorld) {
    set_use_resting(world, true);
    accept_dialog(world);
}

#[when("checks Suppress in Edit Constraint")]
fn when_check_suppress_edit(world: &mut BddWorld) {
    set_suppress(world, true);
}

#[when("the user checks Suppress and chooses OK")]
#[when("checks Suppress and confirms the edit")]
fn when_check_suppress_ok(world: &mut BddWorld) {
    set_suppress(world, true);
    accept_dialog(world);
}

#[when("the user clears Suppress and chooses OK")]
#[when("the user clears Suppress and confirms the edit")]
fn when_clear_suppress_ok(world: &mut BddWorld) {
    set_suppress(world, false);
    accept_dialog(world);
}

#[when("the user chooses Suppress from its browser context menu")]
#[when("the user chooses Suppress from the constraint browser context menu")]
#[when("the user chooses Suppress from the Angle relationship context menu")]
#[when("the user chooses Suppress again to restore the constraint")]
fn when_suppress_browser(world: &mut BddWorld) {
    toggle_suppress_last(world);
}

#[when("the user chooses Lock Rotation from its browser context menu")]
#[when("the user chooses Lock Rotation again and reopens the context menu")]
fn when_toggle_lock_rotation(world: &mut BddWorld) {
    toggle_lock_rotation_last(world);
}

#[when("the user chooses Repeat Constraint from the Insert browser context menu")]
#[when("the user chooses Repeat Constraint from its occurrence context menu")]
fn when_repeat_constraint(world: &mut BddWorld) {
    repeat_constraint_last(world);
}

#[when("the user chooses Visibility from the Insert browser context menu")]
#[when("the user clears Visibility from an occurrence's Insert context menu")]
#[when("the user chooses Visibility from the Tangent browser context menu")]
#[when("the user chooses Visibility from its occurrence browser context menu")]
#[when("the user chooses Visibility from the Angle relationship context menu")]
fn when_toggle_visibility(world: &mut BddWorld) {
    toggle_visibility_last(world);
}

#[when("the user chooses Other Half from the Insert context menu")]
#[when("the user chooses Other Half from the Tangent context menu")]
#[when("the user chooses Other Half from that entry's context menu")]
#[when("the user chooses Other Half from that Angle entry's context menu")]
fn when_other_half(world: &mut BddWorld) {
    other_half_last(world);
}
