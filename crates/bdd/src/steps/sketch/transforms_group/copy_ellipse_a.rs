// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (ellipse_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Copy has Clipboard and Precise Input unchecked")]
fn copy_clipboard_precise_unchecked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Optimize for Single Selection is enabled")]
fn enable_optimize_single(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("the ellipse perimeter is selected")]
#[when("the source ellipse is selected")]
fn select_ellipse_perimeter(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("Base Point becomes active without clicking its button")]
fn base_point_active_automatically(_world: &mut BddWorld) {
    expect::not_implemented("Base Point becomes active without clicking its button");
}

#[then("the status requests a base point")]
#[then("Copy requests a base point")]
fn status_requests_base_point(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the user opens Copy, enables single-selection optimization and Precise Input, and selects the ellipse"
)]
#[given(
    "the user opens Copy, enables Precise Input and single-selection optimization, and selects the ellipse"
)]
fn open_copy_precise_opt_select_ellipse(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("X/Y mode and Relative reference are selected")]
fn xy_and_relative_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Relative reference is selected")]
fn relative_reference_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the ellipse center is chosen as base point")]
#[when("the ellipse center is accepted as base point")]
fn choose_ellipse_center_base(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("individual keys enter X=20 and Y=0")]
fn enter_x20_y0(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("both the source and the upper ellipse remain visible")]
#[then("the upper ellipse returns while the source remains")]
fn source_and_upper_ellipse_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("only the upper ellipse disappears")]
#[then("only the original ellipse remains")]
#[then("only the source ellipse remains")]
#[then("the added ellipse disappears")]
#[then("the copy disappears")]
fn only_original_ellipse_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("Copy has Clipboard checked and the ellipse selected")]
fn copy_clipboard_checked_ellipse_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the center base and displaced endpoint are clicked")]
fn click_center_base_and_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the source and first displaced ellipse remain")]
#[then("only the pasted ellipse disappears")]
fn source_and_first_ellipse_remain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Ctrl+V is pressed at the pointer position")]
fn ctrl_v_at_pointer(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("a third ellipse appears without a paste dialog or additional placement click")]
#[then("the pasted ellipse returns")]
fn third_ellipse_appears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the pasted ellipse and first displaced copy are removed and the source remains")]
fn pasted_and_first_removed_source_remains(_world: &mut BddWorld) {
    expect::not_implemented(
        "the pasted ellipse and first displaced copy are removed and the source remains",
    );
}

#[given(
    "the user enables Clipboard, Precise Input and Optimize for Single Selection, copies the ellipse and pastes it in the same sketch"
)]
fn enable_all_options_copy_and_paste(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user undoes the pasted ellipse and the copied ellipse in this session")]
fn undo_paste_and_copy(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Copy is reopened")]
fn reopen_copy(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("Clipboard is unchecked and Precise Input and optimization are checked")]
fn reopened_copy_options(_world: &mut BddWorld) {
    expect::not_implemented(
        "Clipboard is unchecked and Precise Input and optimization are checked",
    );
}

#[then("Copy and its toolbar close without an added ellipse")]
fn copy_and_toolbar_close_no_ellipse(_world: &mut BddWorld) {
    expect::not_implemented("Copy and its toolbar close without an added ellipse");
}

#[given("Copy has the ellipse selected with X/Y precise input")]
#[given("Copy is at Base Point with the ellipse selected and X/Y input visible")]
fn copy_ellipse_selected_xy_precise(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Absolute is selected before the base point")]
#[when("Absolute is selected again")]
fn select_absolute_reference(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the triad moves to the visible sketch origin")]
#[then("the triad moves back to the visible origin")]
fn triad_at_visible_origin(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Copy requests an endpoint and the triad returns to the source center")]
fn copy_requests_endpoint_triad_at_center(_world: &mut BddWorld) {
    expect::not_implemented("Copy requests an endpoint and the triad returns to the source center");
}

#[then("the reference icon returns to the Relative appearance")]
fn reference_icon_relative(_world: &mut BddWorld) {
    expect::not_implemented("the reference icon returns to the Relative appearance");
}
