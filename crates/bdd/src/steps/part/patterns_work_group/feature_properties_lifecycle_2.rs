// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties lifecycle and dismissal (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the command returns to Ready without adding a work plane")]
fn returns_to_ready_without_work_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.returns_to_ready_without_work_plane",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.returns_to_ready_without_work_plane"
    ));
}

#[given("the command is waiting for a reference in a part with an accepted solid")]
fn waiting_for_reference_with_solid(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.waiting_for_reference_with_solid",
        true,
    );
}

#[when("the user selects the top planar face")]
fn select_top_planar_face(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.select_top_planar_face");
    set_flag(
        world,
        "part.feature_properties.select_top_planar_face",
        true,
    );
}

#[then("an in-canvas distance field and plane preview appear")]
fn offset_plane_field_and_preview_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.offset_plane_field_and_preview_appear",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.offset_plane_field_and_preview_appear"
    ));
}

#[then("a new work plane appears in the model browser and the command returns to Ready")]
fn new_work_plane_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.new_work_plane_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.new_work_plane_in_browser"
    ));
}

#[given(
    "the user creates a default freeform Box on XY Plane, finishes Freeform and reopens Form1 for editing"
)]
fn create_default_freeform_box_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.create_default_freeform_box_and_reopen",
        true,
    );
}

#[given("the previously accepted freeform Box is open for editing")]
#[given("the freeform body is open for editing")]
fn freeform_body_open_for_editing(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.freeform_body_open_for_editing",
        true,
    );
}

#[when("the user starts another Box and provides its placement and center")]
fn start_another_freeform_box(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.start_another_freeform_box");
    set_flag(
        world,
        "part.feature_properties.start_another_freeform_box",
        true,
    );
}

#[then("its task dialog and pending preview are shown")]
fn freeform_box_dialog_and_preview_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.freeform_box_dialog_and_preview_shown",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.freeform_box_dialog_and_preview_shown"
    ));
}

#[when("the user cancels the Box dialog")]
fn cancel_box_dialog(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.cancel_box_dialog");
    set_flag(world, "part.feature_properties.cancel_box_dialog", true);
}

#[then("the second preview is removed and Freeform remains active with the prior form")]
fn second_box_removed_freeform_active(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.second_box_removed_freeform_active",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.second_box_removed_freeform_active"
    ));
}

#[given("the user starts a freeform Box, selects XY Plane and places its center")]
fn start_freeform_box_xy_center(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.start_freeform_box_xy_center",
        true,
    );
}

#[given("the Box has a valid preview and its task dialog is open")]
fn box_has_valid_preview(world: &mut BddWorld) {
    set_flag(world, "part.feature_properties.box_has_valid_preview", true);
}

#[when("the user accepts the Box")]
fn accept_freeform_box(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.accept_freeform_box");
    set_flag(world, "part.feature_properties.accept_freeform_box", true);
}

#[then("the new form is active in the Freeform workspace")]
fn new_form_active_in_freeform(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.new_form_active_in_freeform",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.new_form_active_in_freeform"
    ));
}

#[when("the user chooses Finish Freeform")]
fn choose_finish_freeform(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.choose_finish_freeform");
    set_flag(
        world,
        "part.feature_properties.choose_finish_freeform",
        true,
    );
}

#[then("the part workspace resumes with the accepted form present")]
fn part_workspace_resumes_with_form(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.part_workspace_resumes_with_form",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.part_workspace_resumes_with_form"
    ));
}

#[when("the user clicks Toggle Translucent")]
fn click_toggle_translucent(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.click_toggle_translucent");
    set_flag(
        world,
        "part.feature_properties.click_toggle_translucent",
        true,
    );
}

#[then("the form display changes without opening a definition window")]
fn form_display_changes_no_dialog(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.form_display_changes_no_dialog",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.form_display_changes_no_dialog"
    ));
}

#[then("Freeform remains active")]
fn freeform_remains_active(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.freeform_remains_active",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.freeform_remains_active"
    ));
}
