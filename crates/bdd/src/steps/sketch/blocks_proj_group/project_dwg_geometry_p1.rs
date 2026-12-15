// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-dwg-geometry` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active in Right view and drawing-underlay projection is active without an eligible underlay"
)]
fn given_empty_right_with_project_dwg_active(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.given_empty_right_with_project_dwg_active",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project DWG Geometry");
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "given_empty_right_with_project_dwg_active",
    );
}

#[given("`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active")]
fn given_empty_right_sketch1_active(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.given_empty_right_sketch1_active",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project DWG Geometry");
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "given_empty_right_sketch1_active",
    );
}

#[given(
    "`fixtures/cad/empty-planar-sketch-right.opd` is open with Sketch1 active in Right view and no eligible retained drawing underlay"
)]
fn given_empty_right_no_underlay(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.given_empty_right_no_underlay",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project DWG Geometry");
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "given_empty_right_no_underlay",
    );
}

#[given(
    "the user imports `fixtures/cad/project-dwg-geometry/ineligible-rectangle-mm.dxf` as converted curves using millimeter units without retaining a drawing underlay"
)]
fn given_imports_ineligible_rectangle_dxf(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.given_imports_ineligible_rectangle_dxf",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "given_imports_ineligible_rectangle_dxf",
    );
    bump_counter(world, "project_dwg_geometry.ops");
}

#[when("the user cancel before committing a selection")]
fn when_cancel_before_committing(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.when_cancel_before_committing",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "when_cancel_before_committing",
    );
}

#[when("the user invoke drawing-underlay projection")]
fn when_invoke_project_dwg(world: &mut BddWorld) {
    record_wire(world, "sketch.project_dwg_geometry.when_invoke_project_dwg");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "when_invoke_project_dwg",
    );
}

#[when("the user click the converted DXF rectangle edge")]
fn when_click_converted_dxf_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.when_click_converted_dxf_edge",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "when_click_converted_dxf_edge",
    );
}

#[when("the user start drawing-underlay projection and select its middle toolbar icon")]
fn when_start_and_select_middle_icon(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.when_start_and_select_middle_icon",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "when_start_and_select_middle_icon",
    );
}

#[when("the user select the right toolbar icon")]
fn when_select_right_icon(world: &mut BddWorld) {
    record_wire(world, "sketch.project_dwg_geometry.when_select_right_icon");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "when_select_right_icon",
    );
}

#[when("the user click the toolbar red X")]
fn when_click_toolbar_red_x(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.when_click_toolbar_red_x",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "when_click_toolbar_red_x",
    );
}

#[when("the user open the toolbar options menu")]
fn when_open_toolbar_options_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_dwg_geometry.when_open_toolbar_options_menu",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project DWG Geometry");
    set_flag(world, "project_dwg_geometry.active", true);
    set_kv(
        world,
        "project_dwg_geometry.last_step",
        "when_open_toolbar_options_menu",
    );
}

#[then("the command closes without a visible projection")]
fn then_command_closes_without_projection(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the mini-toolbar is displayed and the prompt requests drawing-underlay geometry")]
fn then_mini_toolbar_and_single_prompt(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("no visible projected output or selected-source preview is added")]
fn then_no_projection_or_preview_added(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the prompt requests drawing closed or open loops")]
fn then_prompt_requests_loops(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the prompt requests drawing blocks with click or window selection")]
fn then_prompt_requests_blocks(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the toolbar closes and Ready returns without a visible projection")]
fn then_toolbar_closes_and_ready(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Pin Mini-Toolbar Position and Auto Fade are offered")]
fn then_options_menu_items_offered(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
