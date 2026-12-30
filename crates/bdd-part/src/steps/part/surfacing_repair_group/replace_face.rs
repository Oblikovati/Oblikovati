// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `replace-face` Cucumber step bindings (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{
            assert_body_count_at_least, body_count, face_keys, sketch_index_named, thicken_face,
            top_planar_face, work_surface_count,
        },
        shared::{add_feature_wire, assert_panel_closed, open_part_fixture},
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{Point, Vector};
use oblikovati_api::wire::{BodyRangeBoxArgs, SetCameraArgs};
use serde_json::json;

fn look_under_offset(world: &BddWorld, body: usize) {
    let client = world.client().expect("wire client");
    let args = BodyRangeBoxArgs {
        body_index: body as i64,
        precise: true,
        ..Default::default()
    };
    let bounds = client.body().range_box(&args).expect("body.rangeBox");
    let (min, max) = (bounds.min.expect("min"), bounds.max.expect("max"));
    let cx = (min[0] + max[0]) / 2.0;
    let cy = (min[1] + max[1]) / 2.0;
    let span = (max[0] - min[0]).max(max[1] - min[1]).max(1.0);
    let cam = SetCameraArgs {
        eye: Point {
            x: cx,
            y: min[1] - span * 1.6,
            z: max[2] + 0.04,
        },
        target: Point {
            x: cx,
            y: cy,
            z: max[2],
        },
        up: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    client.view().set_camera(&cam).expect("view.setCamera");
}

#[given(expr = "a disposable copy of the native fixture {string} is open in 3D Model")]
fn open_fixture_in_3d_model(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[when("Replace Face is opened")]
#[given("Replace Face is open")]
#[given("Replace Face is open without selections")]
fn replace_face_is_opened(world: &mut BddWorld) {
    panel::open(world, "Modify.ReplaceFace", "Replace Face");
}

#[then("Existing Faces and New Faces selectors and Automatic Face Chain are displayed")]
fn replace_face_selectors_and_chain_displayed(world: &mut BddWorld) {
    expect::field_value(world, "Existing Faces", "0 (min 1)");
    expect::field_value(world, "New Faces", "0 (min 1)");
    expect::widget_checked(world, &["Automatic Face Chain"], true);
}

#[given("the user creates OffsetSrf1 by offsetting the top planar face outward by 1 mm")]
fn user_creates_offsetsrf1_1mm_outward(world: &mut BddWorld) {
    let face = top_planar_face(world, 0);
    thicken_face(world, &face.key, "1 mm", "surface");
}

#[when("the original top face and the offset surface face are selected")]
fn select_original_top_and_offset_surface(world: &mut BddWorld) {
    let top = top_planar_face(world, 0);
    look_under_offset(world, 0);
    solid_pick::click_face(world, 0, &top.key);
    expect::field_value(world, "Existing Faces", "1");
    let replacement = face_keys(world, 1)
        .into_iter()
        .next()
        .expect("offset surface face");
    panel::press(world, "New Faces", "button");
    solid_pick::click_face(world, 1, &replacement);
    expect::field_value(world, "New Faces", "1");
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

fn frame_body(world: &BddWorld, body: usize) {
    let client = world.client().expect("wire client");
    let args = BodyRangeBoxArgs {
        body_index: body as i64,
        precise: true,
        ..Default::default()
    };
    let bounds = client.body().range_box(&args).expect("body.rangeBox");
    let (min, max) = (bounds.min.expect("min"), bounds.max.expect("max"));
    let cx = (min[0] + max[0]) / 2.0;
    let cy = (min[1] + max[1]) / 2.0;
    let cz = (min[2] + max[2]) / 2.0;
    let span = (max[0] - min[0])
        .max(max[1] - min[1])
        .max(max[2] - min[2])
        .max(1.0);
    let cam = SetCameraArgs {
        eye: Point {
            x: cx + span * 1.5,
            y: cy - span * 2.0,
            z: cz + span * 1.5,
        },
        target: Point {
            x: cx,
            y: cy,
            z: cz,
        },
        up: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    client.view().set_camera(&cam).expect("view.setCamera");
}

#[given(
    "Replace Face is open with a torus face selected as an existing face and the separate surface selected as a new face"
)]
fn open_replace_face_with_torus_and_separate_surface(world: &mut BddWorld) {
    replace_face_is_opened(world);
    let total = body_count(world);
    assert!(total >= 2, "expected torus and offset surface bodies");
    let torus_body = total - 2;
    let surf_body = total - 1;
    let torus_face = face_keys(world, torus_body)
        .into_iter()
        .next()
        .expect("torus face");
    frame_body(world, torus_body);
    solid_pick::click_face(world, torus_body, &torus_face);
    expect::field_value(world, "Existing Faces", "1 (min 1)");
    let surf_face = face_keys(world, surf_body)
        .into_iter()
        .next()
        .expect("offset surface face");
    frame_body(world, surf_body);
    panel::press(world, "New Faces", "button");
    solid_pick::click_face(world, surf_body, &surf_face);
    expect::field_value(world, "New Faces", "1 (min 1)");
}

#[then("the MCAD Software reports that creation of the Replace Face feature failed")]
fn reports_replace_face_creation_failed(world: &mut BddWorld) {
    panel::refused(world, "Replace Face");
    expect::text_shown(world, &["Create Replace Face feature failed"]);
}

#[when("Edit is clicked")]
fn edit_is_clicked(world: &mut BddWorld) {
    panel::press(world, "Edit", "button");
}

#[then("the Replace Face dialog returns with selections visible")]
fn replace_face_dialog_returns_with_selections(world: &mut BddWorld) {
    expect::panel_open(world, &["Replace Face"], true);
    expect::field_value(world, "Existing Faces", "1 (min 1)");
    expect::field_value(world, "New Faces", "1 (min 1)");
}

#[then("the Replace Face dialog closes.")]
fn replace_face_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Replace Face");
}

#[when("Automatic Face Chain is checked")]
fn automatic_face_chain_is_checked(world: &mut BddWorld) {
    let chain = "Automatic Face Chain";
    // The panel opens with the chain on, thus the user must remove the check first.
    panel::press(world, chain, "check box");
    expect::widget_checked(world, &[chain], false);
    panel::press(world, chain, "check box");
}

#[then("the checkbox is checked.")]
fn automatic_face_chain_checkbox_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Automatic Face Chain"], true);
}
