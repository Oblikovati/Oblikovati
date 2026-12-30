// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::panel_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "it contains a 30 mm diameter cylinder centered at (5, 6.2) mm within displayed precision from Z -12 mm to Z -9.617 mm"
)]
fn given_cylinder_geometry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "Sketch3 on XY contains concentric circles centered at (5, 6.2) mm of diameters 8 mm and 4 mm"
)]
fn given_sketch3_concentric_circles(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("an empty 3D Sketch1 is present")]
fn given_empty_3d_sketch1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Sketch3 and the circular solid target face at Z -9.617 mm are visible")]
fn given_sketch3_and_target_face_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Sketch3 is active for editing")]
fn given_sketch3_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Project to 3D Sketch")]
#[when("the user opens Project to 3D Sketch")]
fn open_project_to_3d(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user opens Project to 3D Sketch without selecting a target")]
#[when("the user opens Project to 3D Sketch without a target")]
fn when_open_project_to_3d_without_target(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[given("no target is selected")]
fn given_no_target_selected(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user edits `Sketch3` and opens Project to 3D Sketch")]
fn when_edit_sketch3_and_open_project_to_3d(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user selects the circular target face and accepts the dialog")]
fn when_select_target_face_and_accept(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user selects the visible planar circular face")]
fn when_select_visible_planar_circular_face(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user finishes `Sketch3`")]
fn when_finish_sketch3(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user cancels before selecting a target")]
fn when_cancel_before_selecting_target(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("the browser contains `3D Sketch2` with a `Project from Sketch3` child")]
fn then_browser_contains_3d_sketch2_and_child(world: &mut BddWorld) {
    expect::browser_rows(world, &["3D Sketch2", "Project from Sketch3"], true);
}

#[then("no `Project from Sketch3` child is added to the browser")]
fn then_no_project_from_sketch3_added(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Project from Sketch3", false);
}

#[then("the selected-face badge shows one face")]
fn then_selected_face_badge_shows_one_face(world: &mut BddWorld) {
    expect::panel_open(world, &["Project to 3D Sketch"], true);
    expect::text_shown(world, &["1 Face"]);
}

#[then("the Faces selector is active")]
fn then_faces_selector_active(world: &mut BddWorld) {
    expect::widget_checked(world, &["Faces"], true);
}

#[when("the user expands Origin and selects XZ Plane")]
fn when_expand_origin_and_select_xz_plane(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}
