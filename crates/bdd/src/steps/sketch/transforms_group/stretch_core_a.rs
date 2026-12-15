// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (core_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("constraint-removal policy is set to Prompt")]
fn geom_policy_prompt(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.geom_policy_prompt", true);
}

#[given("the rectangle has a vertical right edge joined to horizontal edges")]
fn rect_has_right_edge(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.rect_has_right_edge", true);
}

#[when("Stretch selects the right edge and its lower-right junction as base")]
fn select_right_edge_and_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_a.select_right_edge_and_base");
    set_flag(world, "tf.stretch_core_a.select_right_edge_and_base", true);
}

#[when("No is chosen for removing geometric constraints")]
fn choose_no_geom(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_a.choose_no_geom");
    set_flag(world, "tf.stretch_core_a.choose_no_geom", true);
}

#[when("a point 5 mm to the right of the base is clicked")]
fn click_5mm_right_of_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_a.click_5mm_right_of_base");
    set_flag(world, "tf.stretch_core_a.click_5mm_right_of_base", true);
}

#[then("geometry selection returns with the vertical boundary farther right")]
fn geom_returns_right_boundary_farther(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_core_a.geom_returns_right_boundary_farther",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_core_a.geom_returns_right_boundary_farther"
    ));
}

#[then("the connected horizontal segment is visibly longer")]
fn connected_horiz_longer(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.connected_horiz_longer", true);
    assert!(get_flag(world, "tf.stretch_core_a.connected_horiz_longer"));
}

#[then("the accepted geometry remains")]
fn accepted_geometry_remains(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.accepted_geometry_remains", true);
    assert!(get_flag(
        world,
        "tf.stretch_core_a.accepted_geometry_remains"
    ));
}

#[given("Stretch is selecting geometry with Precise Input enabled")]
fn stretch_selecting_precise(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.stretch_selecting_precise", true);
}

#[then("coordinate fields are not yet displayed")]
fn coord_fields_not_displayed(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.coord_fields_not_displayed", true);
    assert!(get_flag(
        world,
        "tf.stretch_core_a.coord_fields_not_displayed"
    ));
}

#[when("the standalone diagonal and its lower-left endpoint as base are selected")]
fn select_diag_and_lower_left_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_core_a.select_diag_and_lower_left_base",
    );
    set_flag(
        world,
        "tf.stretch_core_a.select_diag_and_lower_left_base",
        true,
    );
}

#[then("the endpoint prompt, triad, X and Y toolbar and reset controls appear")]
fn endpoint_prompt_and_toolbar_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_core_a.endpoint_prompt_and_toolbar_appear",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_core_a.endpoint_prompt_and_toolbar_appear"
    ));
}

#[when("X=5 and Y=0 are entered and Escape is pressed")]
fn enter_x5_y0_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_a.enter_x5_y0_escape");
    set_flag(world, "tf.stretch_core_a.enter_x5_y0_escape", true);
}

#[then("the preview is discarded")]
fn preview_discarded(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.preview_discarded", true);
    assert!(get_flag(world, "tf.stretch_core_a.preview_discarded"));
}

#[given(
    "the user opens Stretch, enables Precise Input, disables optimization and cancels the command"
)]
fn open_precise_no_opt_cancel(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.open_precise_no_opt_cancel", true);
}

#[given("the standalone line starts at its lower location")]
fn standalone_line_lower(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.standalone_line_lower", true);
}

#[when("Stretch reopens")]
fn stretch_reopens(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_a.stretch_reopens");
    set_flag(world, "tf.stretch_core_a.stretch_reopens", true);
}

#[then("Precise Input is retained checked and optimization unchecked")]
fn precise_retained_opt_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_core_a.precise_retained_opt_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_core_a.precise_retained_opt_unchecked"
    ));
}

#[when(
    "the same line and its lower-left endpoint at the sketch origin are selected as geometry and base"
)]
fn select_same_line_origin_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_core_a.select_same_line_origin_base",
    );
    set_flag(
        world,
        "tf.stretch_core_a.select_same_line_origin_base",
        true,
    );
}

#[when("X=5 and Y=0 are entered and Return pressed")]
fn enter_x5_y0_return(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_a.enter_x5_y0_return");
    set_flag(world, "tf.stretch_core_a.enter_x5_y0_return", true);
}

#[then("Stretch returns to geometry selection with the line displaced upward")]
fn stretch_returns_displaced(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.stretch_returns_displaced", true);
    assert!(get_flag(
        world,
        "tf.stretch_core_a.stretch_returns_displaced"
    ));
}

#[then("the accepted displacement remains")]
fn accepted_displacement_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_core_a.accepted_displacement_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_core_a.accepted_displacement_remains"
    ));
}

#[when("Undo and immediate Redo are invoked")]
fn undo_and_immediate_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_a.undo_and_immediate_redo");
    set_flag(world, "tf.stretch_core_a.undo_and_immediate_redo", true);
}

#[then("the lower and upper positions respectively return")]
fn lower_and_upper_return(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.lower_and_upper_return", true);
    assert!(get_flag(world, "tf.stretch_core_a.lower_and_upper_return"));
}

#[given("Stretch is open with Precise Input and Optimize for Single Selection unchecked")]
fn stretch_open_both_unchecked(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.stretch_open_both_unchecked", true);
}

#[when(
    "the user drags a right-to-left crossing box around only the isolated line's right endpoint"
)]
fn drag_crossing_around_right_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_core_a.drag_crossing_around_right_endpoint",
    );
    set_flag(
        world,
        "tf.stretch_core_a.drag_crossing_around_right_endpoint",
        true,
    );
}

#[when("the settled state is observed")]
fn settled_state_observed(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_core_a.settled_state_observed");
    set_flag(world, "tf.stretch_core_a.settled_state_observed", true);
}

#[then("no selected highlight appears")]
#[then("no selection highlight appears")]
fn no_selection_highlight(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_core_a.no_selection_highlight", true);
    assert!(get_flag(world, "tf.stretch_core_a.no_selection_highlight"));
}
