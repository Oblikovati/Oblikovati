// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part A (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a rectangular solid part and no active section view")]
#[given("a rectangular solid part with no active section view")]
#[given("the staged solid is visible and no section view is active")]
fn more_steps_solid_part_no_section(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_solid_part_no_section");
}

#[then("a plane preview and a toolbar with a Next arrow appear")]
#[then("a translucent plane, a section preview and a toolbar with Next appear")]
fn more_steps_plane_preview_and_next_appear(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_plane_preview_and_next_appear",
    );
}

#[when("I activate Next")]
fn more_steps_step_activate_next(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_step_activate_next");
}

#[then("the status prompt requests another work plane or face for sectioning")]
fn more_steps_status_requests_second_plane(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_status_requests_second_plane",
    );
}

#[when("I select a second perpendicular planar face")]
fn more_steps_select_second_perpendicular_face(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_select_second_perpendicular_face",
    );
}

#[then("the toolbar offers Section Plane 1 and Section Plane 2 controls")]
fn more_steps_toolbar_offers_plane1_plane2(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_toolbar_offers_plane1_plane2",
    );
}

#[then("the second plane and its section preview are displayed")]
#[then("the model preview shows section surfaces at the two planes")]
fn more_steps_two_planes_and_preview_displayed(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_two_planes_and_preview_displayed",
    );
}

#[then("the toolbar disappears and the quarter section remains displayed")]
fn more_steps_toolbar_disappears_quarter_remains(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_toolbar_disappears_quarter_remains",
    );
}

#[then("both section faces have a distinct cut-surface appearance")]
fn more_steps_both_section_faces_distinct(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_both_section_faces_distinct",
    );
}

#[given("the user creates and accepts a Quarter Section View using two perpendicular planar faces")]
fn more_steps_given_create_accept_quarter(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_given_create_accept_quarter",
    );
}

#[given(
    "the user requests Quarter Section View again, chooses Yes to edit and advances to the second plane"
)]
fn more_steps_given_reopen_quarter_plane2(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_given_reopen_quarter_plane2",
    );
}

#[given("an accepted quarter section is open for editing at its second plane")]
fn more_steps_given_quarter_open_at_plane2(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_given_quarter_open_at_plane2",
    );
}

#[when("I select Three Quarter Section View in the viewport toolbar")]
fn more_steps_select_three_quarter_in_toolbar(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_select_three_quarter_in_toolbar",
    );
}

#[then("the preview changes to the three-quarter section mode")]
fn more_steps_preview_changes_to_three_quarter(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_preview_changes_to_three_quarter",
    );
}

#[then("the section plane and toolbar remain available")]
fn more_steps_section_plane_and_toolbar_available(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_section_plane_and_toolbar_available",
    );
}

#[then("the previously accepted quarter section is restored")]
fn more_steps_previously_accepted_quarter_restored(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_previously_accepted_quarter_restored",
    );
}

#[given("the user expands the assembly-independent part Origin branch in the model browser")]
#[given("the user expands the part Origin branch in the model browser")]
fn more_steps_expand_origin_branch(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_expand_origin_branch");
}

#[when("I select the YZ origin work plane in the browser")]
fn more_steps_select_yz_in_browser(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_select_yz_in_browser");
}

#[when("I activate Next and select the XZ origin work plane in the browser")]
fn more_steps_activate_next_and_select_xz(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_activate_next_and_select_xz",
    );
}

#[then("the toolbar closes and the three-quarter section remains displayed")]
fn more_steps_toolbar_closes_three_quarter_remains(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_toolbar_closes_three_quarter_remains",
    );
}

#[when("I choose Three Quarter Section View and select the YZ origin work plane in the browser")]
fn more_steps_choose_three_quarter_and_yz(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_choose_three_quarter_and_yz",
    );
}

#[then("the selected work plane is highlighted")]
fn more_steps_selected_work_plane_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_selected_work_plane_highlighted",
    );
}

#[then("the first-plane editing toolbar appears")]
fn more_steps_first_plane_toolbar_appears(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_first_plane_toolbar_appears",
    );
}

#[given("a section view is active")]
fn more_steps_given_section_active(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_given_section_active");
}

#[when("I request another section view and cancel the existing-section prompt")]
fn more_steps_request_another_and_cancel_prompt(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_request_another_and_cancel_prompt",
    );
}

#[then("the existing section view remains displayed")]
fn more_steps_existing_section_remains_displayed(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_existing_section_remains_displayed",
    );
}

#[when("I request another section view and choose No in the existing-section prompt")]
fn more_steps_request_another_and_choose_no(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_request_another_and_choose_no",
    );
}

#[then("the existing section is removed and setup for a new section begins")]
fn more_steps_existing_removed_setup_begins(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_existing_removed_setup_begins",
    );
}

#[when("I choose Delete Section View")]
fn more_steps_step_choose_delete_section(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_step_choose_delete_section",
    );
}

#[then("the complete unsectioned model is displayed")]
fn more_steps_complete_unsectioned_displayed(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_complete_unsectioned_displayed",
    );
}

#[when("I create and accept a half section through a planar face of the solid")]
fn more_steps_when_create_accept_half(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_when_create_accept_half");
}

#[when("I save the part and close it")]
fn more_steps_save_and_close_part(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_save_and_close_part");
}

#[when("I reopen the saved part in the same design view")]
fn more_steps_reopen_saved_part(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_reopen_saved_part");
}

#[then("the section view state follows the saved design view")]
fn more_steps_section_follows_saved_design_view(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_section_follows_saved_design_view",
    );
}

#[given("the user creates a visible work plane offset 5 mm from a planar face")]
fn more_steps_create_visible_offset_work_plane(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_create_visible_offset_work_plane",
    );
}

#[given("a sectioned part with a visible work plane")]
fn more_steps_given_sectioned_with_work_plane(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_given_sectioned_with_work_plane",
    );
}

#[when("I turn off User Work Planes in Object Visibility")]
#[when("I turn User Work Planes back on")]
fn more_steps_toggle_user_work_planes_in_visibility(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_toggle_user_work_planes_in_visibility",
    );
}
