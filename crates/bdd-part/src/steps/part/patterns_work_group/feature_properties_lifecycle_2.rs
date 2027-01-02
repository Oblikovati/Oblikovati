// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties (part 4: work plane, freeform lifecycle) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_count_at_least, top_planar_face, work_plane_count},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command, right_click_part_widget,
        },
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the command returns to Ready without adding a work plane")]
fn returns_to_ready_without_work_plane(world: &mut BddWorld) {
    assert_panel_closed(world, "Work Plane");
}

#[given("the command is waiting for a reference in a part with an accepted solid")]
fn waiting_for_reference_with_solid(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
    assert_widget_visible(world, "Work Plane");
}

#[when("the user selects the top planar face")]
fn select_top_planar_face(world: &mut BddWorld) {
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
}

#[then("an in-canvas distance field and plane preview appear")]
fn offset_plane_field_and_preview_appear(world: &mut BddWorld) {
    expect::panel_open(world, &["Work Plane"], true);
    expect::text_shown(world, &["Work Plane", "Distance"]);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("a new work plane appears in the model browser and the command returns to Ready")]
fn new_work_plane_in_browser(world: &mut BddWorld) {
    assert!(work_plane_count(world) >= 1, "expected work plane");
    assert_panel_closed(world, "Work Plane");
}

#[given(
    "the user creates a default freeform Box on XY Plane, finishes Freeform and reopens Form1 for editing"
)]
fn create_default_freeform_box_and_reopen(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    panel::pick_row(world, "Plane", "XY Plane");
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
    right_click_part_widget(world, "Form1");
    panel::press(world, "Edit Feature", "list item");
}

#[given("the previously accepted freeform Box is open for editing")]
#[given("the freeform body is open for editing")]
fn freeform_body_open_for_editing(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[when("the user starts another Box and provides its placement and center")]
fn start_another_freeform_box(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    panel::pick_row(world, "Plane", "XY Plane");
}

#[then("its task dialog and pending preview are shown")]
fn freeform_box_dialog_and_preview_shown(world: &mut BddWorld) {
    expect::panel_open(world, &["Freeform Box"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user cancels the Box dialog")]
fn cancel_box_dialog(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
}

#[then("the second preview is removed and Freeform remains active with the prior form")]
fn second_box_removed_freeform_active(world: &mut BddWorld) {
    assert_panel_closed(world, "Box");
    assert_text_visible(world, "Freeform");
}

#[given("the user starts a freeform Box, selects XY Plane and places its center")]
fn start_freeform_box_xy_center(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    panel::pick_row(world, "Plane", "XY Plane");
}

#[given("the Box has a valid preview and its task dialog is open")]
fn box_has_valid_preview(world: &mut BddWorld) {
    assert_widget_visible(world, "Box");
}

#[when("the user accepts the Box")]
fn accept_freeform_box(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("the new form is active in the Freeform workspace")]
fn new_form_active_in_freeform(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[when("the user chooses Finish Freeform")]
fn choose_finish_freeform(world: &mut BddWorld) {
    click_part_widget(world, "Finish Freeform");
}

#[then("the part workspace resumes with the accepted form present")]
fn part_workspace_resumes_with_form(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user clicks Toggle Translucent")]
fn click_toggle_translucent(world: &mut BddWorld) {
    if world.find_widget("Toggle Translucent").is_err() {
        click_part_widget(world, "Freeform");
    }
    click_part_widget(world, "Toggle Translucent");
}

#[then("the form display changes without opening a definition window")]
fn form_display_changes_no_dialog(world: &mut BddWorld) {
    expect::widget_checked(world, &["Toggle Translucent"], true);
    // The edit of the form has its own window, which was open before the click.
    expect::panel_open(world, &["Edit Freeform Box"], true);
    let nodes = world.query_widgets().expect("query widgets");
    let is_dialog = |role: &str| ["dialog", "window", "panel"].contains(&role);
    let definition = nodes
        .iter()
        .find(|node| node.name == "Freeform Box" && is_dialog(&node.role));
    assert!(definition.is_none(), "a new window: {definition:?}");
}

#[then("Freeform remains active")]
fn freeform_remains_active(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}
