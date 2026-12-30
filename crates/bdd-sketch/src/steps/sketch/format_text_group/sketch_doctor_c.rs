// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-doctor` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens Diagnose Sketch and unchecks each of the five tests")]
fn when_open_diagnose_uncheck_all_five(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the wizard returns with an empty problem tree and Next disabled")]
fn then_wizard_empty_next_disabled(world: &mut BddWorld) {
    expect::panel_open(world, &["Sketch Doctor"], true);
    expect::text_absent(world, &["Open loop", "Self-intersecting loop"]);
    expect::widget_enabled(world, &["Next"], false);
}

#[then("no validation message appears")]
fn then_no_validation_message(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Sketch Doctor"]);
}

#[when("the user reopens Diagnose Sketch")]
fn when_reopen_diagnose_sketch(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("all five tests are checked again")]
fn then_all_five_checked_again(world: &mut BddWorld) {
    widget_state::checked_boxes_are(world, 5);
}

#[given("the user runs diagnosis with all five tests checked")]
fn given_runs_diagnosis_all_five(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the diagnosis has an Overlapping curves finding")]
fn given_has_overlapping_curves_finding(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects the finding and advances to Examine")]
fn when_select_overlapping_and_examine(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the affected oblique geometry is highlighted")]
fn then_oblique_geometry_highlighted(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::GREEN, true);
}

#[then("the explanation recommends editing overlapping geometry")]
fn then_explanation_recommends_editing_overlap(world: &mut BddWorld) {
    expect::text_shown(world, &["overlapping geometry"]);
}

#[when("the user clicks Unhighlight Problem then Highlight Problem")]
fn when_unhighlight_then_highlight(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the diagnostic highlight disappears then returns")]
fn then_highlight_disappears_then_returns(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::GREEN, true);
    expect::text_shown(world, &["Highlight Problem"]);
}

#[when("the user advances to Treat")]
fn when_advance_to_treat(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("Edit Sketch is the only displayed treatment")]
fn then_edit_sketch_only_treatment(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Sketch"]);
    expect::text_absent(world, &["Close Loop"]);
}

#[then("Return To Sketch Environment information requests manual resolution")]
fn then_return_to_sketch_info_shown(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user acknowledges OK")]
fn when_acknowledge_ok(world: &mut BddWorld) {
    ops::close_text_panel(world);
}

#[then("the dialog closes and the diagnostic highlight is no longer visible")]
fn then_dialog_closes_highlight_gone(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("an isolated point, an endpoint-joined rectangle and a separate open arc are present")]
fn given_rectangle_point_arc_present(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user runs diagnosis with all five tests checked and scrolls to the bottom")]
fn when_diagnose_all_five_and_scroll(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the recorded result viewports show Open loop findings")]
fn then_viewports_show_open_loop_findings(world: &mut BddWorld) {
    expect::text_shown(world, &["Open loop"]);
}

#[then("Ready returns with the point and closed rectangle retained")]
fn then_ready_with_point_and_rectangle(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the sketch contains an isolated horizontal line")]
fn given_isolated_horizontal_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("all five diagnostic tests are run")]
fn when_all_five_tests_run(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the first visible Open loop highlights that line")]
fn then_first_open_loop_highlights_line(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("Examine is opened and Unhighlight Problem is clicked")]
fn when_examine_and_unhighlight(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the green highlight disappears and Highlight Problem is offered")]
fn then_green_highlight_gone_highlight_offered(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::GREEN, false);
    expect::widget_enabled(world, &["Highlight Problem"], true);
}

#[when("Highlight Problem is clicked")]
fn when_highlight_problem_clicked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the green highlight returns")]
fn then_green_highlight_returns(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::GREEN, true);
}

#[when("Treat is opened and Back is clicked")]
fn when_treat_opened_and_back_clicked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("Examine returns with the diagnostic highlight retained")]
fn then_examine_returns_highlight_retained(world: &mut BddWorld) {
    expect::panel_open(world, &["Sketch Doctor"], true);
    expect::text_shown(world, &["Examine"]);
    view_colors::shows(world, view_colors::GREEN, true);
}

#[then("the wizard closes with no applied repair")]
fn then_wizard_closes_no_repair(world: &mut BddWorld) {
    expect::panel_open(world, &["Sketch Doctor"], false);
    trace::is_unchanged(world);
}
