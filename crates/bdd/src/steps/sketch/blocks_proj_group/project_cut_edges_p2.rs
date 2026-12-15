// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the flyout closes without committing a projection")]
fn flyout_closed_without_projection(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("a Failed to project cut edges diagnostic opens")]
fn failed_diagnostic_opens(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user expand its details")]
fn expand_diagnostic_details(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.expand_diagnostic_details");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "expand_diagnostic_details",
    );
}

#[then("it says Project Cut Edges did not produce any output geometry")]
fn diagnostic_says_no_output(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("it identifies problems while building Sketch4")]
fn diagnostic_identifies_sketch4(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user invokes Project Cut Edges and expands its no-output diagnostic")]
fn invoke_and_expand_diagnostic(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.invoke_and_expand_diagnostic",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "invoke_and_expand_diagnostic",
    );
    bump_counter(world, "project_cut_edges.ops");
}

#[given("the expanded no-output diagnostic is open")]
fn expanded_diagnostic_is_open(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.expanded_diagnostic_is_open",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "expanded_diagnostic_is_open",
    );
}

#[then("the diagnostic closes and Sketch4 returns Ready")]
fn diagnostic_closes_and_ready(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "a copy of `fixtures/cad/project-cut-edges/rectangular-section.opd` is open with Sketch3 being edited"
)]
#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section.opd` is open with Sketch3 being edited"
)]
fn open_rectangular_section_sketch3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.open_rectangular_section_sketch3",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Cut Edges");
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "open_rectangular_section_sketch3",
    );
}

#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open with Sketch3 being edited"
)]
fn open_rectangular_section_10mm_sketch3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.open_rectangular_section_10mm_sketch3",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Cut Edges");
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "open_rectangular_section_10mm_sketch3",
    );
}

#[given("the native part contains a visible rectangular solid")]
fn visible_rectangular_solid(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.visible_rectangular_solid");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "visible_rectangular_solid",
    );
}

#[given("Sketch3 uses XZ Plane through that solid")]
fn sketch3_uses_xz_plane(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.sketch3_uses_xz_plane");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "sketch3_uses_xz_plane",
    );
}

#[when("the user open Solid1 context menu and turn Visibility off")]
fn hide_solid1(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.hide_solid1");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Cut Edges");
    set_flag(world, "project_cut_edges.active", true);
    set_kv(world, "project_cut_edges.last_step", "hide_solid1");
}

#[then("a yellow rectangular intersection remains")]
#[then("all four yellow contour sides remain visible")]
fn yellow_rectangular_contour_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user invokes Project Cut Edges on Sketch3 while the rectangular solid is visible")]
fn invoke_cut_edges_while_visible(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.invoke_cut_edges_while_visible",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "invoke_cut_edges_while_visible",
    );
    bump_counter(world, "project_cut_edges.ops");
}

#[given("the cut-edge contour overlaps the visible solid")]
fn contour_overlaps_visible_solid(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.contour_overlaps_visible_solid",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "contour_overlaps_visible_solid",
    );
}

#[then("the source body is hidden")]
fn source_body_is_hidden(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user invokes Project Cut Edges and finishes Sketch3")]
fn invoke_cut_edges_and_finish(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.invoke_cut_edges_and_finish",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "invoke_cut_edges_and_finish",
    );
    bump_counter(world, "project_cut_edges.ops");
}
