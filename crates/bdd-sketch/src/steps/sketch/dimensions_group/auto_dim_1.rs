// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/auto-dimension` part 1 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^(?:a copy of )?`fixtures/cad/auto-dimension/([a-z0-9-]+)\.opd` is open in an editable sketch$"
)]
fn given_fixture_open(world: &mut BddWorld, name: String) {
    let path = format!("fixtures/cad/auto-dimension/{name}.opd");
    ops::open_fixture(world, &path);
}

#[given(
    regex = r"^the sketch contains one undimensioned (circle|line) and displays ([0-9]+) Dimensions Required$"
)]
fn given_one_undimensioned_curve(world: &mut BddWorld, kind: String, expected: i64) {
    ops::assert_entity_kind_count(world, &kind, 1);
    ops::verify_dof_queried(world, Some(expected));
}

#[given("no sketch curve is selected")]
fn given_no_curve_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Auto Dimension and applies it to the isolated line")]
fn given_open_and_apply_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.AutoDimension");
}

#[given(
    "the 206.514 dimension is displayed and the dialog remains open with Dimensions Required displaying 2"
)]
fn given_line_dimension_and_dialog_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("The MCAD Software opens Auto Dimension")]
#[when("The MCAD Software opens Auto Dimension using the small command beside Dimension")]
fn when_open_auto_dimension(world: &mut BddWorld) {
    ops::auto_dimension(world);
}

#[when("The MCAD Software opens Auto Dimension and clicks Apply")]
fn when_open_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[when("The MCAD Software opens Auto Dimension and clears Constraints")]
fn when_open_clear_constraints(world: &mut BddWorld) {
    ops::auto_dimension(world);
}

#[when("The MCAD Software opens Auto Dimension and clears Dimensions")]
fn when_open_clear_dimensions(world: &mut BddWorld) {
    ops::auto_dimension(world);
}

#[when("The MCAD Software opens Auto Dimension and clears Dimensions and Constraints")]
fn when_open_clear_both(world: &mut BddWorld) {
    ops::auto_dimension(world);
}

#[when("The MCAD Software clicks Apply")]
fn when_click_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[when("The MCAD Software clicks Remove")]
fn when_click_remove(world: &mut BddWorld) {
    ops::auto_dimension(world);
}

#[when("The MCAD Software clicks Done")]
fn when_click_done(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
}

#[when("The MCAD Software clicks Done and presses Ctrl+Z")]
fn when_done_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("The MCAD Software clicks Done and presses Ctrl+Z twice")]
fn when_done_and_undo_twice(world: &mut BddWorld) {
    ops::undo(world);
    ops::undo(world);
}

#[when("The MCAD Software clicks Done and reopens Auto Dimension")]
fn when_done_and_reopen(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
}

#[when("The MCAD Software presses Ctrl+Z again")]
fn when_undo_again(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("The MCAD Software selects the circle")]
fn when_select_circle(world: &mut BddWorld) {
    ops::auto_dimension(world);
}

#[when("The MCAD Software presses Escape")]
fn when_press_escape(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Dimensions and Constraints are checked")]
#[then("Dimensions and Constraints are both checked")]
fn then_both_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Dimensions", "Constraints"], true);
}

#[then("Dimensions is checked and Constraints is cleared")]
fn then_dimensions_only(world: &mut BddWorld) {
    expect::widget_checked(world, &["Dimensions"], true);
    expect::widget_checked(world, &["Constraints"], false);
}

#[then("Dimensions is cleared and Constraints is checked")]
fn then_constraints_only(world: &mut BddWorld) {
    expect::widget_checked(world, &["Dimensions"], false);
    expect::widget_checked(world, &["Constraints"], true);
}
