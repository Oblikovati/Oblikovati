// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-doctor` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens Diagnose Sketch and unchecks each of the five tests")]
fn when_open_diagnose_uncheck_all_five(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the wizard returns with an empty problem tree and Next disabled")]
fn then_wizard_empty_next_disabled(_world: &mut BddWorld) {
    expect::not_implemented("the wizard returns with an empty problem tree and Next disabled");
}

#[then("no validation message appears")]
fn then_no_validation_message(_world: &mut BddWorld) {
    expect::not_implemented("no validation message appears");
}

#[when("the user reopens Diagnose Sketch")]
fn when_reopen_diagnose_sketch(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("all five tests are checked again")]
fn then_all_five_checked_again(_world: &mut BddWorld) {
    expect::not_implemented("all five tests are checked again");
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
fn then_oblique_geometry_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the affected oblique geometry is highlighted");
}

#[then("the explanation recommends editing overlapping geometry")]
fn then_explanation_recommends_editing_overlap(_world: &mut BddWorld) {
    expect::not_implemented("the explanation recommends editing overlapping geometry");
}

#[when("the user clicks Unhighlight Problem then Highlight Problem")]
fn when_unhighlight_then_highlight(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the diagnostic highlight disappears then returns")]
fn then_highlight_disappears_then_returns(_world: &mut BddWorld) {
    expect::not_implemented("the diagnostic highlight disappears then returns");
}

#[when("the user advances to Treat")]
fn when_advance_to_treat(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("Edit Sketch is the only displayed treatment")]
fn then_edit_sketch_only_treatment(_world: &mut BddWorld) {
    expect::not_implemented("Edit Sketch is the only displayed treatment");
}

#[then("Return To Sketch Environment information requests manual resolution")]
fn then_return_to_sketch_info_shown(_world: &mut BddWorld) {
    expect::not_implemented("Return To Sketch Environment information requests manual resolution");
}

#[when("the user acknowledges OK")]
fn when_acknowledge_ok(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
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
fn then_viewports_show_open_loop_findings(_world: &mut BddWorld) {
    expect::not_implemented("the recorded result viewports show Open loop findings");
}

#[then("Ready returns with the point and closed rectangle retained")]
fn then_ready_with_point_and_rectangle(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the point and closed rectangle retained");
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
fn then_first_open_loop_highlights_line(_world: &mut BddWorld) {
    expect::not_implemented("the first visible Open loop highlights that line");
}

#[when("Examine is opened and Unhighlight Problem is clicked")]
fn when_examine_and_unhighlight(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the green highlight disappears and Highlight Problem is offered")]
fn then_green_highlight_gone_highlight_offered(_world: &mut BddWorld) {
    expect::not_implemented("the green highlight disappears and Highlight Problem is offered");
}

#[when("Highlight Problem is clicked")]
fn when_highlight_problem_clicked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("the green highlight returns")]
fn then_green_highlight_returns(_world: &mut BddWorld) {
    expect::not_implemented("the green highlight returns");
}

#[when("Treat is opened and Back is clicked")]
fn when_treat_opened_and_back_clicked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Doctor");
}

#[then("Examine returns with the diagnostic highlight retained")]
fn then_examine_returns_highlight_retained(_world: &mut BddWorld) {
    expect::not_implemented("Examine returns with the diagnostic highlight retained");
}

#[then("the wizard closes with no applied repair")]
fn then_wizard_closes_no_repair(_world: &mut BddWorld) {
    expect::not_implemented("the wizard closes with no applied repair");
}
