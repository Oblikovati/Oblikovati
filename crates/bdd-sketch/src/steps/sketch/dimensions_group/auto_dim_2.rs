// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/auto-dimension` part 2 (#4306).

use super::{auto_dim_tool as tool, ops};
use crate::steps::{
    expect,
    sketch::{
        pick::{self, Target},
        trace,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(regex = r"^the dialog displays ([0-9]+) Dimensions Required$")]
fn then_dialog_displays_dof(world: &mut BddWorld, expected: i64) {
    tool::requires(world, expected);
}

#[then(regex = r"^Dimensions Required (?:displays|becomes|remains) ([0-9]+)$")]
fn then_dimensions_required(world: &mut BddWorld, expected: i64) {
    tool::requires(world, expected);
}

/// The panel is closed at some of these steps, thus only the solver has the number.
#[then(regex = r"^Dimensions Required returns to ([0-9]+)$")]
fn then_required_returns(world: &mut BddWorld, expected: i64) {
    expect::dimensions_needed(world, expected);
}

#[then(regex = r"^a green diagonal diameter annotation labelled ([0-9.]+) appears$")]
fn then_diameter_annotation_appears(world: &mut BddWorld, value: String) {
    tool::has_size(world, "diameter", &value);
}

#[then("a green line dimension labelled 206.514 appears")]
fn then_line_dimension_appears(world: &mut BddWorld) {
    tool::has_size(world, "distance", "206.514");
}

#[then("the dialog is closed and the annotation is removed")]
fn then_dialog_closed_and_annotation_removed(world: &mut BddWorld) {
    tool::is_closed(world);
    tool::has_no_size(world);
}

#[then("the line dimension disappears")]
#[then("no dimension annotation appears")]
#[then("the sketch has no diameter annotation")]
fn then_no_dimension_annotation(world: &mut BddWorld) {
    tool::has_no_size(world);
}

#[then("the line dimension reappears")]
fn then_line_dimension_reappears(world: &mut BddWorld) {
    tool::has_size(world, "distance", "206.514");
}

#[then("the circle has no diameter annotation and Dimensions Required returns to 3")]
fn then_circle_no_diameter_dof_3(world: &mut BddWorld) {
    tool::has_no_size(world);
    expect::dimensions_needed(world, 3);
}

#[then("the circle remains visible without a dimension annotation")]
fn then_circle_visible_without_annotation(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
    tool::has_no_size(world);
}

#[then("the circle perimeter is highlighted blue")]
fn then_circle_highlighted_blue(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::CirclePerimeter, true);
}

#[then("the circle highlight clears")]
fn then_circle_highlight_clears(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::CirclePerimeter, false);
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
    tool::is_closed(world);
    trace::is_unchanged(world);
}

#[given("a sketch whose status reports a count of dimensions needed above 0")]
fn given_sketch_dimensions_needed_above_zero(world: &mut BddWorld) {
    tool::draw_anchored_rectangle(world);
}

#[when("the user opens Auto Dimension with Dimensions and Constraints checked and chooses Apply")]
fn when_open_both_checked_and_apply(world: &mut BddWorld) {
    tool::open_and_apply(world);
}

#[then("the required count decreases to 0")]
fn then_required_count_zero(world: &mut BddWorld) {
    tool::requires(world, 0);
}

#[then("the status reads Fully Constrained without reapplying")]
fn then_status_fully_constrained(world: &mut BddWorld) {
    expect::text_shown(world, &["Fully Constrained"]);
}

#[given("Auto Dimension has made a sketch Fully Constrained")]
fn given_auto_dimension_fully_constrained(world: &mut BddWorld) {
    tool::draw_anchored_rectangle(world);
    tool::open_and_apply(world);
    tool::requires(world, 0);
}

#[when("the user chooses Remove in the Auto Dimension panel")]
fn when_choose_remove_in_panel(world: &mut BddWorld) {
    ops::click_ui(world, "Remove");
}

#[then("the created dimensions and constraints are removed and the needed count returns")]
fn then_created_removed_and_needed_count_returns(world: &mut BddWorld) {
    tool::is_at_start(world);
}
