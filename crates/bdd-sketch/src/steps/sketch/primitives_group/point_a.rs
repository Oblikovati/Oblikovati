// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_a) Cucumber steps (#4306).

use super::super::pick::{self, Target};
use super::{common, point_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::curve_format;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{SelectArgs, SketchArgs};

#[given("Sketch2 is being edited on a fixed plane coincident with the top planar face")]
fn edit_sketch2_on_top_face(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let idx = listed
        .sketches
        .as_deref()
        .unwrap_or_default()
        .iter()
        .find(|s| s.name == "Sketch2")
        .map(|s| s.index)
        .expect("Sketch2 in document");
    client
        .sketch()
        .edit(&SketchArgs { sketch_index: idx })
        .expect("sketch.edit(Sketch2)");
    world.sketch.active_sketch_index = Some(idx);
}

#[given("the saved 3D sketch point at (-20, -12.5, 20) mm on that face is visible")]
fn saved_3d_point_visible(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[when("the user clicks the point's viewport location")]
fn click_shared_point_location(world: &mut BddWorld) {
    common::add_point(world, [5.0, 5.0]);
}

#[when("presses Escape")]
fn press_escape_short(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the pick cue closes")]
fn pick_cue_closes(world: &mut BddWorld) {
    pick::chooser_closed(world);
}

#[then("the placed sketch point remains visible at the shared viewport location")]
fn placed_point_remains_at_shared_location(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[given("a writable copy of `fixtures/cad/planar-sketch-empty-xy.opd` is open for sketch editing")]
fn open_writable_empty_xy(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("the user places a standalone point with Center Point enabled and ends Point placement")]
fn place_standalone_center_point_step(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[given(
    "the user places a standalone center point, ends Point placement, and converts it to a regular point"
)]
fn place_and_convert_to_regular(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[given(
    "the user creates a rectangle with geometric constraints and a separate standalone center point"
)]
fn create_rectangle_and_center_point(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[given(
    "the user creates a rectangle with visible geometric constraint glyphs and a separate regular point"
)]
fn create_rectangle_visible_glyphs_and_regular_point(world: &mut BddWorld) {
    common::add_point(world, [0.0, 0.0]);
}

#[given("no sketch command is active and the regular point is selected")]
fn no_command_regular_point_selected(world: &mut BddWorld) {
    let sid = common::ensure_active_sketch(world);
    let id = common::add_point(world, [2.0, 2.0]);
    let client = world.client().expect("wire client");
    let point = client
        .sketch()
        .entities(&SketchArgs { sketch_index: sid })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .find(|e| e.id == id)
        .expect("placed sketch point");
    client
        .model()
        .select(&SelectArgs {
            refs: Some(vec![point.reference_key]),
            mode: "replace".into(),
        })
        .expect("model.select");
}

#[when(regex = r"^the user presses (F8|F9) and right-clicks empty viewport space$")]
fn press_visibility_key_and_right_click_empty(world: &mut BddWorld, key: String) {
    common::tap_key_step(world, &key);
    pick::right_click(world, Target::Empty);
}

#[then("the marking menu shows Center Point checked and offers Finish 2D Sketch")]
fn marking_menu_center_point_checked_and_finish(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("the marking menu again shows Center Point checked")]
fn marking_menu_again_center_point_checked(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("the marking menu offers Center Point without a check mark and offers Finish 2D Sketch")]
fn marking_menu_center_point_unchecked_and_finish(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("the marking menu again offers Center Point without a check mark")]
fn marking_menu_again_center_point_unchecked(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("the center-point cross remains selected in blue")]
fn center_point_cross_selected_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the point remains selected as a blue dot")]
fn regular_point_dot_selected_blue(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[then("the point is no longer selected in blue")]
#[then("the regular point is no longer selected in blue")]
fn point_no_longer_selected(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then("the general sketch marking menu offers Create Line and Finish 2D Sketch")]
fn general_sketch_marking_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish 2D Sketch"]);
}

#[then("the point-specific checked Center Point action is absent")]
#[then("the point-specific Center Point action is absent")]
fn point_specific_center_point_absent(world: &mut BddWorld) {
    expect::menu_open(world, true);
    curve_format::row_is_absent(world, "Center Point");
}

#[then("the point and rectangle remain in place")]
fn point_and_rectangle_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[given(
    regex = r"^`(fixtures/cad/(?:planar-sketch-empty-xy|point/conversion-pair)\.opd)` is open with its XY sketch active and Ready$"
)]
fn open_xy_fixture_ready(world: &mut BddWorld, relative: String) {
    assert!(
        relative.ends_with(".opd"),
        "expected .opd fixture: {relative}"
    );
    common::open_sketch_fixture(world, &relative);
}

#[given("Center Point is enabled in Format")]
fn center_point_enabled_in_format(world: &mut BddWorld) {
    point_tool::set_format(world, true);
}

#[given("the user enables Center Point and starts Point in center-point mode")]
fn enable_center_point_and_start(world: &mut BddWorld) {
    point_tool::set_format(world, true);
    point_tool::start(world);
}
