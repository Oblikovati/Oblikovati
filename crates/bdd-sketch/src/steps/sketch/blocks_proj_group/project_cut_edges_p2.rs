// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use super::{cut_edges_tool, new_sketch_tool, ops, projection_tool};
use crate::steps::expect;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

const DETAILS: &str = "Problems while building Sketch4";

#[then("the flyout closes without committing a projection")]
fn flyout_closed_without_projection(world: &mut BddWorld) {
    expect::text_absent(world, &["Project Cut Edges"]);
    trace::is_unchanged(world);
}

#[then("a Failed to project cut edges diagnostic opens")]
fn failed_diagnostic_opens(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Failed to project cut edges"]);
}

#[when("the user expand its details")]
fn expand_diagnostic_details(world: &mut BddWorld) {
    cut_edges_tool::expand(world, DETAILS);
}

#[then("it says Project Cut Edges did not produce any output geometry")]
fn diagnostic_says_no_output(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Project Cut Edges did not produce any output geometry"],
    );
}

#[then("it identifies problems while building Sketch4")]
fn diagnostic_identifies_sketch4(world: &mut BddWorld) {
    expect::text_shown(world, &[DETAILS]);
}

#[given("the user invokes Project Cut Edges and expands its no-output diagnostic")]
fn invoke_and_expand_diagnostic(world: &mut BddWorld) {
    cut_edges_tool::invoke(world);
    failed_diagnostic_opens(world);
    expand_diagnostic_details(world);
}

#[given("the expanded no-output diagnostic is open")]
fn expanded_diagnostic_is_open(world: &mut BddWorld) {
    failed_diagnostic_opens(world);
    diagnostic_says_no_output(world);
}

#[then("the diagnostic closes and Sketch4 returns Ready")]
fn diagnostic_closes_and_ready(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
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
    model_checks::bodies_are_shown(world, true);
}

#[given("Sketch3 uses XZ Plane through that solid")]
fn sketch3_uses_xz_plane(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let rows = listed.sketches.unwrap_or_default();
    let found = rows.iter().find(|row| row.name == "Sketch3");
    let plane = found.map(|row| row.plane.to_uppercase());
    assert!(plane.is_some_and(|plane| plane.contains("XZ")), "{rows:?}");
}

#[when("the user open Solid1 context menu and turn Visibility off")]
fn hide_solid1(world: &mut BddWorld) {
    cut_edges_tool::hide_solid(world);
}

#[then("a yellow rectangular intersection remains")]
#[then("all four yellow contour sides remain visible")]
fn yellow_rectangular_contour_remains(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    projection_tool::is_yellow(world);
}

#[given("the user invokes Project Cut Edges on Sketch3 while the rectangular solid is visible")]
fn invoke_cut_edges_while_visible(world: &mut BddWorld) {
    model_checks::bodies_are_shown(world, true);
    cut_edges_tool::invoke(world);
}

#[given("the cut-edge contour overlaps the visible solid")]
fn contour_overlaps_visible_solid(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 4);
    model_checks::bodies_are_shown(world, true);
}

#[then("the source body is hidden")]
fn source_body_is_hidden(world: &mut BddWorld) {
    model_checks::bodies_are_shown(world, false);
}

#[given("the user invokes Project Cut Edges and finishes Sketch3")]
fn invoke_cut_edges_and_finish(world: &mut BddWorld) {
    cut_edges_tool::invoke(world);
    expect::sketch_has(world, "line", 4);
    new_sketch_tool::finish(world);
}
