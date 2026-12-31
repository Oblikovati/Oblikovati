// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (triad_steps part a) (#4306).

use super::{
    ops, rotate_picks, rotate_state, shift_precise, shift_tool,
    stretch_tool::{self, STRETCH},
};
use crate::steps::{
    expect,
    sketch::{format_text_group::precise_tool, pick, pick::Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the triad origin is reset to the sketch origin, away from both diagonal endpoints")]
fn triad_reset_to_origin(world: &mut BddWorld) {
    let ends = rotate_picks::diagonal_ends(world);
    assert!(
        !ends.contains(&rotate_picks::ORIGIN),
        "diagonal: got {ends:?}"
    );
    precise_tool::press(world, "Reset to Origin");
    shift_precise::triad_is_at(world, rotate_picks::ORIGIN);
}

#[when("the diagonal's lower endpoint is clicked")]
fn diag_lower_clicked(world: &mut BddWorld) {
    let [lower, _] = rotate_picks::diagonal_ends(world);
    pick::click(world, Target::At(lower));
}

#[when("the triad origin is dragged to that endpoint")]
fn triad_origin_dragged_to_endpoint(world: &mut BddWorld) {
    let [lower, _] = rotate_picks::diagonal_ends(world);
    let from = precise_tool::triad(world);
    let to = pick::pixel_at(world, lower);
    world.drag_between(from, to, 10).expect("drag the triad");
}

#[then("the settled view still shows the triad at its earlier location")]
fn triad_still_at_earlier_loc(world: &mut BddWorld) {
    shift_precise::triad_is_at(world, rotate_picks::ORIGIN);
}

#[then("Stretch and its toolbar close without a visible geometry displacement")]
#[then("the command closes without visible geometry displacement")]
fn closes_without_displacement(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
}

#[given("the diagonal is selected and its lower-left endpoint is set as base")]
fn diag_selected_lower_left_base(world: &mut BddWorld) {
    expect::selected(world, 1);
    stretch_tool::pick_end_of_diagonal(world, false);
    stretch_tool::is_at_end_point(world);
}

#[when("the triad origin is clicked")]
fn triad_origin_clicked(world: &mut BddWorld) {
    let base = rotate_state::picks(world).center;
    shift_precise::triad_is_at(world, base);
    pick::click(world, Target::At(base));
}

#[when("the opposite endpoint is clicked")]
fn opposite_endpoint_clicked(world: &mut BddWorld) {
    let [_, upper] = rotate_picks::diagonal_ends(world);
    pick::click(world, Target::At(upper));
}

#[then("the triad appears at the opposite endpoint")]
fn triad_at_opposite_endpoint(world: &mut BddWorld) {
    let [_, upper] = rotate_picks::diagonal_ends(world);
    shift_precise::triad_is_at(world, upper);
}

#[then("Stretch requests a base point while the diagonal remains in place")]
fn stretch_requests_base_diag_in_place(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, STRETCH);
    rotate_state::is_at(world, 0);
}

#[then("the triad appears at the sketch origin")]
fn triad_at_sketch_origin(world: &mut BddWorld) {
    shift_precise::triad_is_at(world, rotate_picks::ORIGIN);
}

#[when("X is explicitly focused and replaced with 50")]
fn x_focused_replaced_50(world: &mut BddWorld) {
    shift_precise::replace(world, "X", "50");
}

#[when("Tab selects Angle and 45 is typed")]
fn tab_angle_45_typed(world: &mut BddWorld) {
    stretch_tool::tab_to(world, shift_precise::ANGLE, "45");
    shift_tool::typed(world, [5.0, 5.0]);
}

#[then("a clearly displaced upper-left preview is visible")]
fn clearly_displaced_preview(world: &mut BddWorld) {
    stretch_tool::preview_is_drawn(world);
}

#[when("Enter is pressed")]
fn enter_is_pressed(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("Stretch returns to selection and the displaced line remains")]
fn returns_selection_displaced_remains(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    stretch_tool::is_displaced(world);
}

#[then("the command closes with the displacement retained")]
fn cmd_closes_disp_retained(world: &mut BddWorld) {
    stretch_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[given("Stretch is open with Precise Input disabled")]
fn stretch_open_precise_disabled(world: &mut BddWorld) {
    stretch_tool::open(world, false, false);
}

#[when("a right-to-left box is dragged around only the diagonal's lower endpoint")]
fn rtl_box_around_diag_lower(world: &mut BddWorld) {
    let [lower, _] = rotate_picks::diagonal_ends(world);
    stretch_tool::drag_box_over(world, lower, lower);
}

#[then("no selected curve highlight is visible")]
fn no_selected_curve_highlight(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[when("Base Point is clicked")]
fn base_point_clicked(world: &mut BddWorld) {
    ops::click_ui(world, "Base Point");
}

#[then("the prompt permits a base point")]
fn prompt_permits_base_point(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, "Stretch");
}

#[when("the endpoint is clicked")]
fn endpoint_clicked(world: &mut BddWorld) {
    let [lower, _] = rotate_picks::diagonal_ends(world);
    pick::click(world, Target::At(lower));
}

#[then("Stretch returns to geometry selection without an endpoint preview")]
fn returns_geom_no_preview(world: &mut BddWorld) {
    shift_tool::asks_for_geometry(world, STRETCH);
    rotate_state::is_at(world, 0);
}

#[when("the user clicks two opposite empty-canvas corners as a selection-window alternative")]
fn click_two_empty_corners(world: &mut BddWorld) {
    let [_, upper] = rotate_picks::diagonal_ends(world);
    stretch_tool::click_free_corners(world, upper);
}

#[then("Stretch closes without a visible geometry change")]
fn stretch_closes_no_change(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, STRETCH);
}

#[given("Stretch is open in selection mode")]
fn stretch_open_selection_mode(world: &mut BddWorld) {
    stretch_tool::open(world, false, false);
}

#[when("empty canvas is right-clicked")]
fn empty_canvas_right_clicked(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
}
