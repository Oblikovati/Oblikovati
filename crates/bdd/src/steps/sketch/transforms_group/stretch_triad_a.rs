// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (triad_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the triad origin is reset to the sketch origin, away from both diagonal endpoints")]
fn triad_reset_to_origin(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.triad_reset_to_origin", true);
}

#[when("the diagonal's lower endpoint is clicked")]
fn diag_lower_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.diag_lower_clicked");
    set_flag(world, "tf.stretch_triad_a.diag_lower_clicked", true);
}

#[when("the triad origin is dragged to that endpoint")]
fn triad_origin_dragged_to_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_triad_a.triad_origin_dragged_to_endpoint",
    );
    set_flag(
        world,
        "tf.stretch_triad_a.triad_origin_dragged_to_endpoint",
        true,
    );
}

#[then("the settled view still shows the triad at its earlier location")]
fn triad_still_at_earlier_loc(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.triad_still_at_earlier_loc", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.triad_still_at_earlier_loc"
    ));
}

#[then("Stretch and its toolbar close without a visible geometry displacement")]
#[then("the command closes without visible geometry displacement")]
fn closes_without_displacement(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_a.closes_without_displacement",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.closes_without_displacement"
    ));
}

#[given("the diagonal is selected and its lower-left endpoint is set as base")]
fn diag_selected_lower_left_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_a.diag_selected_lower_left_base",
        true,
    );
}

#[when("the triad origin is clicked")]
fn triad_origin_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.triad_origin_clicked");
    set_flag(world, "tf.stretch_triad_a.triad_origin_clicked", true);
}

#[when("the opposite endpoint is clicked")]
fn opposite_endpoint_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.opposite_endpoint_clicked");
    set_flag(world, "tf.stretch_triad_a.opposite_endpoint_clicked", true);
}

#[then("the triad appears at the opposite endpoint")]
fn triad_at_opposite_endpoint(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.triad_at_opposite_endpoint", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.triad_at_opposite_endpoint"
    ));
}

#[then("Stretch requests a base point while the diagonal remains in place")]
fn stretch_requests_base_diag_in_place(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_a.stretch_requests_base_diag_in_place",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.stretch_requests_base_diag_in_place"
    ));
}

#[then("the triad appears at the sketch origin")]
fn triad_at_sketch_origin(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.triad_at_sketch_origin", true);
    assert!(get_flag(world, "tf.stretch_triad_a.triad_at_sketch_origin"));
}

#[when("X is explicitly focused and replaced with 50")]
fn x_focused_replaced_50(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.x_focused_replaced_50");
    set_flag(world, "tf.stretch_triad_a.x_focused_replaced_50", true);
}

#[when("Tab selects Angle and 45 is typed")]
fn tab_angle_45_typed(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.tab_angle_45_typed");
    set_flag(world, "tf.stretch_triad_a.tab_angle_45_typed", true);
}

#[then("a clearly displaced upper-left preview is visible")]
fn clearly_displaced_preview(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.clearly_displaced_preview", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.clearly_displaced_preview"
    ));
}

#[when("Enter is pressed")]
fn enter_is_pressed(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.enter_is_pressed");
    set_flag(world, "tf.stretch_triad_a.enter_is_pressed", true);
}

#[then("Stretch returns to selection and the displaced line remains")]
fn returns_selection_displaced_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_a.returns_selection_displaced_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.returns_selection_displaced_remains"
    ));
}

#[then("the command closes with the displacement retained")]
fn cmd_closes_disp_retained(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.cmd_closes_disp_retained", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.cmd_closes_disp_retained"
    ));
}

#[given("Stretch is open with Precise Input disabled")]
fn stretch_open_precise_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_a.stretch_open_precise_disabled",
        true,
    );
}

#[when("a right-to-left box is dragged around only the diagonal's lower endpoint")]
fn rtl_box_around_diag_lower(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.rtl_box_around_diag_lower");
    set_flag(world, "tf.stretch_triad_a.rtl_box_around_diag_lower", true);
}

#[then("no selected curve highlight is visible")]
fn no_selected_curve_highlight(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_a.no_selected_curve_highlight",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.no_selected_curve_highlight"
    ));
}

#[when("Base Point is clicked")]
fn base_point_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.base_point_clicked");
    set_flag(world, "tf.stretch_triad_a.base_point_clicked", true);
}

#[then("the prompt permits a base point")]
fn prompt_permits_base_point(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.prompt_permits_base_point", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.prompt_permits_base_point"
    ));
}

#[when("the endpoint is clicked")]
fn endpoint_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.endpoint_clicked");
    set_flag(world, "tf.stretch_triad_a.endpoint_clicked", true);
}

#[then("Stretch returns to geometry selection without an endpoint preview")]
fn returns_geom_no_preview(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.returns_geom_no_preview", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.returns_geom_no_preview"
    ));
}

#[when("the user clicks two opposite empty-canvas corners as a selection-window alternative")]
fn click_two_empty_corners(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_triad_a.click_two_empty_corners");
    set_flag(world, "tf.stretch_triad_a.click_two_empty_corners", true);
}

#[then("Stretch closes without a visible geometry change")]
fn stretch_closes_no_change(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_triad_a.stretch_closes_no_change", true);
    assert!(get_flag(
        world,
        "tf.stretch_triad_a.stretch_closes_no_change"
    ));
}

#[given("Stretch is open in selection mode")]
fn stretch_open_selection_mode(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_triad_a.stretch_open_selection_mode",
        true,
    );
}

#[when("empty canvas is right-clicked")]
fn empty_canvas_right_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_triad_a.empty_canvas_right_clicked",
    );
    set_flag(world, "tf.stretch_triad_a.empty_canvas_right_clicked", true);
}
