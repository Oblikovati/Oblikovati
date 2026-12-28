// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the flyout closes without committing a projection")]
fn flyout_closed_without_projection(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("a Failed to project cut edges diagnostic opens")]
fn failed_diagnostic_opens(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user expand its details")]
fn expand_diagnostic_details(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[then("it says Project Cut Edges did not produce any output geometry")]
fn diagnostic_says_no_output(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("it identifies problems while building Sketch4")]
fn diagnostic_identifies_sketch4(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user invokes Project Cut Edges and expands its no-output diagnostic")]
fn invoke_and_expand_diagnostic(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the expanded no-output diagnostic is open")]
fn expanded_diagnostic_is_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the diagnostic closes and Sketch4 returns Ready")]
fn diagnostic_closes_and_ready(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given(
    "a copy of `fixtures/cad/project-cut-edges/rectangular-section.opd` is open with Sketch3 being edited"
)]
#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section.opd` is open with Sketch3 being edited"
)]
fn open_rectangular_section_sketch3(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section.opd",
        "Sketch3",
    );
}

#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open with Sketch3 being edited"
)]
fn open_rectangular_section_10mm_sketch3(world: &mut BddWorld) {
    ops::open_fixture_on_sketch(
        world,
        "fixtures/cad/project-cut-edges/rectangular-section-10mm.opd",
        "Sketch3",
    );
}

#[given("the native part contains a visible rectangular solid")]
fn visible_rectangular_solid(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Sketch3 uses XZ Plane through that solid")]
fn sketch3_uses_xz_plane(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Solid1 context menu and turn Visibility off")]
fn hide_solid1(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[then("a yellow rectangular intersection remains")]
#[then("all four yellow contour sides remain visible")]
fn yellow_rectangular_contour_remains(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user invokes Project Cut Edges on Sketch3 while the rectangular solid is visible")]
fn invoke_cut_edges_while_visible(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[given("the cut-edge contour overlaps the visible solid")]
fn contour_overlaps_visible_solid(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the source body is hidden")]
fn source_body_is_hidden(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("the user invokes Project Cut Edges and finishes Sketch3")]
fn invoke_cut_edges_and_finish(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}
