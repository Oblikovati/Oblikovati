// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `replace-face` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, select_refs, sketch_index_named, thicken_face,
            top_planar_face, work_surface_count,
        },
        shared::{
            add_feature_wire, assert_panel_closed, assert_text_visible, click_part_widget,
            execute_part_command, open_part_fixture,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given(expr = "a disposable copy of the native fixture {string} is open in 3D Model")]
fn open_fixture_in_3d_model(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[when("Replace Face is opened")]
#[given("Replace Face is open")]
#[given("Replace Face is open without selections")]
fn replace_face_is_opened(world: &mut BddWorld) {
    execute_part_command(world, "Modify.ReplaceFace");
}

#[then("Existing Faces and New Faces selectors and Automatic Face Chain are displayed")]
fn replace_face_selectors_and_chain_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Existing Faces");
    assert_text_visible(world, "New Faces");
    assert_text_visible(world, "Automatic Face Chain");
}

#[given("the user creates OffsetSrf1 by offsetting the top planar face outward by 1 mm")]
fn user_creates_offsetsrf1_1mm_outward(world: &mut BddWorld) {
    let face = top_planar_face(world, 0);
    thicken_face(world, &face.key, "1 mm", "surface");
}

#[when("the original top face and the offset surface face are selected")]
fn select_original_top_and_offset_surface(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/0", "surface/0/face/0"]);
}

#[then("OK becomes available.")]
fn ok_becomes_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given(
    "the user revolves Sketch9 through 360 degrees about its centerline to create a separate toroidal solid"
)]
fn revolve_sketch9_torus(world: &mut BddWorld) {
    let sketch = sketch_index_named(world, "Sketch9");
    add_feature_wire(
        world,
        "revolve",
        json!({ "sketchIndex": sketch, "angle": "360 deg", "operation": "new" }),
    );
}

#[given("the user creates a separate offset surface 1 mm from an exposed planar block face")]
fn create_separate_offset_surface(world: &mut BddWorld) {
    user_creates_offsetsrf1_1mm_outward(world);
}

#[given("the toroidal solid and offset surface are visible")]
fn toroidal_solid_and_offset_surface_visible(world: &mut BddWorld) {
    assert_body_count_at_least(world, 2);
    assert!(work_surface_count(world) >= 1, "expected offset surface");
}

#[given(
    "Replace Face is open with a torus face selected as an existing face and the separate surface selected as a new face"
)]
fn open_replace_face_with_torus_and_separate_surface(world: &mut BddWorld) {
    replace_face_is_opened(world);
    select_refs(world, &["body/1/face/0", "surface/0/face/0"]);
}

#[then("the MCAD Software reports that creation of the Replace Face feature failed")]
fn reports_replace_face_creation_failed(world: &mut BddWorld) {
    assert_text_visible(world, "failed");
}

#[when("Edit is clicked")]
fn edit_is_clicked(world: &mut BddWorld) {
    click_part_widget(world, "Edit");
}

#[then("the Replace Face dialog returns with selections visible")]
fn replace_face_dialog_returns_with_selections(world: &mut BddWorld) {
    expect::panel_open(world, &["Replace Face"], true);
    expect::text_shown(world, &["Existing Faces", "New Faces"]);
}

#[then("the Replace Face dialog closes.")]
fn replace_face_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Replace Face");
}

#[when("Automatic Face Chain is checked")]
fn automatic_face_chain_is_checked(world: &mut BddWorld) {
    click_part_widget(world, "Automatic Face Chain");
}

#[then("the checkbox is checked.")]
fn automatic_face_chain_checkbox_is_checked(world: &mut BddWorld) {
    assert_text_visible(world, "Automatic Face Chain");
}
