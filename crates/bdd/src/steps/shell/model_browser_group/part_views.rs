// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `part_views` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the View representation branch is expanded with Primary active")]
fn expanded_primary_view(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "expanded_primary_view");
}

#[when("the user chooses Copy from the Primary view representation context menu")]
fn copy_primary_view(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "copy_primary_view");
}

#[then("a new view representation appears with its generated name selected for editing")]
fn copied_name_selected(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "copied_name_selected");
}

#[then("Primary remains active")]
#[then("Primary is marked active")]
fn primary_view_active(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "primary_view_active");
}

#[when("the user enters \"Capture View\" and presses Enter")]
fn rename_copied_view(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "rename_copied_view");
}

#[then("the new view representation has the name \"Capture View\"")]
fn copied_view_renamed(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "copied_view_renamed");
}

#[when("the user double-clicks \"Capture View\"")]
fn activate_copied_view(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "activate_copied_view");
}

#[then("\"Capture View\" is marked active")]
fn copied_view_active(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "copied_view_active");
}

#[then("the View branch identifies \"Capture View\"")]
fn copied_view_branch_label(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "copied_view_branch_label");
}

#[when("the user double-clicks Primary")]
fn activate_primary_view(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "activate_primary_view");
}

#[then("the View branch identifies Primary")]
fn primary_view_branch_label(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "primary_view_branch_label");
}

#[given("The MCAD Software has an empty part with a copied view active")]
fn empty_part_with_active_copy(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "empty_part_with_active_copy");
}

#[given("Publish is checked in the copied view context menu")]
fn published_view_menu_open(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "published_view_menu_open");
}

#[when("the user chooses Publish from the copied view context menu")]
#[when("the user chooses Publish from the copied view context menu again")]
fn toggle_view_publication(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "toggle_view_publication");
}

#[then("Publish is unchecked when the context menu is reopened")]
fn view_publication_unchecked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "view_publication_unchecked");
}

#[then("Publish is checked when the context menu is reopened")]
fn view_publication_checked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "view_publication_checked");
}

#[then("the copied view remains active")]
fn published_copy_remains_active(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "published_copy_remains_active");
}

#[given("Primary is the active view representation")]
fn primary_active_before_copy(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "primary_active_before_copy");
}

#[given("an inactive copied view representation exists")]
fn inactive_view_copy(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "inactive_view_copy");
}

#[given("its camera autosave option is checked")]
fn copied_view_autosave_enabled(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "copied_view_autosave_enabled");
}

#[when("the user opens the copied view's context menu and expands Camera View")]
#[when("the user reopens the Camera View submenu")]
fn open_camera_submenu(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "open_camera_submenu");
}

#[then("Save Current Camera is unavailable")]
fn inactive_camera_save_unavailable(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "inactive_camera_save_unavailable");
}

#[then("Restore Saved Camera is available")]
fn inactive_camera_restore_available(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "inactive_camera_restore_available");
}

#[then("Autosave Camera is checked")]
fn camera_autosave_checked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "camera_autosave_checked");
}

#[then("Autosave Camera is unchecked")]
fn camera_autosave_unchecked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "camera_autosave_unchecked");
}

#[when("the user chooses Autosave Camera")]
#[when("the user chooses Autosave Camera again")]
fn toggle_camera_autosave(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "toggle_camera_autosave");
}

#[when("the user dismisses the menus")]
fn dismiss_view_menus(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "dismiss_view_menus");
}

#[then("Primary remains the active view")]
fn primary_stays_active(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "primary_stays_active");
}

#[given("a copied view representation is active")]
fn activate_copy_for_camera(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "activate_copy_for_camera");
}

#[given("the orientation indicator shows Front")]
fn camera_starts_front(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "camera_starts_front");
}

#[given("Autosave Camera is off for the active view")]
fn disable_active_camera_autosave(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "disable_active_camera_autosave");
}

#[when("the user chooses Save Current Camera from the active view's Camera View submenu")]
fn save_active_view_camera(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "save_active_view_camera");
}

#[when("the user changes the orientation to Top using the orientation control")]
fn camera_turns_to_top(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "camera_turns_to_top");
}

#[then("the orientation indicator shows Top")]
fn camera_indicates_top(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "camera_indicates_top");
}

#[when("the user chooses Restore Saved Camera from the active view's Camera View submenu")]
fn restore_active_view_camera(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "restore_active_view_camera");
}

#[then("the orientation indicator shows Front")]
fn camera_indicates_front(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "camera_indicates_front");
}

#[given("its annotation scale is Auto")]
fn active_view_scale_is_auto(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "active_view_scale_is_auto");
}

#[when("the user opens the active view's context menu and expands Annotation Scale")]
#[when("the user opens the active view's Annotation Scale submenu")]
#[when("the user reopens the active view's Annotation Scale submenu")]
#[when("the user reopens the Annotation Scale submenu")]
fn open_annotation_scale_menu(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "open_annotation_scale_menu");
}

#[then("Auto is checked")]
fn annotation_auto_checked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "annotation_auto_checked");
}

#[then("Auto is not checked")]
fn annotation_auto_unchecked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "annotation_auto_unchecked");
}

#[then("1:1 is checked")]
fn annotation_one_checked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "annotation_one_checked");
}

#[then("1:1 is not checked")]
fn annotation_one_unchecked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "annotation_one_unchecked");
}

#[then("fixed ratios and Custom are available")]
fn annotation_choices_available(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "annotation_choices_available");
}

#[when("the user chooses 1:1")]
fn choose_one_to_one(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "choose_one_to_one");
}

#[when("the user chooses Auto")]
#[when("the user selects Auto")]
fn choose_annotation_auto(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "choose_annotation_auto");
}

#[given("a copied view representation is active with annotation scale Auto")]
fn active_copy_with_auto_scale(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "active_copy_with_auto_scale");
}

#[when("the user chooses Custom")]
fn choose_custom_scale(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "choose_custom_scale");
}

#[then("the Edit Annotation Scale dialog opens with Auto selected")]
fn custom_scale_dialog_is_open(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "custom_scale_dialog_is_open");
}

#[when(expr = "the user replaces the scale with {string}")]
fn replace_custom_scale(world: &mut BddWorld, value: String) {
    set_kv(world, "mb.part_views.replace_custom_scale.value", value);
    step_op(world, "mb.part_views", "replace_custom_scale");
}

#[then(expr = "the scale field displays {string}")]
fn custom_scale_text(world: &mut BddWorld, value: String) {
    set_kv(world, "mb.part_views.custom_scale_text.value", value);
    step_check(world, "mb.part_views", "custom_scale_text");
}

#[when("the user confirms the dialog")]
fn confirm_custom_scale(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "confirm_custom_scale");
}

#[then("Custom is checked")]
fn custom_scale_checked(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "custom_scale_checked");
}

#[then("the Custom entry displays the equivalent decimal value 1.50")]
fn custom_scale_decimal(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "custom_scale_decimal");
}

#[then("the annotation scale submenu closes")]
fn scale_menu_closed(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "scale_menu_closed");
}

#[given("the Edit Annotation Scale dialog is open")]
fn open_custom_scale_dialog(world: &mut BddWorld) {
    step_op(world, "mb.part_views", "open_custom_scale_dialog");
}

#[then("the scale text is red")]
fn invalid_scale_is_red(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "invalid_scale_is_red");
}

#[then("the scale text returns to its normal color")]
fn valid_scale_is_not_red(world: &mut BddWorld) {
    step_check(world, "mb.part_views", "valid_scale_is_not_red");
}
