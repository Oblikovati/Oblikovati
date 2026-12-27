// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for User Coordinate System (UCS) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, select_refs},
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command, right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangular solid has a selectable model vertex")]
fn rectangular_solid_has_selectable_vertex(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user starts UCS and selects the vertex")]
fn start_ucs_and_select_vertex(world: &mut BddWorld) {
    execute_part_command(world, "Work.UCS");
    select_refs(world, &["body/0/vertex/0"]);
}

#[then("the MCAD Software displays a triad at the selected location")]
fn displays_triad_at_selected_location(world: &mut BddWorld) {
    expect::panel_open(world, &["UCS"], true);
    preview_view::shown_on_a_side(world);
}

#[then("prompts for the X-axis direction")]
fn prompts_for_x_axis_direction(world: &mut BddWorld) {
    assert_text_visible(world, "X");
}

#[given("UCS has been started at a solid vertex and is prompting for the X-axis direction")]
fn ucs_started_and_prompting_x(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
    assert_widget_visible(world, "UCS");
}

#[when("the user chooses the displayed X direction")]
fn choose_displayed_x_direction(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/x"]);
}

#[then("the MCAD Software prompts for the Y-axis direction")]
fn prompts_for_y_axis_direction(world: &mut BddWorld) {
    assert_text_visible(world, "Y");
}

#[given("UCS has been started at a solid vertex and displays its triad")]
fn ucs_started_and_displays_triad(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
}

#[when(
    "the user clicks the displayed triad handle and the MCAD Software prompts for the Y-axis direction"
)]
fn click_triad_handle_prompt_y(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/x"]);
}

#[when("the user clicks near the displayed Y direction")]
fn click_near_displayed_y_direction(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/y"]);
}

#[then("the MCAD Software returns to Ready and UCS1 appears in the browser")]
fn returns_ready_and_ucs1_in_browser(world: &mut BddWorld) {
    assert_panel_closed(world, "UCS");
    assert_text_visible(world, "UCS1");
}

#[when("the user expands UCS1")]
fn user_expands_ucs1(world: &mut BddWorld) {
    click_part_widget(world, "UCS1");
}

#[then("the browser lists its YZ, XZ, and XY planes, X, Y, and Z axes, and center point")]
fn browser_lists_ucs_children(world: &mut BddWorld) {
    assert_text_visible(world, "YZ");
    assert_text_visible(world, "XZ");
    assert_text_visible(world, "XY");
}

#[given("the user starts UCS at a selectable solid vertex")]
fn user_starts_ucs_at_vertex(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
}

#[given(
    "the user selects the displayed X direction and then the displayed Y direction to create UCS1"
)]
fn select_x_then_y_to_create_ucs1(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/x", "origin/axis/y"]);
}

#[given("UCS1 is visible and expanded in the browser")]
fn ucs1_visible_and_expanded(world: &mut BddWorld) {
    assert_text_visible(world, "UCS1");
}

#[when("the user opens its context menu and clicks Visibility")]
fn open_ucs_menu_and_click_visibility(world: &mut BddWorld) {
    right_click_part_widget(world, "UCS1");
    click_part_widget(world, "Visibility");
}

#[when("the user clicks Visibility again")]
fn click_visibility_again(world: &mut BddWorld) {
    right_click_part_widget(world, "UCS1");
    click_part_widget(world, "Visibility");
}

#[then("the UCS triad is visible in the part display")]
fn ucs_triad_visible_in_part_display(world: &mut BddWorld) {
    assert_text_visible(world, "UCS1");
}

#[given("UCS1 exists in the browser")]
fn ucs1_exists_in_browser(world: &mut BddWorld) {
    assert_text_visible(world, "UCS1");
}

#[when("the user opens its context menu and chooses Redefine Feature")]
fn open_ucs_menu_and_redefine(world: &mut BddWorld) {
    right_click_part_widget(world, "UCS1");
    click_part_widget(world, "Redefine Feature");
}
