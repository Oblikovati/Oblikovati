// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_09` (#4307).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("the browser extends to the status area above the bottom row")]
fn then_wireframe_tabs_browser_reaches_status(_world: &mut BddWorld) {
    expect::not_implemented("the browser extends to the status area above the bottom row");
}

#[then("the document tab strip begins at the viewport's left edge")]
#[then("no document tabs appear below the model browser")]
fn then_wireframe_tabs_tabs_start_at_viewport(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the document tab strip ends at the viewport's right edge")]
fn then_wireframe_tabs_tabs_end_at_viewport(_world: &mut BddWorld) {
    expect::not_implemented("the document tab strip ends at the viewport's right edge");
}

#[then("the status area spans the full application width")]
fn then_wireframe_tabs_status_spans_window(_world: &mut BddWorld) {
    expect::not_implemented("the status area spans the full application width");
}
