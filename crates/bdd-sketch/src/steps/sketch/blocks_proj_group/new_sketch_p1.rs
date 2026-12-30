// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `new-sketch` (#4306).

use super::{new_sketch_tool, ops};
use crate::steps::{expect, shell::browser_tree::tree};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const SOLID: &str = "fixtures/cad/new-sketch/solid-10.opd";

#[given("a part with a sketch that no feature uses")]
fn part_with_unused_sketch(world: &mut BddWorld) {
    new_sketch_tool::open_part(world, "fixtures/cad/region-properties/single-rectangle.opd");
}

#[when("the user right-clicks the sketch in the browser and chooses Delete")]
fn right_click_sketch_and_delete(world: &mut BddWorld) {
    tree::choose(world, "Sketch1");
    new_sketch_tool::note_picture(world);
    tree::choose_in_menu(world, "Sketch1", "Delete");
}

#[then("the sketch is removed from the browser and the viewport")]
fn sketch_removed_from_browser_and_viewport(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1"], false);
    new_sketch_tool::has_only(world, &[]);
    new_sketch_tool::picture_is_same(world, false);
}

#[then("Undo restores it")]
fn undo_restores_deleted_sketch(world: &mut BddWorld) {
    ops::undo(world);
    new_sketch_tool::has_only(world, &["Sketch1"]);
    // The first picture shows the selected sketch.
    tree::choose(world, "Sketch1");
    new_sketch_tool::picture_is_same(world, true);
}

#[given("a part whose first extrusion consumes a sketch")]
fn part_with_extrusion_consuming_sketch(world: &mut BddWorld) {
    new_sketch_tool::open_part(world, SOLID);
    expect::browser_rows(world, &["Extrusion1"], true);
}

#[when("the user deletes that sketch")]
fn delete_consumed_sketch(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Sketch1", "Delete");
}

#[then(
    "the application states that the dependent feature will be affected and asks for confirmation"
)]
fn dependent_feature_confirmation_shown(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["dependent"]);
}

#[then("cancelling leaves the sketch and the feature unchanged")]
fn cancelling_leaves_sketch_and_feature_unchanged(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
    expect::dialog_open(world, false);
    expect::browser_rows(world, &["Sketch1", "Extrusion1"], true);
    expect::solid_count(world, 1);
}

#[when("the user invoke Start 2D Sketch and select its broad planar face")]
fn select_face_for_sketch(world: &mut BddWorld) {
    let face = new_sketch_tool::front_of_body(world);
    new_sketch_tool::start_on_place(world, face);
}

#[then("FRONT view and empty Fully Constrained status are displayed")]
fn face_sketch_view(world: &mut BddWorld) {
    new_sketch_tool::is_new(world, "Sketch2");
    new_sketch_tool::faces(world, "front");
}

#[when("the user choose Finish Sketch")]
fn finish_face_sketch(world: &mut BddWorld) {
    new_sketch_tool::finish(world);
}

#[then("Sketch2 is retained beside Extrusion1")]
fn retained_face_sketch(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch2", "Extrusion1"], true);
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 and the Origin browser expanded"
)]
#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open with only Sketch1")]
fn open_planar_empty_xy(world: &mut BddWorld) {
    new_sketch_tool::open_part(world, "fixtures/cad/planar-sketch-empty-xy.opd");
    new_sketch_tool::show_origin(world);
    new_sketch_tool::has_only(world, &["Sketch1"]);
}

#[given("the user starts a 2D sketch and selects XZ Plane to create empty Sketch2")]
fn start_xz_sketch2(world: &mut BddWorld) {
    new_sketch_tool::start_on(world, "XZ Plane");
    new_sketch_tool::is_new(world, "Sketch2");
}

#[given("the user creates empty Sketch2 on XZ Plane and chooses Finish Sketch")]
fn create_and_finish_xz_sketch2(world: &mut BddWorld) {
    new_sketch_tool::start_on(world, "XZ Plane");
    new_sketch_tool::finish(world);
    new_sketch_tool::has_only(world, &["Sketch1", "Sketch2"]);
}

#[given("`fixtures/cad/new-sketch/two-empty.opd` is open with Sketch1 and Sketch2")]
fn open_two_empty(world: &mut BddWorld) {
    new_sketch_tool::open_part(world, "fixtures/cad/new-sketch/two-empty.opd");
    new_sketch_tool::has_only(world, &["Sketch1", "Sketch2"]);
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with its 10 mm rectangular extrusion")]
fn open_solid_10(world: &mut BddWorld) {
    new_sketch_tool::open_part(world, SOLID);
    expect::browser_rows(world, &["Extrusion1"], true);
    expect::solid_count(world, 1);
}
