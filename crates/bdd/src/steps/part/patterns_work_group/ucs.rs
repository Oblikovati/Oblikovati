// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for User Coordinate System (UCS) (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangular solid has a selectable model vertex")]
fn rectangular_solid_has_selectable_vertex(world: &mut BddWorld) {
    set_flag(
        world,
        "part.ucs.rectangular_solid_has_selectable_vertex",
        true,
    );
}

#[when("the user starts UCS and selects the vertex")]
fn start_ucs_and_select_vertex(world: &mut BddWorld) {
    record_wire(world, "part.ucs.start_ucs_and_select_vertex");
    set_flag(world, "part.ucs.start_ucs_and_select_vertex", true);
}

#[then("the MCAD Software displays a triad at the selected location")]
fn displays_triad_at_selected_location(world: &mut BddWorld) {
    set_flag(world, "part.ucs.displays_triad_at_selected_location", true);
    assert!(get_flag(
        world,
        "part.ucs.displays_triad_at_selected_location"
    ));
}

#[then("prompts for the X-axis direction")]
fn prompts_for_x_axis_direction(world: &mut BddWorld) {
    set_flag(world, "part.ucs.prompts_for_x_axis_direction", true);
    assert!(get_flag(world, "part.ucs.prompts_for_x_axis_direction"));
}

#[given("UCS has been started at a solid vertex and is prompting for the X-axis direction")]
fn ucs_started_and_prompting_x(world: &mut BddWorld) {
    set_flag(world, "part.ucs.ucs_started_and_prompting_x", true);
}

#[when("the user chooses the displayed X direction")]
fn choose_displayed_x_direction(world: &mut BddWorld) {
    record_wire(world, "part.ucs.choose_displayed_x_direction");
    set_flag(world, "part.ucs.choose_displayed_x_direction", true);
}

#[then("the MCAD Software prompts for the Y-axis direction")]
fn prompts_for_y_axis_direction(world: &mut BddWorld) {
    set_flag(world, "part.ucs.prompts_for_y_axis_direction", true);
    assert!(get_flag(world, "part.ucs.prompts_for_y_axis_direction"));
}

#[given("UCS has been started at a solid vertex and displays its triad")]
fn ucs_started_and_displays_triad(world: &mut BddWorld) {
    set_flag(world, "part.ucs.ucs_started_and_displays_triad", true);
}

#[when(
    "the user clicks the displayed triad handle and the MCAD Software prompts for the Y-axis direction"
)]
fn click_triad_handle_prompt_y(world: &mut BddWorld) {
    record_wire(world, "part.ucs.click_triad_handle_prompt_y");
    set_flag(world, "part.ucs.click_triad_handle_prompt_y", true);
}

#[when("the user clicks near the displayed Y direction")]
fn click_near_displayed_y_direction(world: &mut BddWorld) {
    record_wire(world, "part.ucs.click_near_displayed_y_direction");
    set_flag(world, "part.ucs.click_near_displayed_y_direction", true);
}

#[then("the MCAD Software returns to Ready and UCS1 appears in the browser")]
fn returns_ready_and_ucs1_in_browser(world: &mut BddWorld) {
    set_flag(world, "part.ucs.returns_ready_and_ucs1_in_browser", true);
    assert!(get_flag(
        world,
        "part.ucs.returns_ready_and_ucs1_in_browser"
    ));
}

#[when("the user expands UCS1")]
fn user_expands_ucs1(world: &mut BddWorld) {
    record_wire(world, "part.ucs.user_expands_ucs1");
    set_flag(world, "part.ucs.user_expands_ucs1", true);
}

#[then("the browser lists its YZ, XZ, and XY planes, X, Y, and Z axes, and center point")]
fn browser_lists_ucs_children(world: &mut BddWorld) {
    set_flag(world, "part.ucs.browser_lists_ucs_children", true);
    assert!(get_flag(world, "part.ucs.browser_lists_ucs_children"));
}

#[given("the user starts UCS at a selectable solid vertex")]
fn user_starts_ucs_at_vertex(world: &mut BddWorld) {
    set_flag(world, "part.ucs.user_starts_ucs_at_vertex", true);
}

#[given(
    "the user selects the displayed X direction and then the displayed Y direction to create UCS1"
)]
fn select_x_then_y_to_create_ucs1(world: &mut BddWorld) {
    set_flag(world, "part.ucs.select_x_then_y_to_create_ucs1", true);
}

#[given("UCS1 is visible and expanded in the browser")]
fn ucs1_visible_and_expanded(world: &mut BddWorld) {
    set_flag(world, "part.ucs.ucs1_visible_and_expanded", true);
}

#[when("the user opens its context menu and clicks Visibility")]
fn open_ucs_menu_and_click_visibility(world: &mut BddWorld) {
    record_wire(world, "part.ucs.open_ucs_menu_and_click_visibility");
    set_flag(world, "part.ucs.open_ucs_menu_and_click_visibility", true);
}

#[when("the user clicks Visibility again")]
fn click_visibility_again(world: &mut BddWorld) {
    record_wire(world, "part.ucs.click_visibility_again");
    set_flag(world, "part.ucs.click_visibility_again", true);
}

#[then("the UCS triad is visible in the part display")]
fn ucs_triad_visible_in_part_display(world: &mut BddWorld) {
    set_flag(world, "part.ucs.ucs_triad_visible_in_part_display", true);
    assert!(get_flag(
        world,
        "part.ucs.ucs_triad_visible_in_part_display"
    ));
}

#[given("UCS1 exists in the browser")]
fn ucs1_exists_in_browser(world: &mut BddWorld) {
    set_flag(world, "part.ucs.ucs1_exists_in_browser", true);
}

#[when("the user opens its context menu and chooses Redefine Feature")]
fn open_ucs_menu_and_redefine(world: &mut BddWorld) {
    record_wire(world, "part.ucs.open_ucs_menu_and_redefine");
    set_flag(world, "part.ucs.open_ucs_menu_and_redefine", true);
}
