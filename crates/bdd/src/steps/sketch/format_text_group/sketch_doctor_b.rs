// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-doctor` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user advances through Examine and Treat with Close Loop selected")]
fn when_advance_examine_treat_close_loop(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[when("the user clicks Finish")]
fn when_clicks_finish(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("a separate Close Loop instruction window opens")]
fn then_close_loop_instruction_opens(_world: &mut BddWorld) {
    expect::not_implemented("a separate Close Loop instruction window opens");
}

#[when("the user clicks OK and selects the highlighted arc")]
fn when_ok_and_select_highlighted_arc(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("interactive curve selection remains active without a visible closing curve")]
fn then_interactive_curve_selection_active(_world: &mut BddWorld) {
    expect::not_implemented(
        "interactive curve selection remains active without a visible closing curve",
    );
}

#[then("Ready is shown and the sketch selection is cleared")]
fn then_ready_and_selection_cleared(_world: &mut BddWorld) {
    expect::not_implemented("Ready is shown and the sketch selection is cleared");
}

#[then("the fixture is visually unchanged")]
fn then_fixture_visually_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the fixture is visually unchanged");
}

#[given("three profile edges and the construction diagonal remain")]
fn given_three_profile_edges_and_construction(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invokes Close Loop from the upper edge context menu")]
fn when_invoke_close_loop_upper_edge(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[when("the user acknowledges instructions and clicks the three profile curves")]
fn when_acknowledge_and_click_three_profile_curves(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("curve selection remains active without a visible closure")]
fn then_curve_selection_active_no_closure(_world: &mut BddWorld) {
    expect::not_implemented("curve selection remains active without a visible closure");
}

#[then("Ready returns with the profile visually unchanged")]
fn then_ready_profile_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the profile visually unchanged");
}

#[given("the four edges form an open profile with a gap between the left and lower endpoints")]
fn given_four_edges_lower_left_gap(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invokes Close Loop from its left edge and acknowledges instructions")]
fn when_invoke_close_loop_left_edge(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[when("the user selects the upper right lower and left curves")]
fn when_select_upper_right_lower_left(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[when("the user rights-click and choose the marking-menu OK")]
fn when_right_click_and_marking_ok(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the endpoint gap remains visible")]
fn then_endpoint_gap_remains(_world: &mut BddWorld) {
    expect::not_implemented("the endpoint gap remains visible");
}

#[given(
    "the four-edge profile has a 0.1 mm upper-right endpoint gap and is unselectable in Region Properties"
)]
fn given_upper_right_gap_unselectable_in_region_props(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invokes Coincident and selects the two upper-right gap endpoints")]
fn when_coincident_on_upper_right_gap(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the selection is accepted")]
fn then_coincident_selection_accepted(_world: &mut BddWorld) {
    expect::not_implemented("the selection is accepted");
}

#[when("the user presses Escape twice and inspect the same interior in Region Properties")]
fn when_escape_twice_and_inspect_region(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Sketch Loop1 is selected and Calculate is enabled")]
fn then_sketch_loop1_and_calculate_enabled(_world: &mut BddWorld) {
    expect::not_implemented("Sketch Loop1 is selected and Calculate is enabled");
}

#[then("calculation reports area 4956.933 square millimetres and perimeter 281.632 millimetres")]
fn then_calculation_reports_area_and_perimeter(_world: &mut BddWorld) {
    expect::not_implemented(
        "calculation reports area 4956.933 square millimetres and perimeter 281.632 millimetres",
    );
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:sketch-doctor|region-properties)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_sketch_doctor_fixture(world: &mut BddWorld, relative: String) {
    ops::open_fixture_on_sketch(world, &relative, "Sketch1");
}

#[given("the user opens Sketch Diagnostics and Diagnose Sketch")]
fn given_opens_sketch_diagnostics_and_diagnose(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[given("Diagnose Sketch initially has all five tests checked")]
fn given_diagnose_all_five_checked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user unchecks each test except Open loops and clicks OK")]
fn when_uncheck_all_except_open_loops_and_ok(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("the problem tree contains Open loop findings")]
fn then_tree_contains_open_loop(_world: &mut BddWorld) {
    expect::not_implemented("the problem tree contains Open loop findings");
}

#[then("the first visible finding is selected and highlights an open arc")]
fn then_first_finding_highlights_open_arc(_world: &mut BddWorld) {
    expect::not_implemented("the first visible finding is selected and highlights an open arc");
}

#[given("Sketch Diagnostics is open with an empty problem list")]
fn given_sketch_diagnostics_open_empty(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}
