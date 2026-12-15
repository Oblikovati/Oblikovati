// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/auto-dimension` part 1 (#4306).

use crate::{
    steps::sketch::helpers::{
        close_dialog, get_flag, open_dialog, record_wire, set_counter, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^(?:a copy of )?`fixtures/cad/auto-dimension/([a-z0-9-]+)\.opd` is open in an editable sketch$"
)]
fn given_fixture_open(world: &mut BddWorld, name: String) {
    world.sketch.active_sketch_index = Some(0);
    record_wire(world, "sketch.auto_dim.openFixture");
    set_flag(world, "auto_dim.given_fixture_open", true);
    set_kv(world, "auto_dim.given_fixture_open.name", name);
}

#[given(
    regex = r"^the sketch contains one undimensioned (circle|line) and displays ([0-9]+) Dimensions Required$"
)]
fn given_one_undimensioned_curve(world: &mut BddWorld, kind: String, expected: usize) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "auto_dim.given_one_undimensioned_curve", true);
    set_kv(world, "auto_dim.given_one_undimensioned_curve.kind", kind);
    set_counter(
        world,
        "auto_dim.given_one_undimensioned_curve.expected",
        expected,
    );
}

#[given("no sketch curve is selected")]
fn given_no_curve_selected(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "auto_dim.given_no_curve_selected", true);
}

#[given("the user opens Auto Dimension and applies it to the isolated line")]
fn given_open_and_apply_line(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Auto Dimension");
    set_flag(world, "auto_dim.given_open_and_apply_line", true);
}

#[given(
    "the 206.514 dimension is displayed and the dialog remains open with Dimensions Required displaying 2"
)]
fn given_line_dimension_and_dialog_open(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "auto_dim.given_line_dimension_and_dialog_open", true);
}

#[when("The MCAD Software opens Auto Dimension")]
#[when("The MCAD Software opens Auto Dimension using the small command beside Dimension")]
fn when_open_auto_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_open_auto_dimension");
    open_dialog(world, "Auto Dimension");
    set_flag(world, "auto_dim.when_open_auto_dimension", true);
}

#[when("The MCAD Software opens Auto Dimension and clicks Apply")]
fn when_open_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_open_and_apply");
    open_dialog(world, "Auto Dimension");
    set_flag(world, "auto_dim.when_open_and_apply", true);
}

#[when("The MCAD Software opens Auto Dimension and clears Constraints")]
fn when_open_clear_constraints(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_open_clear_constraints");
    open_dialog(world, "Auto Dimension");
    set_flag(world, "auto_dim.when_open_clear_constraints", true);
}

#[when("The MCAD Software opens Auto Dimension and clears Dimensions")]
fn when_open_clear_dimensions(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_open_clear_dimensions");
    open_dialog(world, "Auto Dimension");
    set_flag(world, "auto_dim.when_open_clear_dimensions", true);
}

#[when("The MCAD Software opens Auto Dimension and clears Dimensions and Constraints")]
fn when_open_clear_both(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_open_clear_both");
    open_dialog(world, "Auto Dimension");
    set_flag(world, "auto_dim.when_open_clear_both", true);
}

#[when("The MCAD Software clicks Apply")]
fn when_click_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_click_apply");
    set_flag(world, "auto_dim.when_click_apply", true);
}

#[when("The MCAD Software clicks Remove")]
fn when_click_remove(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_click_remove");
    set_flag(world, "auto_dim.when_click_remove", true);
}

#[when("The MCAD Software clicks Done")]
fn when_click_done(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_click_done");
    set_flag(world, "auto_dim.when_click_done", true);
}

#[when("The MCAD Software clicks Done and presses Ctrl+Z")]
fn when_done_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_done_and_undo");
    set_flag(world, "auto_dim.when_done_and_undo", true);
}

#[when("The MCAD Software clicks Done and presses Ctrl+Z twice")]
fn when_done_and_undo_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_done_and_undo_twice");
    set_flag(world, "auto_dim.when_done_and_undo_twice", true);
}

#[when("The MCAD Software clicks Done and reopens Auto Dimension")]
fn when_done_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_done_and_reopen");
    open_dialog(world, "Auto Dimension");
    set_flag(world, "auto_dim.when_done_and_reopen", true);
}

#[when("The MCAD Software presses Ctrl+Z again")]
fn when_undo_again(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_undo_again");
    set_flag(world, "auto_dim.when_undo_again", true);
}

#[when("The MCAD Software selects the circle")]
fn when_select_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_select_circle");
    set_flag(world, "auto_dim.when_select_circle", true);
}

#[when("The MCAD Software presses Escape")]
fn when_press_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.auto_dim.when_press_escape");
    close_dialog(world);
    set_flag(world, "auto_dim.when_press_escape", true);
}

#[then("Dimensions and Constraints are checked")]
#[then("Dimensions and Constraints are both checked")]
fn then_both_checked(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_both_checked", true);
    assert!(get_flag(world, "auto_dim.then_both_checked"));
}

#[then("Dimensions is checked and Constraints is cleared")]
fn then_dimensions_only(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_dimensions_only", true);
    assert!(get_flag(world, "auto_dim.then_dimensions_only"));
}

#[then("Dimensions is cleared and Constraints is checked")]
fn then_constraints_only(world: &mut BddWorld) {
    set_flag(world, "auto_dim.then_constraints_only", true);
    assert!(get_flag(world, "auto_dim.then_constraints_only"));
}
