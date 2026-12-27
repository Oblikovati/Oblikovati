// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `emboss` (emboss) Cucumber steps (#4305).

use crate::{
    mm_point,
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{
                add_work_plane, body_volume_cm3, planar_faces, top_planar_face,
            },
            preview_view,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs, CreateWorkPlaneArgs};
use std::f64::consts::PI;

const COMMAND: &str = "Create.Emboss";
const TITLE: &str = "Emboss";
const FEATURE: &str = "Emboss1";
/// The circle has a radius of 5 mm, and the depth is 1 mm (cm³).
const DISC_CM3: f64 = PI * 0.5 * 0.5 * 0.1;
const RAISED: &str = "EmbossFromFace";
const RECESS: &str = "EngraveFromFace";
const FROM_PLANE: &str = "FromPlane";

/// Open Emboss and click the second sketch of the part in the browser.
fn open_on_circle(world: &mut BddWorld) {
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
    panel::open(world, COMMAND, TITLE);
    panel::pick_row(world, "Profile", "Sketch2");
    expect::field_value(world, "Profile", "1/1");
}

fn accept(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::healthy(world, FEATURE);
}

/// The volume of the body is the one before the first emboss, and `change_cm3` more.
fn changed_by(world: &BddWorld, change_cm3: f64) {
    let before = world.part.last_volume_cm3;
    let before = before.expect("the volume before the emboss");
    panel::volume_near(world, before + change_cm3);
}

fn reopen(world: &mut BddWorld) {
    panel::reopen(world, FEATURE, TITLE);
}

#[given("the available second sketch contains one open line")]
fn available_sketch_has_open_line(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::browser_rows(world, &["Sketch2"], true);
}

#[when("Emboss is started")]
fn emboss_is_started(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
}

#[then("Sketch Doctor identifies an open loop in the profile")]
fn sketch_doctor_identifies_open_loop(_world: &mut BddWorld) {
    expect::not_implemented("Sketch Doctor identifies an open loop in the profile");
}

#[then("Cancel is selected to return to the model")]
fn cancel_sketch_doctor_returns_to_model(_world: &mut BddWorld) {
    expect::not_implemented("Cancel is selected to return to the model");
}

#[given("the circular sketch lies on the top planar face of the solid body")]
fn circular_sketch_on_planar_face(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::browser_rows(world, &["Sketch2"], true);
}

#[given("the user creates Emboss1 using the first operation on the circle at 1 mm depth")]
#[when("Emboss is started and the first operation is accepted at depth 1 mm")]
fn start_emboss_accept_first_op_1mm(world: &mut BddWorld) {
    open_on_circle(world);
    expect::field_value(world, "Mode", RAISED);
    panel::enter(world, "Depth", "1 mm");
    accept(world);
}

#[then("a raised circular feature appears on the face")]
fn raised_circular_feature_appears(world: &mut BddWorld) {
    changed_by(world, DISC_CM3);
    // The highest face is the end of the disc, thus its only border is a circle.
    assert_eq!(top_planar_face(world, 0).loop_edges, [1]);
}

#[then("Emboss1 appears in the model browser")]
fn emboss1_appears_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[FEATURE], true);
}

#[when("Emboss1 is double-clicked and the second operation is chosen at depth 1 mm")]
fn double_click_emboss1_choose_second_op(world: &mut BddWorld) {
    reopen(world);
    panel::choose(world, "Mode", RECESS);
    panel::enter(world, "Depth", "1 mm");
}

#[then("the face displays a circular recess")]
fn face_displays_circular_recess(world: &mut BddWorld) {
    changed_by(world, -DISC_CM3);
}

#[given(
    "the user edits Emboss1 to the second operation at 1 mm depth and accepts the circular recess"
)]
fn edit_to_an_accepted_recess(world: &mut BddWorld) {
    double_click_emboss1_choose_second_op(world);
    accept(world);
    face_displays_circular_recess(world);
}

#[given("the user opens Emboss and selects the circular profile")]
fn circular_profile_selected_in_emboss(world: &mut BddWorld) {
    open_on_circle(world);
}

#[when("I choose the third operation")]
fn choose_third_operation(world: &mut BddWorld) {
    panel::choose(world, "Mode", FROM_PLANE);
}

#[then("the dialog shows a Taper field initially displaying 0,0")]
fn dialog_shows_taper_0_0(world: &mut BddWorld) {
    expect::field_value(world, "Taper", "0 deg");
}

#[when("I return to the first operation and reverse direction")]
fn return_to_first_op_and_reverse(world: &mut BddWorld) {
    panel::choose(world, "Mode", RAISED);
    preview_view::shown_on_a_side(world);
    panel::press(world, "Flip Direction", "check box");
}

/// The preview is the mark of the direction: a disc that goes into the solid adds nothing.
#[then("the direction marker reverses on the selected profile")]
fn direction_marker_reverses(world: &mut BddWorld) {
    expect::widget_checked(world, &["Flip Direction"], true);
    preview_view::absent(world);
}

