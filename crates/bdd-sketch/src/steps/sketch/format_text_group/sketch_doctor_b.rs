// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Doctor with Close Loop, on open arcs and on profiles with a gap (#4306, #4430).

use super::{doctor_tool as doctor, ops};
use crate::steps::expect;
use crate::steps::sketch::{
    blocks_proj_group::region_tool,
    curve_format,
    dimensions_group::{annotation, line_tool, round_tool},
    pick::{self, Target},
    relation_checks,
    shared::{click_ui, tap_key},
    trace,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const OPEN_TEST: [&str; 1] = ["Open loops"];
const PROMPT: [&str; 2] = ["Select sketch geometry", "loop"];
/// The lines of `sketch-doctor/endpoint-gap.opd`, in the order of the file.
const LOWER: usize = 0;
const RIGHT: usize = 1;
const UPPER: usize = 2;
const LEFT: usize = 3;

/// Choose Close Loop in the menu of a line.
fn ask_close_loop(world: &mut BddWorld, line: usize) {
    pick::look_at_sketch(world);
    trace::note_start(world);
    let target = line_tool::curve(world, line);
    curve_format::open_menu(world, target);
    curve_format::choose_row(world, "Close Loop");
    then_close_loop_instruction_opens(world);
}

/// Close Loop shows the picked lines in the color of the selection.
fn are_picked(world: &mut BddWorld, lines: &[usize]) {
    for line in lines {
        let target = line_tool::curve(world, *line);
        pick::target_has_selection_color(world, target, true);
    }
}

fn acknowledge_instructions(world: &mut BddWorld) {
    click_ui(world, "OK");
    expect::text_absent(world, &["connected"]);
    expect::status(world, &PROMPT);
}

/// The menu of the first line selected it already, thus the other lines get a click.
fn click_lines(world: &mut BddWorld, lines: &[usize]) {
    for line in lines {
        let target = line_tool::curve(world, *line);
        pick::click(world, target);
    }
}

#[when("the user advances through Examine and Treat with Close Loop selected")]
fn when_advance_examine_treat_close_loop(world: &mut BddWorld) {
    doctor::examine(world);
    doctor::treat(world);
    expect::radio_chosen(world, "Close Loop");
}

#[when("the user clicks Finish")]
fn when_clicks_finish(world: &mut BddWorld) {
    click_ui(world, "Finish");
    expect::text_absent(world, &["Treat"]);
}

#[then("a separate Close Loop instruction window opens")]
fn then_close_loop_instruction_opens(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Close Loop", "connected"]);
}

#[when("the user clicks OK and selects the highlighted arc")]
fn when_ok_and_select_highlighted_arc(world: &mut BddWorld) {
    acknowledge_instructions(world);
    let top = doctor::noted_arc_top(world);
    pick::click(world, Target::At(top));
}

#[then("interactive curve selection remains active without a visible closing curve")]
#[then("curve selection remains active without a visible closure")]
fn then_interactive_curve_selection_active(world: &mut BddWorld) {
    expect::status(world, &PROMPT);
    trace::is_unchanged(world);
}

#[then("Ready is shown and the sketch selection is cleared")]
fn then_ready_and_selection_cleared(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::selected(world, 0);
}

#[then("the fixture is visually unchanged")]
fn then_fixture_visually_unchanged(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("three profile edges and the construction diagonal remain")]
fn given_three_profile_edges_and_construction(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    doctor::diagonal_is_construction(world);
}

#[when("the user invokes Close Loop from the upper edge context menu")]
fn when_invoke_close_loop_upper_edge(world: &mut BddWorld) {
    let upper = doctor::upper(world);
    ask_close_loop(world, upper);
}

#[when("the user acknowledges instructions and clicks the three profile curves")]
fn when_acknowledge_and_click_three_profile_curves(world: &mut BddWorld) {
    acknowledge_instructions(world);
    let upper = doctor::upper(world);
    let others = doctor::profile(world)
        .into_iter()
        .filter(|line| *line != upper);
    click_lines(world, &others.collect::<Vec<_>>());
    let profile = doctor::profile(world);
    are_picked(world, &profile);
}

#[then("Ready returns with the profile visually unchanged")]
fn then_ready_profile_unchanged(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[given("the four edges form an open profile with a gap between the left and lower endpoints")]
fn given_four_edges_lower_left_gap(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    relation_checks::has_gap(world);
}

#[when("the user invokes Close Loop from its left edge and acknowledges instructions")]
fn when_invoke_close_loop_left_edge(world: &mut BddWorld) {
    ask_close_loop(world, LEFT);
    acknowledge_instructions(world);
}

#[when("the user selects the upper right lower and left curves")]
fn when_select_upper_right_lower_left(world: &mut BddWorld) {
    click_lines(world, &[UPPER, RIGHT, LOWER]);
    are_picked(world, &[UPPER, RIGHT, LOWER, LEFT]);
}

#[when("the user rights-click and choose the marking-menu OK")]
fn when_right_click_and_marking_ok(world: &mut BddWorld) {
    pick::right_click(world, Target::Empty);
    expect::menu_open(world, true);
    annotation::choose_row(world, "OK");
}

#[then("the endpoint gap remains visible")]
fn then_endpoint_gap_remains(world: &mut BddWorld) {
    relation_checks::has_gap(world);
    trace::is_unchanged(world);
}

#[given(
    "the four-edge profile has a 0.1 mm upper-right endpoint gap and is unselectable in Region Properties"
)]
fn given_upper_right_gap_unselectable_in_region_props(world: &mut BddWorld) {
    relation_checks::has_gap(world);
    region_tool::open(world);
    region_tool::click(world, region_tool::GAP_RECTANGLE);
    region_tool::lists(world, 0);
    round_tool::leave(world);
}

