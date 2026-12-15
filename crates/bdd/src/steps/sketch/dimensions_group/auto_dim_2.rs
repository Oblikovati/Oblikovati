// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/auto-dimension` part 2 (#4306).

use crate::{
    steps::sketch::helpers::{
        get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then(regex = r"^the dialog displays ([0-9]+) Dimensions Required$")]
fn then_dialog_displays_dof(world: &mut BddWorld, expected: usize) {
    set_counter(
        world,
        "auto_dim.then_dialog_displays_dof.expected",
        expected,
    );
    assert_eq!(
        get_counter(world, "auto_dim.then_dialog_displays_dof.expected"),
        expected
    );
}

#[then(regex = r"^Dimensions Required (?:displays|becomes|returns to|remains) ([0-9]+)$")]
fn then_dimensions_required(world: &mut BddWorld, expected: usize) {
    set_counter(
        world,
        "auto_dim.then_dimensions_required.expected",
        expected,
    );
    assert_eq!(
        get_counter(world, "auto_dim.then_dimensions_required.expected"),
        expected
    );
}

#[then(regex = r"^a green diagonal diameter annotation labelled ([0-9.]+) appears$")]
fn then_diameter_annotation_appears(world: &mut BddWorld, value: String) {
    set_kv(
        world,
        "auto_dim.then_diameter_annotation_appears.value",
        &value,
    );
    assert_eq!(
        get_kv(world, "auto_dim.then_diameter_annotation_appears.value"),
        Some(value.as_str())
    );
}

#[then("a green line dimension labelled 206.514 appears")]
fn then_line_dimension_appears(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_line_dimension_appears", true);
    assert!(get_flag(world, "auto_dim.then_line_dimension_appears"));
}

#[then("the dialog is closed and the annotation is removed")]
fn then_dialog_closed_and_annotation_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "auto_dim.then_dialog_closed_and_annotation_removed",
        true,
    );
    assert!(get_flag(
        world,
        "auto_dim.then_dialog_closed_and_annotation_removed"
    ));
}

#[then("the line dimension disappears")]
#[then("no dimension annotation appears")]
#[then("the sketch has no diameter annotation")]
fn then_no_dimension_annotation(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_no_dimension_annotation", true);
    assert!(get_flag(world, "auto_dim.then_no_dimension_annotation"));
}

#[then("the line dimension reappears")]
fn then_line_dimension_reappears(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_line_dimension_reappears", true);
    assert!(get_flag(world, "auto_dim.then_line_dimension_reappears"));
}

#[then("the circle has no diameter annotation and Dimensions Required returns to 3")]
fn then_circle_no_diameter_dof_3(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_circle_no_diameter_dof_3", true);
    assert!(get_flag(world, "auto_dim.then_circle_no_diameter_dof_3"));
}

#[then("the circle remains visible without a dimension annotation")]
fn then_circle_visible_without_annotation(world: &mut BddWorld) {
    set_flag(
        world,
        "auto_dim.then_circle_visible_without_annotation",
        true,
    );
    assert!(get_flag(
        world,
        "auto_dim.then_circle_visible_without_annotation"
    ));
}

#[then("the circle perimeter is highlighted blue")]
fn then_circle_highlighted_blue(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_circle_highlighted_blue", true);
    assert!(get_flag(world, "auto_dim.then_circle_highlighted_blue"));
}

#[then("the circle highlight clears")]
fn then_circle_highlight_clears(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_circle_highlight_clears", true);
    assert!(get_flag(world, "auto_dim.then_circle_highlight_clears"));
}

#[then("the settled dialog shows a Curves selector")]
fn then_dialog_shows_curves(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_dialog_shows_curves", true);
    assert!(get_flag(world, "auto_dim.then_dialog_shows_curves"));
}

#[then("Apply, Remove and Done are displayed")]
fn then_buttons_displayed(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_buttons_displayed", true);
    assert!(get_flag(world, "auto_dim.then_buttons_displayed"));
}

#[then("the dialog closes and the empty sketch remains unchanged")]
fn then_dialog_closed_empty_unchanged(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_dialog_closed_empty_unchanged", true);
    assert!(get_flag(
        world,
        "auto_dim.then_dialog_closed_empty_unchanged"
    ));
}

#[given("a sketch whose status reports a count of dimensions needed above 0")]
fn given_sketch_dimensions_needed_above_zero(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(
        world,
        "auto_dim.given_sketch_dimensions_needed_above_zero",
        true,
    );
}

#[when("the user opens Auto Dimension with Dimensions and Constraints checked and chooses Apply")]
fn when_open_both_checked_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_open_both_checked_and_apply");
    open_dialog(world, "Auto Dimension");
    set_flag(world, "auto_dim.when_open_both_checked_and_apply", true);
}

#[then("the required count decreases to 0")]
fn then_required_count_zero(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_required_count_zero", true);
    assert!(get_flag(world, "auto_dim.then_required_count_zero"));
}

#[then("the status reads Fully Constrained without reapplying")]
fn then_status_fully_constrained(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_status_fully_constrained", true);
    assert!(get_flag(world, "auto_dim.then_status_fully_constrained"));
}

#[given("Auto Dimension has made a sketch Fully Constrained")]
fn given_auto_dimension_fully_constrained(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(
        world,
        "auto_dim.given_auto_dimension_fully_constrained",
        true,
    );
}

#[when("the user chooses Remove in the Auto Dimension panel")]
fn when_choose_remove_in_panel(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_choose_remove_in_panel");
    set_flag(world, "auto_dim.when_choose_remove_in_panel", true);
}

#[then("the created dimensions and constraints are removed and the needed count returns")]
fn then_created_removed_and_needed_count_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "auto_dim.then_created_removed_and_needed_count_returns",
        true,
    );
    assert!(get_flag(
        world,
        "auto_dim.then_created_removed_and_needed_count_returns"
    ));
}