/// The API makes the input sketch, as a script of the user can do it.
#[given(
    "the user creates a top-face sketch with a 5 mm radius circle centered at (20, 15, 20) mm and finishes the sketch"
)]
fn create_circle_on_the_top_face(world: &mut BddWorld) {
    let height = top_planar_face(world, 0).offset.abs();
    let plane = CreateWorkPlaneArgs {
        kind: "fixed-frame".into(),
        origin: Some(vec![0.0, 0.0, height]),
        x_axis: Some(vec![1.0, 0.0, 0.0]),
        y_axis: Some(vec![0.0, 1.0, 0.0]),
        ..Default::default()
    };
    let top = CreateSketchArgs {
        work_plane_index: Some(Box::new(add_work_plane(world, &plane))),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let sketch = client.sketch().create(&top).expect("sketch.create");
    let circle = AddSketchEntityArgs {
        sketch_index: sketch.sketch_index,
        kind: "circle".into(),
        points: Some(vec![mm_point([20.0, 15.0])]),
        radius: "5 mm".into(),
        ..Default::default()
    };
    client
        .sketch()
        .add_entity(&circle)
        .expect("sketch.addEntity");
}

#[when("I edit it to use the third operation at zero taper and accept")]
fn edit_to_third_op_zero_taper_and_accept(world: &mut BddWorld) {
    reopen(world);
    panel::choose(world, "Mode", FROM_PLANE);
    expect::field_value(world, "Taper", "0 deg");
    panel::press(world, "OK", "button");
}

#[then("the MCAD Software reports \"Edit Emboss Feature Failed\"")]
fn reports_edit_emboss_feature_failed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
    expect::text_shown(world, &["Edit Emboss Feature Failed"]);
}

/// A refused feature keeps its panel open with the reason, thus the edit goes on in it.
#[when("the user chooses Edit in the failure dialog")]
fn go_on_with_the_edit(world: &mut BddWorld) {
    panel::choose(world, "Mode", RECESS);
}

#[then("the Emboss settings return")]
fn emboss_settings_return(world: &mut BddWorld) {
    expect::field_value(world, "Profile", "1/1");
    expect::field_value(world, "Depth", "1 mm");
    expect::widget_enabled(world, &["OK"], true);
}

#[given("Emboss1 is open for editing with its circular profile")]
fn emboss1_open_for_editing(world: &mut BddWorld) {
    reopen(world);
    expect::field_value(world, "Profile", "1/1");
}

#[when("I select the raised operation and enable Wrap to Face")]
fn select_raised_and_enable_wrap(world: &mut BddWorld) {
    panel::choose(world, "Mode", RAISED);
    panel::press(world, "Wrap to Face", "check box");
}

#[then("a Face selector appears and OK is unavailable until a face is selected")]
fn face_selector_appears_ok_disabled(world: &mut BddWorld) {
    expect::field_value(world, "Face", "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("I select the planar face and accept at 1 mm depth")]
fn select_planar_face_and_accept_1mm(world: &mut BddWorld) {
    // The highest face is the end of the disc; the disc makes a hole in the face below it.
    let faces = planar_faces(world, 0);
    let below = faces.iter().find(|face| face.loop_edges.len() == 2);
    let key = below.expect("the face around the disc").key.clone();
    panel::pick_faces(world, "Face", &[key]);
    panel::enter(world, "Depth", "1 mm");
    accept(world);
}

#[given(
    "the user edits Emboss1, enables Wrap to Face, selects the top planar face and accepts at 1 mm depth"
)]
fn edit_to_a_wrapped_emboss(world: &mut BddWorld) {
    reopen(world);
    select_raised_and_enable_wrap(world);
    select_planar_face_and_accept_1mm(world);
}

#[given("Emboss1 is reopened with the raised, wrapped definition")]
fn emboss1_open_raised_wrapped(world: &mut BddWorld) {
    reopen(world);
    expect::field_value(world, "Mode", RAISED);
    expect::widget_checked(world, &["Wrap to Face"], true);
    expect::field_value(world, "Face", "1/1");
}

#[when("I replace its depth with zero and click OK")]
fn replace_depth_zero_and_click_ok(world: &mut BddWorld) {
    panel::enter(world, "Depth", "0 mm");
    panel::press(world, "OK", "button");
}

#[then("the MCAD Software reports that the expression is out of the expected range")]
fn reports_expression_out_of_range(world: &mut BddWorld) {
    expect::text_shown(world, &["\"depth\" got", "expected"]);
}

#[when("I dismiss the warning, replace zero with 1 and click Cancel")]
fn dismiss_warning_replace_1_and_cancel(world: &mut BddWorld) {
    panel::enter(world, "Depth", "1 mm");
    expect::widget_enabled(world, &["OK"], true);
    panel::cancel(world, TITLE);
}

#[then("the Emboss edit dialog closes")]
fn emboss_edit_dialog_closes(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    panel::healthy(world, FEATURE);
}
