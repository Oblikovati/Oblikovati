// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use super::{new_sketch_tool, ops, spatial_projection_tool as tool};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::{model_checks, panel_checks};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "it contains a 30 mm diameter cylinder centered at (5, 6.2) mm within displayed precision from Z -12 mm to Z -9.617 mm"
)]
fn given_cylinder_geometry(world: &mut BddWorld) {
    expect::solid_count(world, 1);
}

#[given(
    "Sketch3 on XY contains concentric circles centered at (5, 6.2) mm of diameters 8 mm and 4 mm"
)]
fn given_sketch3_concentric_circles(world: &mut BddWorld) {
    tool::source_has_circles(world);
}

#[given("an empty 3D Sketch1 is present")]
fn given_empty_3d_sketch1(world: &mut BddWorld) {
    expect::browser_rows(world, &["3D Sketch1"], true);
    model_checks::has_3d_curves(world, 0);
}

#[given("Sketch3 and the circular solid target face at Z -9.617 mm are visible")]
fn given_sketch3_and_target_face_visible(world: &mut BddWorld) {
    tool::face_is_visible(world);
}

#[given("Sketch3 is active for editing")]
fn given_sketch3_active(world: &mut BddWorld) {
    tool::edit_source(world);
}

#[given("the user opens Project to 3D Sketch")]
#[when("the user opens Project to 3D Sketch")]
fn open_project_to_3d(world: &mut BddWorld) {
    tool::start(world);
}

#[when("the user opens Project to 3D Sketch without selecting a target")]
#[when("the user opens Project to 3D Sketch without a target")]
fn when_open_project_to_3d_without_target(world: &mut BddWorld) {
    tool::start(world);
}

#[given("no target is selected")]
fn given_no_target_selected(world: &mut BddWorld) {
    tool::target_count_is(world, 0);
}

#[when("the user edits `Sketch3` and opens Project to 3D Sketch")]
fn when_edit_sketch3_and_open_project_to_3d(world: &mut BddWorld) {
    tool::edit_source(world);
    tool::start(world);
}

#[when("the user selects the circular target face and accepts the dialog")]
fn when_select_target_face_and_accept(world: &mut BddWorld) {
    tool::choose_face(world);
    tool::accept(world);
}

#[when("the user selects the visible planar circular face")]
fn when_select_visible_planar_circular_face(world: &mut BddWorld) {
    tool::choose_face(world);
}

#[when("the user finishes `Sketch3`")]
fn when_finish_sketch3(world: &mut BddWorld) {
    new_sketch_tool::finish(world);
}

#[when("the user cancels before selecting a target")]
fn when_cancel_before_selecting_target(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    expect::panel_open(world, &[tool::COMMAND], false);
}

#[then("the browser contains `3D Sketch2` with a `Project from Sketch3` child")]
fn then_browser_contains_3d_sketch2_and_child(world: &mut BddWorld) {
    tool::show_link(world);
    expect::browser_rows(world, &["3D Sketch2", tool::LINK], true);
}

#[then("no `Project from Sketch3` child is added to the browser")]
fn then_no_project_from_sketch3_added(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Project from Sketch3", false);
}

#[then("the selected-face badge shows one face")]
fn then_selected_face_badge_shows_one_face(world: &mut BddWorld) {
    expect::panel_open(world, &[tool::COMMAND], true);
    tool::target_count_is(world, 1);
}

#[then("the Faces selector is active")]
fn then_faces_selector_active(world: &mut BddWorld) {
    // The prompt asks for the items of the field that takes the next click.
    tool::target_count_is(world, 0);
    expect::status(world, &["Select faces or planes for the projection"]);
}

#[when("the user expands Origin and selects XZ Plane")]
fn when_expand_origin_and_select_xz_plane(world: &mut BddWorld) {
    new_sketch_tool::show_origin(world);
    tree::choose(world, "XZ Plane");
}
