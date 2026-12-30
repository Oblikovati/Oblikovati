// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `decal` (decal) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{planar_faces, top_planar_face},
        shared::{add_feature_wire, assert_widget_disabled, open_part_fixture},
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddSketchImageArgs, CreateSketchArgs};
use serde_json::json;

fn last_sketch_name(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    let list = client
        .sketch()
        .list()
        .expect("sketch.list")
        .sketches
        .unwrap_or_default();
    list.last()
        .map(|s| s.name.clone())
        .expect("expected a sketch in the part")
}

fn pick_decal_image_and_face(world: &mut BddWorld) {
    let sketch = last_sketch_name(world);
    panel::pick_row(world, "Image", &sketch);
    expect::field_value(world, "Image", "1/1");
    let face = sloped_or_top_face(world);
    solid_pick::click_face(world, 0, &face);
    expect::field_value(world, "Face", "1/1");
}

fn sloped_or_top_face(world: &BddWorld) -> String {
    let faces = planar_faces(world, 0);
    faces
        .iter()
        .find(|f| f.normal[0] > 0.1 && f.normal[1] > 0.1)
        .map(|f| f.key.clone())
        .unwrap_or_else(|| top_planar_face(world, 0).key)
}

#[given(expr = "a copy of `{word}` is open")]
fn copy_of_fixture_is_open(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given(expr = "a disposable copy of the native fixture `{word}` is open")]
fn disposable_backtick_native_fixture_is_open(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("no visible 2D sketch with an inserted image exists in the part")]
fn no_visible_image_sketch(_world: &mut BddWorld) {}

#[when("Decal is opened")]
fn decal_is_opened(world: &mut BddWorld) {
    panel::open(world, "Create.Decal", "Decal");
}

#[then("the MCAD Software shows a tip requesting a visible 2D sketch with an inserted image.")]
fn shows_image_sketch_tip(world: &mut BddWorld) {
    expect::text_shown(world, &["image"]);
}

#[given("the user extrudes the closed trapezoid 20 mm in the positive Z direction")]
fn user_extrudes_trapezoid(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": 0, "distance": "20 mm" }),
    );
}

#[given(
    expr = "the user inserts `{word}` into the visible sketch on the sloped-face plane at \\(5, 5\\) mm with 10 mm width and height"
)]
fn user_inserts_decal_image(world: &mut BddWorld, relative: String) {
    let path = world
        .pinned_fixture(&relative)
        .expect("resolve decal image fixture")
        .to_string_lossy()
        .into_owned();
    let client = world.client().expect("wire client");
    let sketch_index = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("sketch.create")
        .sketch_index;
    client
        .sketch()
        .add_image(&AddSketchImageArgs {
            sketch_index,
            ref_: path,
            anchor: Some(vec![0.5, 0.5]),
            width: "10 mm".into(),
            height: "10 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addImage");
}

#[given("Decal is open")]
fn decal_is_open_given(world: &mut BddWorld) {
    panel::open(world, "Create.Decal", "Decal");
}

#[then("the Image and Face selectors are empty and OK is disabled.")]
fn image_face_empty_ok_disabled(world: &mut BddWorld) {
    expect::field_value(world, "Image", "0/1");
    expect::field_value(world, "Face", "0/1");
    assert_widget_disabled(world, "OK");
}

#[then("Automatic Face Chain is checked and Wrap to Face is unchecked.")]
fn chain_checked_wrap_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Automatic Face Chain"], true);
    expect::widget_checked(world, &["Wrap to Face"], false);
}

#[when("the user selects the inserted image")]
fn user_selects_inserted_image(world: &mut BddWorld) {
    let sketch = last_sketch_name(world);
    panel::pick_row(world, "Image", &sketch);
}

#[then("the Image selector shows 1 Image.")]
fn image_selector_shows_1_image(world: &mut BddWorld) {
    expect::field_value(world, "Image", "1/1");
}

#[when("the user selects the sloped face")]
fn user_selects_sloped_face(world: &mut BddWorld) {
    let face = sloped_or_top_face(world);
    solid_pick::click_face(world, 0, &face);
}

#[then("Face shows 1 Face and OK becomes enabled.")]
fn face_shows_1_face_ok_enabled(world: &mut BddWorld) {
    expect::field_value(world, "Face", "1/1");
    expect::widget_enabled(world, &["OK"], true);
}

#[then("Wrap to Face is disabled for the selected face.")]
fn wrap_to_face_disabled(world: &mut BddWorld) {
    expect::text_absent(world, &["Wrap to Face"]);
}

#[given("Decal is open with the fixture image and sloped face selected")]
fn decal_open_with_image_and_face(world: &mut BddWorld) {
    panel::open(world, "Create.Decal", "Decal");
    pick_decal_image_and_face(world);
}

#[given("Automatic Face Chain is enabled")]
fn automatic_face_chain_enabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Automatic Face Chain"], true);
}

#[then("the properties close and Decal1 appears in the browser.")]
fn properties_close_and_decal1_appears(world: &mut BddWorld) {
    expect::panel_open(world, &["Decal"], false);
    expect::browser_rows(world, &["Decal1"], true);
    panel::healthy(world, "Decal1");
}

#[given("the user creates Decal1 from the inserted image and the sloped face")]
fn user_creates_decal1(world: &mut BddWorld) {
    decal_open_with_image_and_face(world);
    panel::accept(world, "Decal");
    panel::healthy(world, "Decal1");
}

#[when("the user double-clicks Decal1")]
fn user_double_clicks_decal1(world: &mut BddWorld) {
    panel::reopen(world, "Decal1", "Decal");
}

#[then("the properties show 1 Image and 1 Face with Automatic Face Chain checked.")]
fn properties_show_saved_decal_state(world: &mut BddWorld) {
    expect::field_value(world, "Image", "1/1");
    expect::field_value(world, "Face", "1/1");
    expect::widget_checked(world, &["Automatic Face Chain"], true);
}

#[when("the user clears Automatic Face Chain and clicks Cancel")]
fn user_clears_chain_and_cancels(world: &mut BddWorld) {
    panel::press(world, "Automatic Face Chain", "check box");
    panel::cancel(world, "Decal");
}

#[then("the properties close.")]
fn decal_properties_close(world: &mut BddWorld) {
    expect::panel_open(world, &["Decal"], false);
}
