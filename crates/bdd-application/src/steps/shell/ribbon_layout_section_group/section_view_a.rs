// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part A (#4307).

use super::common::*;
use super::section_look as look;
use crate::steps::shell::live_controls::{await_control, eventually};
use crate::steps::shell::shared::list_documents;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::ExecuteCommandArgs;

#[given("a rectangular solid part and no active section view")]
#[given("a rectangular solid part with no active section view")]
#[given("the staged solid is visible and no section view is active")]
fn more_steps_solid_part_no_section(world: &mut BddWorld) {
    ensure_live_part(world);
    look::expect_toolbar(world, false);
    look::expect_cut(world, false);
}

#[then("a plane preview and a toolbar with a Next arrow appear")]
#[then("a translucent plane, a section preview and a toolbar with Next appear")]
fn more_steps_plane_preview_and_next_appear(world: &mut BddWorld) {
    look::expect_plane(world, true);
    look::expect_cut(world, true);
    expect::text_shown(world, &["Next"]);
}

#[when("I activate Next")]
fn more_steps_step_activate_next(world: &mut BddWorld) {
    click_control(world, "Next >");
}

#[then("the status prompt requests another work plane or face for sectioning")]
fn more_steps_status_requests_second_plane(world: &mut BddWorld) {
    expect::status(world, &["another work plane or face"]);
}

#[when("I select a second perpendicular planar face")]
fn more_steps_select_second_perpendicular_face(world: &mut BddWorld) {
    look::pick_face(world, 1);
}

#[then("the toolbar offers Section Plane 1 and Section Plane 2 controls")]
fn more_steps_toolbar_offers_plane1_plane2(world: &mut BddWorld) {
    expect::text_shown(world, &["Section Plane 1", "Section Plane 2"]);
}

#[then("the second plane and its section preview are displayed")]
#[then("the model preview shows section surfaces at the two planes")]
fn more_steps_two_planes_and_preview_displayed(world: &mut BddWorld) {
    look::expect_plane(world, true);
    look::expect_cut(world, true);
    expect::text_shown(world, &["Section Plane 2"]);
}

#[then("the toolbar disappears and the quarter section remains displayed")]
fn more_steps_toolbar_disappears_quarter_remains(world: &mut BddWorld) {
    look::expect_accepted(world);
}

#[then("both section faces have a distinct cut-surface appearance")]
fn more_steps_both_section_faces_distinct(world: &mut BddWorld) {
    look::expect_cut_faces(world);
}

#[given("the user creates and accepts a Quarter Section View using two perpendicular planar faces")]
fn more_steps_given_create_accept_quarter(world: &mut BddWorld) {
    create_and_accept_quarter_section(world);
}

#[given(
    "the user requests Quarter Section View again, chooses Yes to edit and advances to the second plane"
)]
fn more_steps_given_reopen_quarter_plane2(world: &mut BddWorld) {
    edit_existing_section(world, "Quarter Section View");
    click_control(world, "Section Plane 2");
    look::keep(world, look::BEFORE);
}

#[given("an accepted quarter section is open for editing at its second plane")]
fn more_steps_given_quarter_open_at_plane2(world: &mut BddWorld) {
    look::expect_toolbar(world, true);
    look::expect_plane(world, true);
}

#[when("I select Three Quarter Section View in the viewport toolbar")]
fn more_steps_select_three_quarter_in_toolbar(world: &mut BddWorld) {
    click_control(world, "Three Quarter Section View");
}

#[then("the preview changes to the three-quarter section mode")]
fn more_steps_preview_changes_to_three_quarter(world: &mut BddWorld) {
    let _ = await_control(world, "button", "Quarter Section View");
    look::expect_as_kept(world, look::BEFORE, false);
}

#[then("the section plane and toolbar remain available")]
fn more_steps_section_plane_and_toolbar_available(world: &mut BddWorld) {
    look::expect_plane(world, true);
    look::expect_toolbar(world, true);
}

#[then("the previously accepted quarter section is restored")]
fn more_steps_previously_accepted_quarter_restored(world: &mut BddWorld) {
    look::expect_accepted(world);
    look::expect_as_kept(world, look::ACCEPTED, true);
}

#[given("the user expands the assembly-independent part Origin branch in the model browser")]
#[given("the user expands the part Origin branch in the model browser")]
fn more_steps_expand_origin_branch(world: &mut BddWorld) {
    ensure_live_part(world);
    ensure_origin_expanded(world);
    expect::browser_rows(world, &["YZ Plane", "XZ Plane"], true);
}

#[when("I select the YZ origin work plane in the browser")]
fn more_steps_select_yz_in_browser(world: &mut BddWorld) {
    select_browser_origin_plane(world, "YZ Plane");
}

#[when("I activate Next and select the XZ origin work plane in the browser")]
fn more_steps_activate_next_and_select_xz(world: &mut BddWorld) {
    click_control(world, "Next >");
    select_browser_origin_plane(world, "XZ Plane");
}

