// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_zoom` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a rectangular block is visible in an active part in the MCAD Software")]
fn given_steps_visible_block(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid visible in the active part in the MCAD Software"
)]
fn given_steps_saved_wheel_block(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid visible in the active part in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid active in the MCAD Software"
)]
fn given_steps_saved_zoom_block(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("no navigation command is active")]
fn given_steps_no_command(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I scroll the mouse wheel over the block in the direction that zooms out")]
#[when("the user scrolls the mouse wheel over the block in the direction that zooms out")]
fn when_steps_wheel_out(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[then("the block appears smaller in the viewport")]
fn then_steps_appears_smaller(_world: &mut BddWorld) {
    expect::not_implemented("the block appears smaller in the viewport");
}

#[then("the same part and orientation remain active")]
fn then_steps_part_and_orientation(_world: &mut BddWorld) {
    expect::not_implemented("the same part and orientation remain active");
}

#[when("I scroll the mouse wheel over the block in the opposite direction")]
#[when("the user scrolls the mouse wheel over the block in the opposite direction")]
fn when_steps_wheel_in(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[then("the block appears larger than after zooming out")]
fn then_steps_appears_larger(_world: &mut BddWorld) {
    expect::not_implemented("the block appears larger than after zooming out");
}

#[when("I select Zoom on the navigation bar")]
#[when("the user selects Zoom on the navigation bar")]
fn when_steps_select_zoom(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[then("Zoom is active")]
fn then_steps_zoom_active(_world: &mut BddWorld) {
    expect::not_implemented("Zoom is active");
}

#[given("the block appears small within the viewport")]
#[given("its visible planar face appears small within the viewport")]
fn given_steps_appears_small(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the Zoom menu on the navigation bar")]
#[when("the user opens the Zoom menu on the navigation bar")]
#[when("I reopen the Zoom menu")]
#[when("the user reopens the Zoom menu")]
fn when_steps_open_zoom_menu(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[then("the menu offers Zoom, Zoom All, Zoom Window and Zoom Selected")]
fn then_steps_zoom_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Zoom", "Zoom All", "Zoom Window", "Zoom Selected"]);
}

#[when("I choose Zoom All")]
#[when("the user chooses Zoom All")]
fn when_steps_choose_zoom_all(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[then("the block appears larger and its visible outline fits within the viewport")]
fn then_steps_fitted(_world: &mut BddWorld) {
    expect::not_implemented(
        "the block appears larger and its visible outline fits within the viewport",
    );
}

#[then("Zoom All is marked as the selected action")]
fn then_steps_all_marked(_world: &mut BddWorld) {
    expect::not_implemented("Zoom All is marked as the selected action");
}

#[when("I select Zoom and press Escape")]
#[when("the user selects Zoom and presses Escape")]
fn when_steps_zoom_then_escape(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[given("its visible face occupies most of the viewport with its outline visible")]
#[given("its visible planar face occupies most of the viewport")]
fn given_steps_face_large(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I choose Zoom Window from the navigation bar Zoom menu")]
#[when("the user chooses Zoom Window from the navigation bar Zoom menu")]
fn when_steps_choose_window(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[then("the status area prompts for a zoom window")]
fn then_steps_window_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the status area prompts for a zoom window");
}

#[when("I click one corner within the visible face")]
#[when("the user clicks one corner within the visible face")]
#[when("I click a first corner within the face")]
#[when("the user clicks a first corner within the face")]
fn when_steps_first_corner(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[when("I click an opposite corner within that face")]
#[when("the user clicks an opposite corner within that face")]
fn when_steps_opposite_corner(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[then("the view zooms into the chosen area")]
fn then_steps_zoomed_in(_world: &mut BddWorld) {
    expect::not_implemented("the view zooms into the chosen area");
}

#[then("the face extends beyond the viewport")]
fn then_steps_beyond(_world: &mut BddWorld) {
    expect::not_implemented("the face extends beyond the viewport");
}

#[then("Zoom Window is marked as the selected action")]
fn then_steps_window_marked(_world: &mut BddWorld) {
    expect::not_implemented("Zoom Window is marked as the selected action");
}

#[when("I choose Zoom All and then restore Zoom as the selected action")]
#[when("the user chooses Zoom All and then restores Zoom as the selected action")]
fn when_steps_all_then_zoom(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[given("the face is selected")]
fn given_steps_select_face(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I choose Zoom Selected from the navigation bar Zoom menu")]
#[when("the user chooses Zoom Selected from the navigation bar Zoom menu")]
fn when_steps_choose_selected(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[then("the selected face appears larger and fills most of the viewport")]
#[then("the face appears larger and fills most of the viewport")]
fn then_steps_fills_view(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the face remains selected")]
fn then_steps_stays_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("Zoom Selected is marked as the selected action")]
fn then_steps_selected_marked(_world: &mut BddWorld) {
    expect::not_implemented("Zoom Selected is marked as the selected action");
}

#[given("no model entity is selected")]
fn given_steps_none_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then("the status area prompts me to select an entity to zoom")]
#[then("the status area prompts the user to select an entity to zoom")]
fn then_steps_entity_prompt(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I click the visible planar face")]
#[when("the user clicks the visible planar face")]
fn when_steps_click_face(world: &mut BddWorld) {
    scroll_viewport(world, 2.0);
}

#[when("I press Escape before choosing the opposite corner")]
#[when("the user presses Escape before choosing the opposite corner")]
fn when_steps_escape_window(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the face retains its previous apparent size and position")]
fn then_steps_unchanged_face(_world: &mut BddWorld) {
    expect::not_implemented("the face retains its previous apparent size and position");
}

#[then("the Zoom control is highlighted")]
fn then_steps_zoom_lit(_world: &mut BddWorld) {
    expect::not_implemented("the Zoom control is highlighted");
}

#[then("the face is no longer highlighted as selected")]
fn then_steps_face_let_go(_world: &mut BddWorld) {
    expect::not_implemented("the face is no longer highlighted as selected");
}
