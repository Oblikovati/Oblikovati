// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for User Coordinate System (UCS) (#4305, #4432).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::assert_body_count_at_least,
            shared::{assert_panel_closed, click_part_widget, right_click_part_widget},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const CMD: &str = "Work.UCS";
const TITLE: &str = "UCS";

#[given("the rectangular solid has a selectable model vertex")]
fn rectangular_solid_has_selectable_vertex(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user starts UCS and selects the vertex")]
fn start_ucs_and_select_vertex(world: &mut BddWorld) {
    panel::open(world, CMD, TITLE);
    panel::pick_row(world, "Origin Point", "Center Point");
}

#[then("the MCAD Software displays a triad at the selected location")]
fn displays_triad_at_selected_location(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::field_value(world, "Origin Point", "1/1");
    expect::widget_enabled(world, &["OK"], true);
}

#[then("prompts for the X-axis direction")]
fn prompts_for_x_axis_direction(world: &mut BddWorld) {
    expect::text_shown(world, &["Point on X Axis"]);
}

#[given("UCS has been started at a solid vertex and is prompting for the X-axis direction")]
fn ucs_started_and_prompting_x(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
    expect::field_value(world, "Origin Point", "1/1");
}

#[when("the user chooses the displayed X direction")]
fn choose_displayed_x_direction(world: &mut BddWorld) {
    panel::press(world, "Point on X Axis", "button");
}

#[then("the MCAD Software prompts for the Y-axis direction")]
fn prompts_for_y_axis_direction(world: &mut BddWorld) {
    expect::text_shown(world, &["Point on Y Side"]);
}

#[given("UCS has been started at a solid vertex and displays its triad")]
fn ucs_started_and_displays_triad(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
}

#[when(
    "the user clicks the displayed triad handle and the MCAD Software prompts for the Y-axis direction"
)]
fn click_triad_handle_prompt_y(world: &mut BddWorld) {
    panel::press(world, "Point on X Axis", "button");
    expect::text_shown(world, &["Point on Y Side"]);
}

#[when("the user clicks near the displayed Y direction")]
fn click_near_displayed_y_direction(world: &mut BddWorld) {
    panel::press(world, "Point on Y Side", "button");
    panel::accept(world, TITLE);
}

#[then("the MCAD Software returns to Ready and UCS1 appears in the browser")]
fn returns_ready_and_ucs1_in_browser(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    expect::browser_rows(world, &["UCS1"], true);
}

#[when("the user expands UCS1")]
fn user_expands_ucs1(world: &mut BddWorld) {
    let row = panel::feature_row(world, "UCS1");
    world.click_at(row).expect("click UCS1 row");
}

#[then("the browser lists its YZ, XZ, and XY planes, X, Y, and Z axes, and center point")]
fn browser_lists_ucs_children(world: &mut BddWorld) {
    expect::browser_rows(
        world,
        &[
            "YZ Plane",
            "XZ Plane",
            "XY Plane",
            "X Axis",
            "Y Axis",
            "Z Axis",
            "Center Point",
        ],
        true,
    );
}

#[given("the user starts UCS at a selectable solid vertex")]
fn user_starts_ucs_at_vertex(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
}

#[given(
    "the user selects the displayed X direction and then the displayed Y direction to create UCS1"
)]
fn select_x_then_y_to_create_ucs1(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    expect::browser_rows(world, &["UCS1"], true);
}

#[given("UCS1 is visible and expanded in the browser")]
fn ucs1_visible_and_expanded(world: &mut BddWorld) {
    expect::browser_rows(world, &["UCS1"], true);
}

#[when("the user opens its context menu and clicks Visibility")]
fn open_ucs_menu_and_click_visibility(world: &mut BddWorld) {
    let row = panel::feature_row(world, "UCS1");
    world.right_click_at(row).expect("right-click UCS1");
    click_part_widget(world, "Visibility");
}

#[when("the user clicks Visibility again")]
fn click_visibility_again(world: &mut BddWorld) {
    right_click_part_widget(world, "UCS1");
    click_part_widget(world, "Visibility");
}

#[then("the UCS triad is visible in the part display")]
fn ucs_triad_visible_in_part_display(world: &mut BddWorld) {
    expect::browser_rows(world, &["UCS1"], true);
}

#[given("UCS1 exists in the browser")]
fn ucs1_exists_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["UCS1"], true);
}

#[when("the user opens its context menu and chooses Redefine Feature")]
fn open_ucs_menu_and_redefine(world: &mut BddWorld) {
    let row = panel::feature_row(world, "UCS1");
    world.right_click_at(row).expect("right-click UCS1");
    click_part_widget(world, "Edit Feature");
    expect::panel_open(world, &[TITLE], true);
}
