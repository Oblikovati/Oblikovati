// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-flat-pattern` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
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
fn then_yellow_base_outline_present(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    view_colors::shows(world, view_colors::YELLOW, true);
}

#[then("the existing contour remains without an additional visible contour")]
fn then_only_base_contour_remains(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[then("a yellow rectangular contour extends beyond the folded base")]
#[then("the extension is restored")]
fn then_yellow_extension_present(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 8);
    view_colors::shows(world, view_colors::YELLOW, true);
}

#[then("the base-face contour remains")]
fn then_base_contour_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    view_colors::shows(world, view_colors::YELLOW, true);
}

#[then("only the unfolded extension disappears")]
fn then_only_extension_disappears(world: &mut BddWorld) {
    trace::went_away(world);
    expect::sketch_has(world, "line", 4);
}

#[then("the yellow contour is absent")]
fn then_yellow_contour_absent(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::YELLOW, false);
}

#[then("the destination sketch remains active and Fully Constrained")]
fn then_destination_sketch_active_and_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}
