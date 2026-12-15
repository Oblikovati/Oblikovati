// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_09` (#4307).

use crate::steps::shell::helpers::step_check;
use crate::world::BddWorld;
use cucumber::then;

#[then("the browser extends to the status area above the bottom row")]
fn then_wireframe_tabs_browser_reaches_status(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.browser_reaches_status",
    );
}

#[then("the document tab strip begins at the viewport's left edge")]
#[then("no document tabs appear below the model browser")]
fn then_wireframe_tabs_tabs_start_at_viewport(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.tabs_start_at_viewport",
    );
}

#[then("the document tab strip ends at the viewport's right edge")]
fn then_wireframe_tabs_tabs_end_at_viewport(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.tabs_end_at_viewport",
    );
}

#[then("the status area spans the full application width")]
fn then_wireframe_tabs_status_spans_window(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "wireframe_tabs.status_spans_window",
    );
}