#[then("the toolbar closes and the three-quarter section remains displayed")]
fn more_steps_toolbar_closes_three_quarter_remains(world: &mut BddWorld) {
    look::expect_accepted(world);
}

#[when("I choose Three Quarter Section View and select the YZ origin work plane in the browser")]
fn more_steps_choose_three_quarter_and_yz(world: &mut BddWorld) {
    choose_section_view_mode(world, "Three Quarter Section View");
    select_browser_origin_plane(world, "YZ Plane");
}

#[then("the selected work plane is highlighted")]
fn more_steps_selected_work_plane_highlighted(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[then("the first-plane editing toolbar appears")]
fn more_steps_first_plane_toolbar_appears(world: &mut BddWorld) {
    look::expect_toolbar(world, true);
    expect::text_shown(world, &["Next"]);
}

#[given("a section view is active")]
fn more_steps_given_section_active(world: &mut BddWorld) {
    look::expect_accepted(world);
}

#[when("I request another section view and cancel the existing-section prompt")]
fn more_steps_request_another_and_cancel_prompt(world: &mut BddWorld) {
    choose_section_view_mode(world, "Half Section View");
    click_control(world, "Cancel");
}

#[then("the existing section view remains displayed")]
fn more_steps_existing_section_remains_displayed(world: &mut BddWorld) {
    look::expect_accepted(world);
    look::expect_as_kept(world, look::ACCEPTED, true);
}

#[when("I request another section view and choose No in the existing-section prompt")]
fn more_steps_request_another_and_choose_no(world: &mut BddWorld) {
    choose_section_view_mode(world, "Half Section View");
    click_control(world, "No");
}

#[then("the existing section is removed and setup for a new section begins")]
fn more_steps_existing_removed_setup_begins(world: &mut BddWorld) {
    look::expect_cut(world, false);
    expect::status(world, &["Select a work plane or face for sectioning"]);
}

#[when("I choose Delete Section View")]
fn more_steps_step_choose_delete_section(world: &mut BddWorld) {
    choose_section_view_mode(world, "Delete Section View");
}

#[then("the complete unsectioned model is displayed")]
fn more_steps_complete_unsectioned_displayed(world: &mut BddWorld) {
    look::expect_cut(world, false);
    expect::solid_visible(world);
}

#[when("I create and accept a half section through a planar face of the solid")]
fn more_steps_when_create_accept_half(world: &mut BddWorld) {
    create_and_accept_half_section(world);
}

#[when("I save the part and close it")]
fn more_steps_save_and_close_part(world: &mut BddWorld) {
    click_control(world, "Save");
    eventually("saved part", || {
        let dirty = verify::active_doc(world).dirty;
        (!dirty)
            .then_some(())
            .ok_or_else(|| "expected no unsaved change".to_owned())
    });
    press_live_combo(world, "Control", "w");
    eventually("closed part", || {
        let open = list_documents(world);
        open.is_empty()
            .then_some(())
            .ok_or_else(|| format!("expected no document, got {open:?}"))
    });
}

#[when("I reopen the saved part in the same design view")]
fn more_steps_reopen_saved_part(world: &mut BddWorld) {
    let path = world.shell.active_document_path.clone();
    let path = path.expect("the path of the saved part");
    let _ = crate::steps::shell::open_document_wire(world, &path);
}

#[then("the section view state follows the saved design view")]
fn more_steps_section_follows_saved_design_view(world: &mut BddWorld) {
    look::expect_accepted(world);
}

#[given("the user creates a visible work plane offset 5 mm from a planar face")]
fn more_steps_create_visible_offset_work_plane(world: &mut BddWorld) {
    ensure_live_part(world);
    start_offset_plane(world);
    expect::panel_open(world, &["Work Plane: Offset from Plane"], true);
    look::click_top_face(world);
    expect::text_shown(world, &["Offset Distance"]);
    enter_value(world, "Offset Distance", "5 mm");
    expect::browser_rows(world, &["Work Plane 2"], true);
}

fn start_offset_plane(world: &BddWorld) {
    let command = ExecuteCommandArgs {
        id: "WorkPlane.Offset".to_owned(),
    };
    let started = world
        .client()
        .expect("wire client")
        .commands()
        .execute(&command);
    let started = started.expect("commands.execute WorkPlane.Offset");
    assert!(
        started.ok,
        "WorkPlane.Offset: expected a started command, got {started:?}"
    );
}

#[given("a sectioned part with a visible work plane")]
fn more_steps_given_sectioned_with_work_plane(world: &mut BddWorld) {
    look::expect_accepted(world);
    look::keep(world, look::ACCEPTED);
}

#[when("I turn off User Work Planes in Object Visibility")]
#[when("I turn User Work Planes back on")]
fn more_steps_toggle_user_work_planes_in_visibility(world: &mut BddWorld) {
    use crate::steps::shell::live_controls::{click_menu_row, control};
    ensure_view_ribbon_tab(world);
    if control(world, "check box", "User Work Planes").is_err()
        && control(world, "list item", "User Work Planes").is_err()
    {
        click_control(world, "Object Visibility");
    }
    click_menu_row(world, "User Work Planes");
}