#[when("the user invokes Coincident and selects the two upper-right gap endpoints")]
fn when_coincident_on_upper_right_gap(world: &mut BddWorld) {
    region_tool::close_gap(world);
}

#[then("the selection is accepted")]
fn then_coincident_selection_accepted(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    relation_checks::relation_count(world, "coincident", 4);
}

#[when("the user presses Escape twice and inspect the same interior in Region Properties")]
fn when_escape_twice_and_inspect_region(world: &mut BddWorld) {
    tap_key(world, "Escape");
    tap_key(world, "Escape");
    region_tool::open(world);
    region_tool::click(world, region_tool::GAP_RECTANGLE);
}

#[then("Sketch Loop1 is selected and Calculate is enabled")]
fn then_sketch_loop1_and_calculate_enabled(world: &mut BddWorld) {
    region_tool::lists(world, 1);
}

#[then("calculation reports area 4956.933 square millimetres and perimeter 281.632 millimetres")]
fn then_calculation_reports_area_and_perimeter(world: &mut BddWorld) {
    region_tool::calculate(world);
    for value in ["4956.933", "281.632"] {
        region_tool::scroll_to(world, value);
        expect::text_shown(world, &[value]);
    }
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:sketch-doctor|region-properties)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_sketch_doctor_fixture(world: &mut BddWorld, relative: String) {
    ops::open_fixture_on_sketch(world, &relative, "Sketch1");
}

#[given("the user opens Sketch Diagnostics and Diagnose Sketch")]
fn given_opens_sketch_diagnostics_and_diagnose(world: &mut BddWorld) {
    doctor::open(world);
    doctor::open_tests(world);
}

#[given("Diagnose Sketch initially has all five tests checked")]
fn given_diagnose_all_five_checked(world: &mut BddWorld) {
    for test in doctor::TESTS {
        expect::widget_checked(world, &[test], true);
    }
}

#[when("the user unchecks each test except Open loops and clicks OK")]
fn when_uncheck_all_except_open_loops_and_ok(world: &mut BddWorld) {
    doctor::keep_tests(world, &OPEN_TEST);
    doctor::accept_tests(world);
}

#[then("the problem tree contains Open loop findings")]
fn then_tree_contains_open_loop(world: &mut BddWorld) {
    expect::text_shown(world, &["Open loop"]);
}

#[then("the first visible finding is selected and highlights an open arc")]
#[given("an open arc finding is selected")]
fn then_first_finding_highlights_open_arc(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Next"], true);
    doctor::one_arc_is_green(world);
}

#[given("the user runs diagnosis with only Open loops selected")]
fn given_runs_diagnosis_only_open_loops(world: &mut BddWorld) {
    doctor::diagnose(world, &OPEN_TEST);
}

#[given("Sketch Diagnostics is open with an empty problem list")]
fn given_sketch_diagnostics_open_empty(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    doctor::open(world);
}
