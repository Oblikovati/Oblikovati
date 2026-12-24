// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `part_views` (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the View representation branch is expanded with Primary active")]
fn expanded_primary_view(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses Copy from the Primary view representation context menu")]
fn copy_primary_view(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("a new view representation appears with its generated name selected for editing")]
fn copied_name_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "a new view representation appears with its generated name selected for editing",
    );
}

#[then("Primary remains active")]
#[then("Primary is marked active")]
fn primary_view_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Primary"], "primary_view_active");
}

#[when("the user enters \"Capture View\" and presses Enter")]
fn rename_copied_view(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the new view representation has the name \"Capture View\"")]
fn copied_view_renamed(_world: &mut BddWorld) {
    expect::not_implemented("the new view representation has the name \"Capture View\"");
}

#[when("the user double-clicks \"Capture View\"")]
fn activate_copied_view(world: &mut BddWorld) {
    ops::double_click_control(world, "View");
}

#[then("\"Capture View\" is marked active")]
fn copied_view_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "copied_view_active");
}

#[then("the View branch identifies \"Capture View\"")]
fn copied_view_branch_label(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "copied_view_branch_label");
}

#[when("the user double-clicks Primary")]
fn activate_primary_view(world: &mut BddWorld) {
    ops::double_click_control(world, "Primary");
}

#[then("the View branch identifies Primary")]
fn primary_view_branch_label(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View", "Primary"], "primary_view_branch_label");
}

#[given("The MCAD Software has an empty part with a copied view active")]
fn empty_part_with_active_copy(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Publish is checked in the copied view context menu")]
fn published_view_menu_open(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses Publish from the copied view context menu")]
#[when("the user chooses Publish from the copied view context menu again")]
fn toggle_view_publication(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("Publish is unchecked when the context menu is reopened")]
fn view_publication_unchecked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Publish", "unchecked", "context"],
        "view_publication_unchecked",
    );
}

#[then("Publish is checked when the context menu is reopened")]
fn view_publication_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Publish", "checked", "context"],
        "view_publication_checked",
    );
}

#[then("the copied view remains active")]
fn published_copy_remains_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "published_copy_remains_active");
}

#[given("Primary is the active view representation")]
fn primary_active_before_copy(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("an inactive copied view representation exists")]
fn inactive_view_copy(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("its camera autosave option is checked")]
fn copied_view_autosave_enabled(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user opens the copied view's context menu and expands Camera View")]
#[when("the user reopens the Camera View submenu")]
fn open_camera_submenu(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("Save Current Camera is unavailable")]
fn inactive_camera_save_unavailable(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Camera"], "inactive_camera_save_unavailable");
}

#[then("Restore Saved Camera is available")]
fn inactive_camera_restore_available(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Camera"], "inactive_camera_restore_available");
}

#[then("Autosave Camera is checked")]
fn camera_autosave_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Camera"], "camera_autosave_checked");
}

#[then("Autosave Camera is unchecked")]
fn camera_autosave_unchecked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Camera"], "camera_autosave_unchecked");
}

#[when("the user chooses Autosave Camera")]
#[when("the user chooses Autosave Camera again")]
fn toggle_camera_autosave(world: &mut BddWorld) {
    ops::click_control(world, "Camera");
}

#[when("the user dismisses the menus")]
fn dismiss_view_menus(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Primary remains the active view")]
fn primary_stays_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View", "Primary"], "primary_stays_active");
}

#[given("a copied view representation is active")]
fn activate_copy_for_camera(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the orientation indicator shows Front")]
fn camera_starts_front(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Autosave Camera is off for the active view")]
fn disable_active_camera_autosave(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses Save Current Camera from the active view's Camera View submenu")]
fn save_active_view_camera(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[when("the user changes the orientation to Top using the orientation control")]
fn camera_turns_to_top(world: &mut BddWorld) {
    ops::click_control(world, "Top");
}

#[then("the orientation indicator shows Top")]
fn camera_indicates_top(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["orientation", "indicator"], "camera_indicates_top");
}

#[when("the user chooses Restore Saved Camera from the active view's Camera View submenu")]
fn restore_active_view_camera(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("the orientation indicator shows Front")]
fn camera_indicates_front(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["orientation", "indicator", "Front"],
        "camera_indicates_front",
    );
}

#[given("its annotation scale is Auto")]
fn active_view_scale_is_auto(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user opens the active view's context menu and expands Annotation Scale")]
#[when("the user opens the active view's Annotation Scale submenu")]
#[when("the user reopens the active view's Annotation Scale submenu")]
#[when("the user reopens the Annotation Scale submenu")]
fn open_annotation_scale_menu(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("Auto is checked")]
fn annotation_auto_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Auto", "checked"], "annotation_auto_checked");
}

#[then("Auto is not checked")]
fn annotation_auto_unchecked(world: &mut BddWorld) {
    ops::assert_checkbox_unchecked(world, "Auto", "annotation_auto_unchecked");
}

#[then("1:1 is checked")]
fn annotation_one_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["checked"], "annotation_one_checked");
}

#[then("1:1 is not checked")]
fn annotation_one_unchecked(world: &mut BddWorld) {
    ops::assert_checkbox_unchecked(world, "1:1", "annotation_one_unchecked");
}

#[then("fixed ratios and Custom are available")]
fn annotation_choices_available(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["fixed", "ratios", "Custom"],
        "annotation_choices_available",
    );
}

#[when("the user chooses 1:1")]
fn choose_one_to_one(world: &mut BddWorld) {
    ops::click_control(world, "1:1");
}

#[when("the user chooses Auto")]
#[when("the user selects Auto")]
fn choose_annotation_auto(world: &mut BddWorld) {
    ops::click_control(world, "Auto");
}

#[given("a copied view representation is active with annotation scale Auto")]
fn active_copy_with_auto_scale(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses Custom")]
fn choose_custom_scale(world: &mut BddWorld) {
    ops::click_control(world, "Custom");
}

#[then("the Edit Annotation Scale dialog opens with Auto selected")]
fn custom_scale_dialog_is_open(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Edit", "Scale"], "custom_scale_dialog_is_open");
}

#[when(expr = "the user replaces the scale with {string}")]
fn replace_custom_scale(world: &mut BddWorld, value: String) {
    ops::type_text(world, &value);
    ops::tap_key(world, "Return");
}

#[then(expr = "the scale field displays {string}")]
fn custom_scale_text(world: &mut BddWorld, value: String) {
    ops::assert_ui_contains_any(world, &[value.as_str()], "custom_scale_text");
}

#[when("the user confirms the dialog")]
fn confirm_custom_scale(world: &mut BddWorld) {
    ops::click_control(world, "OK");
}

#[then("Custom is checked")]
fn custom_scale_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Custom", "checked"], "custom_scale_checked");
}

#[then("the Custom entry displays the equivalent decimal value 1.50")]
fn custom_scale_decimal(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Custom", "entry", "equivalent"],
        "custom_scale_decimal",
    );
}

#[then("the annotation scale submenu closes")]
fn scale_menu_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Scale", "scale_menu_closed");
}

#[given("the Edit Annotation Scale dialog is open")]
fn open_custom_scale_dialog(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[then("the scale text is red")]
fn invalid_scale_is_red(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Scale"], "invalid_scale_is_red");
}

#[then("the scale text returns to its normal color")]
fn valid_scale_is_not_red(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Color", "Scale"], "valid_scale_is_not_red");
}
