// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Doctor on the bow-tie, a loop that crosses itself (#4306, #4430).

use super::{doctor_tool as doctor, ops};
use crate::steps::expect;
use crate::steps::sketch::{
    pick::{self, Target},
    shared::{click_ui, open_ribbon_tool, tap_key},
    trace, widget_state,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The diagonals of the fixture `bow-tie.opd` cross at this place, in centimeters.
const CROSSING: [f64; 2] = [0.0; 2];
const CROSSED: &str = "Self-intersecting loop";
const CROSSED_TEST: [&str; 1] = ["Self-intersecting loops"];
const ALL_EDGES: [usize; 4] = [0, 1, 2, 3];

/// Add a point where the diagonals cross, and end the command.
fn add_crossing_point(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    open_ribbon_tool(world, "Sketch", "Point");
    pick::click(world, Target::At(CROSSING));
    trace::has_new(world, "point", 1);
    tap_key(world, "Escape");
    expect::status(world, &["Ready"]);
}

#[given("the four-edge bow-tie is present in the sketch")]
fn given_four_edge_bowtie(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    doctor::descending(world);
}

#[when("the user accepts the five checked diagnostics")]
#[given(
    "the user runs diagnosis with all five tests checked and obtains a Self-intersecting loop finding"
)]
#[when("the user diagnoses again with the five tests checked")]
fn diagnose_with_all_tests(world: &mut BddWorld) {
    doctor::diagnose(world, &doctor::TESTS);
    expect::text_shown(world, &[CROSSED]);
}

#[then("the first finding is Self-intersecting loop")]
#[then("Self-intersecting loop is still the first finding")]
fn then_first_finding_self_intersecting(world: &mut BddWorld) {
    widget_state::first_finding_is(world, CROSSED);
}

#[then("the bow-tie edges and crossing are highlighted")]
fn then_bowtie_edges_and_crossing_highlighted(world: &mut BddWorld) {
    doctor::green_lines_are(world, &ALL_EDGES);
    let crossing = doctor::share_of_green(world, &[CROSSING]);
    assert_eq!(crossing, 1.0, "crossing: expected a green place");
}

#[when("the user advances through Examine and Treat")]
fn when_advance_examine_and_treat(world: &mut BddWorld) {
    doctor::examine(world);
    doctor::treat(world);
}

#[then("the explanation suggests an intersection point or construction geometry")]
fn then_explanation_suggests_point_or_construction(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["point at the intersection", "construction geometry"],
    );
}

#[then("Close Loop and Edit Sketch are offered")]
fn then_close_loop_and_edit_sketch_offered(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Close Loop", "Edit Sketch"], true);
}

#[when("the user selects Edit Sketch and finish")]
fn when_select_edit_sketch_and_finish(world: &mut BddWorld) {
    click_ui(world, "Edit Sketch");
    expect::radio_chosen(world, "Edit Sketch");
    click_ui(world, "Finish");
}

#[then("an information dialog hands control back to sketch editing")]
fn then_info_dialog_hands_back_to_sketch(world: &mut BddWorld) {
    doctor::returns_to_sketch(world);
    click_ui(world, "OK");
    doctor::is_closed(world);
}

#[given("the user returns to sketch editing")]
fn given_returns_to_sketch_editing(world: &mut BddWorld) {
    doctor::cancel(world);
}

#[given("the user adds a point at the crossing and returns to Ready")]
#[when("the user invokes Point and clicks the recorded crossing then press Escape")]
fn point_at_the_crossing(world: &mut BddWorld) {
    add_crossing_point(world);
}

#[when("the user converts its descending diagonal to Construction")]
#[given("the user converts the descending diagonal to Construction")]
#[given("the user converts the descending bow-tie diagonal to Construction in this session")]
fn convert_descending_diagonal_to_construction(world: &mut BddWorld) {
    doctor::convert_diagonal(world);
}

#[when("the user opens diagnosis and leave only Self-intersecting loops checked")]
fn when_open_diagnosis_only_self_intersecting(world: &mut BddWorld) {
    doctor::diagnose(world, &CROSSED_TEST);
}

#[then("the returned first finding is Open loop")]
fn then_returned_first_finding_open_loop(world: &mut BddWorld) {
    widget_state::first_finding_is(world, "Open loop");
}

#[then("its highlight follows the three remaining profile edges")]
#[then("the construction diagonal is excluded from that highlight")]
fn then_highlight_follows_three_edges(world: &mut BddWorld) {
    let profile = doctor::profile(world);
    doctor::green_lines_are(world, &profile);
}

#[given("the post-conversion diagnostic selection shows only Self-intersecting loops checked")]
fn given_only_self_intersecting_checked(world: &mut BddWorld) {
    doctor::open(world);
    doctor::open_tests(world);
    doctor::keep_tests(world, &CROSSED_TEST);
}

#[then("the resulting tree includes Open loop findings")]
fn then_resulting_tree_includes_open_loop(world: &mut BddWorld) {
    expect::text_shown(world, &["Open loop"]);
    expect::text_absent(world, &[CROSSED_TEST[0]]);
}

#[when("the user undoes and diagnose with all five tests checked")]
fn when_undo_and_diagnose_all_five(world: &mut BddWorld) {
    ops::undo(world);
    doctor::diagnose(world, &doctor::TESTS);
}

#[then("the first finding is Self-intersecting loop and all four edges are highlighted")]
fn then_self_intersecting_and_four_edges(world: &mut BddWorld) {
    widget_state::first_finding_is(world, CROSSED);
    doctor::green_lines_are(world, &ALL_EDGES);
}

#[when("the user cancels then redo and diagnose with all five tests checked")]
fn when_cancel_redo_diagnose_all_five(world: &mut BddWorld) {
    doctor::cancel(world);
    ops::redo(world);
    doctor::diagnose(world, &doctor::TESTS);
}

#[then("the first finding is Open loop and three profile edges are highlighted")]
fn then_open_loop_and_three_edges(world: &mut BddWorld) {
    then_returned_first_finding_open_loop(world);
    then_highlight_follows_three_edges(world);
}

#[then("Ready returns with the construction edit retained")]
fn then_ready_with_construction_retained(world: &mut BddWorld) {
    doctor::is_closed(world);
    doctor::diagonal_is_construction(world);
}
