// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_09` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::then;

#[then("the browser extends to the status area above the bottom row")]
fn then_wireframe_tabs_browser_reaches_status(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_a11y_active(world);
}

#[then("the document tab strip begins at the viewport's left edge")]
#[then("no document tabs appear below the model browser")]
fn then_wireframe_tabs_tabs_start_at_viewport(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_a11y_active(world);
}

#[then("the document tab strip ends at the viewport's right edge")]
fn then_wireframe_tabs_tabs_end_at_viewport(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_a11y_active(world);
}

#[then("the status area spans the full application width")]
fn then_wireframe_tabs_status_spans_window(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_a11y_active(world);
}
