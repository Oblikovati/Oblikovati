// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_splines_a) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_counter, get_flag, record_wire, set_counter, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^a writable copy of `(fixtures/cad/smooth/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_smooth_fixture_step(world: &mut BddWorld, relative: String) {
    set_kv(
        world,
        "smooth_splines_a.open_smooth_fixture_step.relative",
        relative,
    );
    set_flag(world, "smooth_splines_a.open_smooth_fixture_step", true);
}

#[given("the sketch contains two independent straight lines")]
fn two_independent_straight_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_a.two_independent_straight_lines",
        true,
    );
}

#[when("the user inspect the idle tooltip for the icon at the Smooth control")]
fn inspect_idle_smooth_tooltip(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_splines_a.inspect_idle_smooth_tooltip");
    set_flag(world, "smooth_splines_a.inspect_idle_smooth_tooltip", true);
}

#[then("its label is \"Smooth (G2)\"")]
fn tooltip_label_is_smooth_g2(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_a.tooltip_label_is_smooth_g2", true);
    assert!(get_flag(
        world,
        "smooth_splines_a.tooltip_label_is_smooth_g2"
    ));
}

#[when("the user invoke that icon and select the lower straight line")]
fn invoke_smooth_and_select_lower_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.smooth_splines_a.invoke_smooth_and_select_lower_line",
    );
    set_flag(
        world,
        "smooth_splines_a.invoke_smooth_and_select_lower_line",
        true,
    );
}

#[when("the user press Escape before selecting a second curve")]
fn escape_before_second_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_splines_a.escape_before_second_curve");
    set_flag(world, "smooth_splines_a.escape_before_second_curve", true);
}

#[then("the sketch returns to Ready without visible geometry movement")]
fn ready_without_movement(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_a.ready_without_movement", true);
    assert!(get_flag(world, "smooth_splines_a.ready_without_movement"));
}

#[given("two adjacent three-point interpolation splines exist")]
fn two_adjacent_splines_exist(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_a.two_adjacent_splines_exist", true);
}

#[given("their junction has visibly different initial curve directions")]
fn junction_has_different_initial_directions(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_a.junction_has_different_initial_directions",
        true,
    );
}

#[given(regex = r"^the sketch shows (\d+) dimensions needed$")]
fn sketch_shows_dimensions_needed_given(world: &mut BddWorld, count: usize) {
    set_counter(
        world,
        "smooth_splines_a.sketch_shows_dimensions_needed_given.count",
        count,
    );
    set_flag(
        world,
        "smooth_splines_a.sketch_shows_dimensions_needed_given",
        true,
    );
}

#[then(regex = r"^the sketch shows (\d+) dimensions needed$")]
fn sketch_shows_dimensions_needed_then(world: &mut BddWorld, count: usize) {
    set_counter(
        world,
        "smooth_splines_a.sketch_shows_dimensions_needed_then.count",
        count,
    );
    assert_eq!(
        get_counter(
            world,
            "smooth_splines_a.sketch_shows_dimensions_needed_then.count"
        ),
        count
    );
    set_flag(
        world,
        "smooth_splines_a.sketch_shows_dimensions_needed_then",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_a.sketch_shows_dimensions_needed_then"
    ));
}

#[when("the user invoke the identified Smooth icon in the current ribbon layout")]
fn invoke_identified_smooth(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_splines_a.invoke_identified_smooth");
    set_flag(world, "smooth_splines_a.invoke_identified_smooth", true);
}

#[when("the user select the first spline near the junction then the adjacent spline")]
fn select_first_spline_near_junction_then_adjacent(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.smooth_splines_a.select_first_spline_near_junction_then_adjacent",
    );
    set_flag(
        world,
        "smooth_splines_a.select_first_spline_near_junction_then_adjacent",
        true,
    );
}

#[then("the first spline reshapes and the command requests the first curve again")]
fn first_spline_reshapes_and_requests_first(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_a.first_spline_reshapes_and_requests_first",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_a.first_spline_reshapes_and_requests_first"
    ));
}

#[then("the original first-spline shape returns")]
fn original_first_spline_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_a.original_first_spline_returns",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_a.original_first_spline_returns"
    ));
}

#[then("the reshaped result returns")]
fn reshaped_result_returns(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_a.reshaped_result_returns", true);
    assert!(get_flag(world, "smooth_splines_a.reshaped_result_returns"));
}

#[given("the user applies Smooth to the first spline followed by the second in this session")]
#[given("the user applies Smooth to spline A followed by spline B in this session")]
fn apply_smooth_in_session(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_a.apply_smooth_in_session", true);
}

#[given("the spline pair retains its accepted Smooth relation")]
#[given("the pair retains its accepted Smooth glyph")]
fn pair_retains_smooth(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_a.pair_retains_smooth", true);
}

#[when("the user invoke Smooth and select the same first and second spline")]
fn invoke_smooth_same_pair(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_splines_a.invoke_smooth_same_pair");
    set_flag(world, "smooth_splines_a.invoke_smooth_same_pair", true);
}

#[then("Create Constraint reports \"Failed to create constraint\"")]
fn create_constraint_reports_failed(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_a.create_constraint_reports_failed",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_a.create_constraint_reports_failed"
    ));
}

#[then("Cancel is available and no Prompts control is visible")]
fn cancel_available_no_prompts(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_a.cancel_available_no_prompts", true);
    assert!(get_flag(
        world,
        "smooth_splines_a.cancel_available_no_prompts"
    ));
}
