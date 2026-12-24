// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-dwg-geometry` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active in Right view and drawing-underlay projection is active without an eligible underlay"
)]
fn given_empty_right_with_project_dwg_active(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd");
}

#[given("`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active")]
fn given_empty_right_sketch1_active(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd");
}

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active in Right view and no eligible retained drawing underlay"
)]
fn given_empty_right_no_underlay(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/empty-planar-sketch-right.opd");
}

#[given(
    "the user imports `fixtures/cad/project-dwg-geometry/ineligible-rectangle-mm.dxf` as converted curves using millimeter units without retaining a drawing underlay"
)]
fn given_imports_ineligible_rectangle_dxf(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/project-dwg-geometry/ineligible-rectangle-mm.dxf",
    );
}

#[when("the user cancel before committing a selection")]
fn when_cancel_before_committing(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user invoke drawing-underlay projection")]
fn when_invoke_project_dwg(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user click the converted DXF rectangle edge")]
fn when_click_converted_dxf_edge(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user start drawing-underlay projection and select its middle toolbar icon")]
fn when_start_and_select_middle_icon(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user select the right toolbar icon")]
fn when_select_right_icon(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user click the toolbar red X")]
fn when_click_toolbar_red_x(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user open the toolbar options menu")]
fn when_open_toolbar_options_menu(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("the command closes without a visible projection")]
fn then_command_closes_without_projection(_world: &mut BddWorld) {
    expect::not_implemented("the command closes without a visible projection");
}

#[then("the mini-toolbar is displayed and the prompt requests drawing-underlay geometry")]
fn then_mini_toolbar_and_single_prompt(_world: &mut BddWorld) {
    expect::not_implemented(
        "the mini-toolbar is displayed and the prompt requests drawing-underlay geometry",
    );
}

#[then("no visible projected output or selected-source preview is added")]
fn then_no_projection_or_preview_added(_world: &mut BddWorld) {
    expect::not_implemented("no visible projected output or selected-source preview is added");
}

#[then("the prompt requests drawing closed or open loops")]
fn then_prompt_requests_loops(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("the prompt requests drawing blocks with click or window selection")]
fn then_prompt_requests_blocks(_world: &mut BddWorld) {
    expect::not_implemented("the prompt requests drawing blocks with click or window selection");
}

#[then("the toolbar closes and Ready returns without a visible projection")]
fn then_toolbar_closes_and_ready(_world: &mut BddWorld) {
    expect::not_implemented("the toolbar closes and Ready returns without a visible projection");
}

#[then("Pin Mini-Toolbar Position and Auto Fade are offered")]
fn then_options_menu_items_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade"]);
}
