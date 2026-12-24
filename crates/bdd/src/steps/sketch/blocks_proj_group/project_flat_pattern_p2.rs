// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-flat-pattern` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user clicks empty canvas")]
fn when_click_empty_canvas(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user presses Ctrl+Z and clears face hover with an empty-canvas click")]
fn when_undo_and_clear_hover(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the command returns to Ready")]
#[then("the status is Ready")]
fn then_status_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("a yellow outline remains around the base face")]
#[then("the yellow contour returns")]
fn then_yellow_base_outline_present(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the existing contour remains without an additional visible contour")]
fn then_only_base_contour_remains(_world: &mut BddWorld) {
    expect::not_implemented("the existing contour remains without an additional visible contour");
}

#[then("a yellow rectangular contour extends beyond the folded base")]
#[then("the extension is restored")]
fn then_yellow_extension_present(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the base-face contour remains")]
fn then_base_contour_remains(_world: &mut BddWorld) {
    expect::not_implemented("the base-face contour remains");
}

#[then("only the unfolded extension disappears")]
fn then_only_extension_disappears(_world: &mut BddWorld) {
    expect::not_implemented("only the unfolded extension disappears");
}

#[then("the yellow contour is absent")]
fn then_yellow_contour_absent(_world: &mut BddWorld) {
    expect::not_implemented("the yellow contour is absent");
}

#[then("the destination sketch remains active and Fully Constrained")]
fn then_destination_sketch_active_and_fully_constrained(_world: &mut BddWorld) {
    expect::not_implemented("the destination sketch remains active and Fully Constrained");
}
