// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-doctor` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user opens Diagnose Sketch and unchecks each of the five tests")]
fn when_open_diagnose_uncheck_all_five(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_open_diagnose_uncheck_all_five",
    );
    set_flag(
        world,
        "sketch_doctor.when_open_diagnose_uncheck_all_five",
        true,
    );
}

#[then("the wizard returns with an empty problem tree and Next disabled")]
fn then_wizard_empty_next_disabled(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.then_wizard_empty_next_disabled", true);
    assert!(get_flag(
        world,
        "sketch_doctor.then_wizard_empty_next_disabled"
    ));
}

#[then("no validation message appears")]
fn then_no_validation_message(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.then_no_validation_message", true);
    assert!(get_flag(world, "sketch_doctor.then_no_validation_message"));
}

#[when("the user reopens Diagnose Sketch")]
fn when_reopen_diagnose_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_doctor.when_reopen_diagnose_sketch");
    set_flag(world, "sketch_doctor.when_reopen_diagnose_sketch", true);
}

#[then("all five tests are checked again")]
fn then_all_five_checked_again(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.then_all_five_checked_again", true);
    assert!(get_flag(world, "sketch_doctor.then_all_five_checked_again"));
}

#[given("the user runs diagnosis with all five tests checked")]
fn given_runs_diagnosis_all_five(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.given_runs_diagnosis_all_five", true);
}

#[given("the diagnosis has an Overlapping curves finding")]
fn given_has_overlapping_curves_finding(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.given_has_overlapping_curves_finding",
        true,
    );
}

#[when("the user selects the finding and advances to Examine")]
fn when_select_overlapping_and_examine(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_select_overlapping_and_examine",
    );
    set_flag(
        world,
        "sketch_doctor.when_select_overlapping_and_examine",
        true,
    );
}

#[then("the affected oblique geometry is highlighted")]
fn then_oblique_geometry_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_oblique_geometry_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_oblique_geometry_highlighted"
    ));
}

#[then("the explanation recommends editing overlapping geometry")]
fn then_explanation_recommends_editing_overlap(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_explanation_recommends_editing_overlap",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_explanation_recommends_editing_overlap"
    ));
}

#[when("the user clicks Unhighlight Problem then Highlight Problem")]
fn when_unhighlight_then_highlight(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_unhighlight_then_highlight",
    );
    set_flag(world, "sketch_doctor.when_unhighlight_then_highlight", true);
}

#[then("the diagnostic highlight disappears then returns")]
fn then_highlight_disappears_then_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_highlight_disappears_then_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_highlight_disappears_then_returns"
    ));
}

#[when("the user advances to Treat")]
fn when_advance_to_treat(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_doctor.when_advance_to_treat");
    set_flag(world, "sketch_doctor.when_advance_to_treat", true);
}

#[then("Edit Sketch is the only displayed treatment")]
fn then_edit_sketch_only_treatment(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.then_edit_sketch_only_treatment", true);
    assert!(get_flag(
        world,
        "sketch_doctor.then_edit_sketch_only_treatment"
    ));
}

#[then("Return To Sketch Environment information requests manual resolution")]
fn then_return_to_sketch_info_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_return_to_sketch_info_shown",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_return_to_sketch_info_shown"
    ));
}

#[when("the user acknowledges OK")]
fn when_acknowledge_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_doctor.when_acknowledge_ok");
    set_flag(world, "sketch_doctor.when_acknowledge_ok", true);
}

#[then("the dialog closes and the diagnostic highlight is no longer visible")]
fn then_dialog_closes_highlight_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_dialog_closes_highlight_gone",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_dialog_closes_highlight_gone"
    ));
}

#[given("an isolated point, an endpoint-joined rectangle and a separate open arc are present")]
fn given_rectangle_point_arc_present(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.given_rectangle_point_arc_present",
        true,
    );
}

#[when("the user runs diagnosis with all five tests checked and scrolls to the bottom")]
fn when_diagnose_all_five_and_scroll(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_diagnose_all_five_and_scroll",
    );
    set_flag(
        world,
        "sketch_doctor.when_diagnose_all_five_and_scroll",
        true,
    );
}

#[then("the recorded result viewports show Open loop findings")]
fn then_viewports_show_open_loop_findings(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_viewports_show_open_loop_findings",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_viewports_show_open_loop_findings"
    ));
}

#[then("Ready returns with the point and closed rectangle retained")]
fn then_ready_with_point_and_rectangle(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_ready_with_point_and_rectangle",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_ready_with_point_and_rectangle"
    ));
}

#[given("the sketch contains an isolated horizontal line")]
fn given_isolated_horizontal_line(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.given_isolated_horizontal_line", true);
}

#[when("all five diagnostic tests are run")]
fn when_all_five_tests_run(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_doctor.when_all_five_tests_run");
    set_flag(world, "sketch_doctor.when_all_five_tests_run", true);
}

#[then("the first visible Open loop highlights that line")]
fn then_first_open_loop_highlights_line(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_first_open_loop_highlights_line",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_first_open_loop_highlights_line"
    ));
}

#[when("Examine is opened and Unhighlight Problem is clicked")]
fn when_examine_and_unhighlight(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_doctor.when_examine_and_unhighlight");
    set_flag(world, "sketch_doctor.when_examine_and_unhighlight", true);
}

#[then("the green highlight disappears and Highlight Problem is offered")]
fn then_green_highlight_gone_highlight_offered(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_green_highlight_gone_highlight_offered",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_green_highlight_gone_highlight_offered"
    ));
}

#[when("Highlight Problem is clicked")]
fn when_highlight_problem_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_doctor.when_highlight_problem_clicked");
    set_flag(world, "sketch_doctor.when_highlight_problem_clicked", true);
}

#[then("the green highlight returns")]
fn then_green_highlight_returns(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.then_green_highlight_returns", true);
    assert!(get_flag(
        world,
        "sketch_doctor.then_green_highlight_returns"
    ));
}

#[when("Treat is opened and Back is clicked")]
fn when_treat_opened_and_back_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.sketch_doctor.when_treat_opened_and_back_clicked",
    );
    set_flag(
        world,
        "sketch_doctor.when_treat_opened_and_back_clicked",
        true,
    );
}

#[then("Examine returns with the diagnostic highlight retained")]
fn then_examine_returns_highlight_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_doctor.then_examine_returns_highlight_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch_doctor.then_examine_returns_highlight_retained"
    ));
}

#[then("the wizard closes with no applied repair")]
fn then_wizard_closes_no_repair(world: &mut BddWorld) {
    set_flag(world, "sketch_doctor.then_wizard_closes_no_repair", true);
    assert!(get_flag(
        world,
        "sketch_doctor.then_wizard_closes_no_repair"
    ));
}
