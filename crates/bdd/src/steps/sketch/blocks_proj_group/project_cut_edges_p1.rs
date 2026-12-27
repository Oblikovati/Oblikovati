// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user draws a 10 mm radius circle in Sketch1 and finishes the sketch")]
fn draw_10mm_circle_and_finish(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user extrudes its profile symmetrically 20 mm to create a cylindrical solid")]
fn extrude_cylinder_symmetrically_20mm(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user creates Sketch3 on the original XY plane through the cylinder and edits it")]
fn create_and_edit_sketch3_xy(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the cylinder intersects active Sketch3")]
fn cylinder_intersects_sketch3(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user invokes Project Cut Edges in this session and creates the circular intersection")]
fn invoke_cut_edges_circular_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invoke Project Cut Edges")]
fn when_invoke_project_cut_edges(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[then("a yellow circular intersection appears and the status returns Ready")]
fn yellow_circular_intersection_and_ready(_world: &mut BddWorld) {
    expect::not_implemented("a yellow circular intersection appears and the status returns Ready");
}

#[then("no body-selection dialog is offered")]
fn no_body_selection_dialog(_world: &mut BddWorld) {
    expect::not_implemented("no body-selection dialog is offered");
}

#[when("the user press F7")]
fn press_f7(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[then("Slice Graphics changes the section display")]
fn slice_graphics_changes_display(_world: &mut BddWorld) {
    expect::not_implemented("Slice Graphics changes the section display");
}

#[then("the yellow intersection boundary is removed")]
fn yellow_intersection_removed(_world: &mut BddWorld) {
    expect::not_implemented("the yellow intersection boundary is removed");
}

#[then("the circle and center point reappear")]
fn circle_and_center_reappear(_world: &mut BddWorld) {
    expect::not_implemented("the circle and center point reappear");
}

#[given(
    "a copy of `fixtures/cad/project-cut-edges/outside-plane.opd` is open with Sketch4 being edited"
)]
fn open_outside_plane_sketch4(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/project-cut-edges/outside-plane.opd");
}

#[given("Work Plane1 is offset 50 mm from XZ Plane")]
fn work_plane1_offset_50mm(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("active Sketch4 uses that plane with Solid1 visible")]
fn active_sketch4_with_solid1_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Sketch4 is Ready")]
fn sketch4_is_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open the projection flyout")]
fn open_projection_flyout(world: &mut BddWorld) {
    ops::project_cut_edges(world);
}

#[when("the user press Escape before selecting Project Cut Edges")]
fn press_escape_on_flyout(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}
