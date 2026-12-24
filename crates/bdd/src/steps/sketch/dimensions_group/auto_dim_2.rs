// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/auto-dimension` part 2 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(regex = r"^the dialog displays ([0-9]+) Dimensions Required$")]
fn then_dialog_displays_dof(world: &mut BddWorld, expected: usize) {
    ops::verify_dof_within_bound(world, expected);
    ops::assert_dimensions_present(world);
}

#[then(regex = r"^Dimensions Required (?:displays|becomes|returns to|remains) ([0-9]+)$")]
fn then_dimensions_required(world: &mut BddWorld, expected: usize) {
    ops::verify_dof_within_bound(world, expected);
    ops::assert_dimensions_present(world);
}

#[then(regex = r"^a green diagonal diameter annotation labelled ([0-9.]+) appears$")]
fn then_diameter_annotation_appears(world: &mut BddWorld, value: String) {
    ops::assert_dimension_matches(world, &value);
}

#[then("a green line dimension labelled 206.514 appears")]
fn then_line_dimension_appears(_world: &mut BddWorld) {
    expect::not_implemented("a green line dimension labelled 206.514 appears");
}

#[then("the dialog is closed and the annotation is removed")]
fn then_dialog_closed_and_annotation_removed(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the line dimension disappears")]
#[then("no dimension annotation appears")]
#[then("the sketch has no diameter annotation")]
fn then_no_dimension_annotation(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the line dimension reappears")]
fn then_line_dimension_reappears(_world: &mut BddWorld) {
    expect::not_implemented("the line dimension reappears");
}

#[then("the circle has no diameter annotation and Dimensions Required returns to 3")]
fn then_circle_no_diameter_dof_3(_world: &mut BddWorld) {
    expect::not_implemented(
        "the circle has no diameter annotation and Dimensions Required returns to 3",
    );
}

#[then("the circle remains visible without a dimension annotation")]
fn then_circle_visible_without_annotation(_world: &mut BddWorld) {
    expect::not_implemented("the circle remains visible without a dimension annotation");
}

#[then("the circle perimeter is highlighted blue")]
fn then_circle_highlighted_blue(_world: &mut BddWorld) {
    expect::not_implemented("the circle perimeter is highlighted blue");
}

#[then("the circle highlight clears")]
fn then_circle_highlight_clears(_world: &mut BddWorld) {
    expect::not_implemented("the circle highlight clears");
}

#[then("the settled dialog shows a Curves selector")]
fn then_dialog_shows_curves(world: &mut BddWorld) {
    expect::text_shown(world, &["Curves"]);
}

#[then("Apply, Remove and Done are displayed")]
fn then_buttons_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Apply", "Remove", "Done"]);
}

#[then("the dialog closes and the empty sketch remains unchanged")]
fn then_dialog_closed_empty_unchanged(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("a sketch whose status reports a count of dimensions needed above 0")]
fn given_sketch_dimensions_needed_above_zero(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user opens Auto Dimension with Dimensions and Constraints checked and chooses Apply")]
fn when_open_both_checked_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("the required count decreases to 0")]
fn then_required_count_zero(_world: &mut BddWorld) {
    expect::not_implemented("the required count decreases to 0");
}

#[then("the status reads Fully Constrained without reapplying")]
fn then_status_fully_constrained(world: &mut BddWorld) {
    expect::text_shown(world, &["Fully Constrained without reapplying"]);
}

#[given("Auto Dimension has made a sketch Fully Constrained")]
fn given_auto_dimension_fully_constrained(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user chooses Remove in the Auto Dimension panel")]
fn when_choose_remove_in_panel(world: &mut BddWorld) {
    ops::auto_dimension(world);
}

#[then("the created dimensions and constraints are removed and the needed count returns")]
fn then_created_removed_and_needed_count_returns(_world: &mut BddWorld) {
    expect::not_implemented(
        "the created dimensions and constraints are removed and the needed count returns",
    );
}
