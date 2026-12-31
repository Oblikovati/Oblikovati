// SPDX-License-Identifier: GPL-2.0-only
//! Sketch Doctor: its tests, its pages, and its highlight (#4306, #4430).

use super::doctor_tool as doctor;
use crate::steps::expect;
use crate::steps::sketch::{
    dimensions_group::line_tool, format_text_group::precise_tool, shared::click_ui, trace,
    widget_state,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The two lines of `overlap.opd`.
const OVERLAPPING: [usize; 2] = [0, 1];
/// The free point of `rectangle-point-arc.opd`, in millimeters.
const FREE_POINT: [f64; 2] = [60.0, 40.0];

#[when("the user opens Diagnose Sketch and unchecks each of the five tests")]
fn when_open_diagnose_uncheck_all_five(world: &mut BddWorld) {
    doctor::open_tests(world);
    doctor::keep_tests(world, &[]);
}

#[then("the wizard returns with an empty problem tree and Next disabled")]
fn then_wizard_empty_next_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["Select a problem to examine."]);
    let problems = [
        "Open loop",
        "Self-intersecting loop",
        "Overlapping curves",
        "Missing coincident constraint",
        "Redundant points",
    ];
    expect::text_absent(world, &problems);
    expect::widget_enabled(world, &["Next"], false);
}

#[then("no validation message appears")]
fn then_no_validation_message(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Sketch Doctor"]);
}

#[when("the user reopens Diagnose Sketch")]
fn when_reopen_diagnose_sketch(world: &mut BddWorld) {
    click_ui(world, "Diagnose Sketch...");
    expect::text_shown(world, &doctor::TESTS);
}

#[then("all five tests are checked again")]
fn then_all_five_checked_again(world: &mut BddWorld) {
    widget_state::checked_boxes_are(world, doctor::TESTS.len());
}

#[given("the user runs diagnosis with all five tests checked")]
#[when("all five diagnostic tests are run")]
fn run_all_five_tests(world: &mut BddWorld) {
    doctor::diagnose(world, &doctor::TESTS);
}

#[given("the diagnosis has an Overlapping curves finding")]
fn given_has_overlapping_curves_finding(world: &mut BddWorld) {
    expect::text_shown(world, &["Overlapping curves"]);
}

#[when("the user selects the finding and advances to Examine")]
fn when_select_overlapping_and_examine(world: &mut BddWorld) {
    click_ui(world, "Overlapping curves");
    doctor::examine(world);
    expect::text_shown(world, &["Overlapping curves"]);
}

#[then("the affected oblique geometry is highlighted")]
#[then("the diagnostic highlight disappears then returns")]
fn then_oblique_geometry_highlighted(world: &mut BddWorld) {
    doctor::green_lines_are(world, &OVERLAPPING);
}

#[then("the explanation recommends editing overlapping geometry")]
fn then_explanation_recommends_editing_overlap(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit the overlapping geometry"]);
}

#[when("the user clicks Unhighlight Problem then Highlight Problem")]
fn when_unhighlight_then_highlight(world: &mut BddWorld) {
    click_ui(world, "Unhighlight Problem");
    doctor::green_lines_are(world, &[]);
    click_ui(world, "Highlight Problem");
}

#[when("the user advances to Treat")]
fn when_advance_to_treat(world: &mut BddWorld) {
    doctor::treat(world);
}

#[then("Edit Sketch is the only displayed treatment")]
fn then_edit_sketch_only_treatment(world: &mut BddWorld) {
    expect::radio_chosen(world, "Edit Sketch");
    expect::text_absent(world, &["Close Loop"]);
}

#[then("Return To Sketch Environment information requests manual resolution")]
fn then_return_to_sketch_info_shown(world: &mut BddWorld) {
    doctor::returns_to_sketch(world);
}

#[when("the user acknowledges OK")]
fn when_acknowledge_ok(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the dialog closes and the diagnostic highlight is no longer visible")]
fn then_dialog_closes_highlight_gone(world: &mut BddWorld) {
    doctor::is_closed(world);
    doctor::green_lines_are(world, &[]);
}

#[given("an isolated point, an endpoint-joined rectangle and a separate open arc are present")]
fn given_rectangle_point_arc_present(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    expect::sketch_has(world, "arc", 1);
    precise_tool::point_is_there(world, FREE_POINT, true);
}

#[when("the user runs diagnosis with all five tests checked and scrolls to the bottom")]
fn when_diagnose_all_five_and_scroll(world: &mut BddWorld) {
    doctor::diagnose(world, &doctor::TESTS);
    doctor::scroll_to_last(world);
}

#[then("the recorded result viewports show Open loop findings")]
fn then_viewports_show_open_loop_findings(world: &mut BddWorld) {
    expect::text_shown(world, &["Open loop"]);
    expect::text_absent(world, &["Redundant points"]);
}

#[then("Ready returns with the point and closed rectangle retained")]
fn then_ready_with_point_and_rectangle(world: &mut BddWorld) {
    doctor::is_closed(world);
    trace::is_unchanged(world);
    precise_tool::point_is_there(world, FREE_POINT, true);
}

#[given("the sketch contains an isolated horizontal line")]
fn given_isolated_horizontal_line(world: &mut BddWorld) {
    let [from, to] = line_tool::ends(world, 0);
    assert_eq!(from[1], to[1], "expected a horizontal line");
}

#[then("the first visible Open loop highlights that line")]
fn then_first_open_loop_highlights_line(world: &mut BddWorld) {
    widget_state::first_finding_is(world, "Open loop");
    doctor::green_lines_are(world, &[0]);
}

#[when("Examine is opened and Unhighlight Problem is clicked")]
fn when_examine_and_unhighlight(world: &mut BddWorld) {
    doctor::examine(world);
    click_ui(world, "Unhighlight Problem");
}

#[then("the green highlight disappears and Highlight Problem is offered")]
fn then_green_highlight_gone_highlight_offered(world: &mut BddWorld) {
    doctor::green_lines_are(world, &[]);
    expect::widget_enabled(world, &["Highlight Problem"], true);
}

#[when("Highlight Problem is clicked")]
fn when_highlight_problem_clicked(world: &mut BddWorld) {
    click_ui(world, "Highlight Problem");
}

#[then("the green highlight returns")]
fn then_green_highlight_returns(world: &mut BddWorld) {
    doctor::green_lines_are(world, &[0]);
}

#[when("Treat is opened and Back is clicked")]
fn when_treat_opened_and_back_clicked(world: &mut BddWorld) {
    doctor::treat(world);
    click_ui(world, "Back");
}

#[then("Examine returns with the diagnostic highlight retained")]
fn then_examine_returns_highlight_retained(world: &mut BddWorld) {
    expect::text_shown(world, &["Examine", "Unhighlight Problem"]);
    doctor::green_lines_are(world, &[0]);
}

#[then("the wizard closes with no applied repair")]
fn then_wizard_closes_no_repair(world: &mut BddWorld) {
    doctor::is_closed(world);
    trace::is_unchanged(world);
}
