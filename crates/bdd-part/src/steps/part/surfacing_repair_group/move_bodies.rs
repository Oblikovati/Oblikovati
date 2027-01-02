// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Move Bodies panel (`solid-model/move-bodies`, #4305, #4432).

use crate::{
    steps::{
        expect,
        part::{
            panel, patterns_work_group::ops::circular_end_face, preview_view,
            shared::open_part_fixture,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::BodyRangeBoxArgs;

const TITLE: &str = "Move Bodies";
const AXIS: &str = "Direction or Rotation Axis";
const RAY: &str = "MoveAlongRay";
const TURN: &str = "RotateAboutLine";
/// The two bounds of a place that did not change (cm).
const PLACE_TOL_CM: f64 = 1.0e-6; // tol:display

/// The lowest X of the first body (cm).
fn left_side(world: &BddWorld) -> f64 {
    let args = BodyRangeBoxArgs {
        precise: true,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let bounds = client.body().range_box(&args).expect("body.rangeBox");
    bounds.min.expect("the lowest corner")[0]
}

fn assert_moved(world: &BddWorld, distance_cm: f64) {
    let before = world.part.last_place_cm.expect("the place before the move");
    let moved = left_side(world) - before;
    assert!(
        (moved - distance_cm).abs() < PLACE_TOL_CM,
        "move along X: expected {distance_cm} cm, got {moved} cm"
    );
}

#[given(expr = "the native fixture {string} is open in 3D Model")]
fn native_fixture_open_in_3d_model(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[when("Move Bodies is chosen from the expanded Modify panel")]
#[given("Move Bodies is open")]
fn move_bodies_is_open(world: &mut BddWorld) {
    panel::open(world, "Modify.MoveBodies", TITLE);
}

#[then("a dialog displays body selection, offsets and a move list")]
fn dialog_displays_body_offsets_and_move_list(world: &mut BddWorld) {
    expect::field_value(world, "Bodies", "0 (min 1)");
    expect::field_value(world, "Move Type", "FreeDrag");
    expect::text_shown(world, &["FreeDrag", "10 mm, 0 mm, 0 mm", "Add Move"]);
    panel::reveal(world, "X Offset");
    expect::label_shown(world, "X Offset");
    panel::reveal(world, "Y Offset");
    expect::label_shown(world, "Y Offset");
    panel::reveal(world, "Z Offset");
    expect::label_shown(world, "Z Offset");
}

#[then("OK and Apply are disabled before selection.")]
fn ok_and_apply_disabled_before_selection(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Apply"], false);
}

#[when("the cylindrical body is selected")]
fn select_cylindrical_body(world: &mut BddWorld) {
    circular_end_face(world);
    panel::pick_bodies(world, "Bodies", &[0]);
}

#[then("a highlighted preview appears")]
fn highlighted_preview_appears(world: &mut BddWorld) {
    preview_view::shown(world);
}

#[then("OK and Apply become available.")]
fn ok_and_apply_become_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Apply"], true);
}

#[given("the user opens Move Bodies, selects the cylindrical body and enters a 10 mm X offset")]
fn open_select_and_enter_10mm_x(world: &mut BddWorld) {
    world.part.last_place_cm = Some(left_side(world));
    move_bodies_is_open(world);
    select_cylindrical_body(world);
    panel::enter(world, "X Offset", "10 mm");
}

fn click_apply(world: &mut BddWorld) {
    panel::press(world, "Apply", "button");
    expect::browser_rows(world, &["Move1"], true);
}

#[then("the body is displayed in a changed position")]
fn body_displayed_in_changed_position(world: &mut BddWorld) {
    expect::browser_rows(world, &["Move1"], true);
    panel::healthy(world, "Move1");
    assert_moved(world, 1.0);
}

#[then("the dialog remains open with selection reset and Done displayed.")]
fn dialog_remains_open_selection_reset_and_done(world: &mut BddWorld) {
    expect::field_value(world, "Bodies", "0 (min 1)");
    expect::widget_enabled(world, &["Done"], true);
}

#[given(
    "the user opens Move Bodies, selects its body and applies a 10 mm X offset without closing the dialog"
)]
fn open_select_and_apply_10mm_x(world: &mut BddWorld) {
    open_select_and_enter_10mm_x(world);
    click_apply(world);
}

#[then("the Move Bodies dialog closes.")]
fn move_bodies_dialog_closes(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], false);
    assert_moved(world, 1.0);
}

#[given("Move1 has an X Offset of 10 mm")]
fn move1_has_x_offset_10mm(world: &mut BddWorld) {
    move1_open_for_editing(world);
    expect::field_value(world, "X Offset", "10 mm");
    panel::cancel(world, TITLE);
}

#[when("the user reopens it and changes X Offset to 20")]
fn reopen_move1_and_change_x_to_20(world: &mut BddWorld) {
    world.part.last_place_cm = Some(left_side(world));
    move1_open_for_editing(world);
    panel::enter(world, "X Offset", "20");
}

#[then("reopening Move1 shows the original 10 mm offset.")]
fn reopening_move1_shows_original_10mm(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], false);
    assert_moved(world, 0.0);
    move1_open_for_editing(world);
    expect::field_value(world, "X Offset", "10 mm");
}

#[given("Move1 is open for editing")]
#[given("Move1 is open for editing with a selected body")]
fn move1_open_for_editing(world: &mut BddWorld) {
    panel::reopen(world, "Move1", TITLE);
    expect::field_value(world, "Bodies", "1 (min 1)");
}

fn add_entry(world: &mut BddWorld, mode: &str) {
    panel::press(world, "Add Move", "button");
    panel::choose(world, "Move Type", mode);
}

/// Show the fields of an entry of the list.
fn open_entry(world: &mut BddWorld, mode: &str) {
    panel::press(world, mode, "list item");
    expect::field_value(world, "Move Type", mode);
}

#[given("an added entry is set to Move along ray")]
fn added_ray(world: &mut BddWorld) {
    add_entry(world, RAY);
}

#[given("an added move entry is set to Rotate about line")]
fn added_turn(world: &mut BddWorld) {
    add_entry(world, TURN);
}

#[given("an added Move along ray entry has a 10 mm offset and X Axis direction")]
fn added_ray_along_x(world: &mut BddWorld) {
    added_ray(world);
    select_x_axis_direction(world);
    panel::enter(world, "Distance Along Axis", "10 mm");
}

#[given("an added Rotate about line entry has a 90 degree angle and Y Axis")]
fn added_turn_about_y(world: &mut BddWorld) {
    world.part.last_place_cm = Some(left_side(world));
    added_turn(world);
    select_y_axis_rotate(world);
    panel::enter(world, "Rotation Angle", "90 deg");
}

#[when("the user selects X Axis as its direction")]
fn select_x_axis_direction(world: &mut BddWorld) {
    panel::pick_row(world, AXIS, "X Axis");
}

#[then("OK becomes available and an axis direction is displayed")]
fn ok_available_and_axis_direction_displayed(world: &mut BddWorld) {
    expect::field_value(world, AXIS, "1/1");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user reverses the direction")]
#[when("the user reverses the rotation direction")]
fn reverse_direction(world: &mut BddWorld) {
    panel::press(world, "Reverse Direction", "check box");
    expect::widget_checked(world, &["Reverse Direction"], true);
}

#[then("the displayed arrow and preview change direction.")]
#[then("the displayed rotation arrow and preview change")]
fn displayed_arrow_and_preview_change_direction(world: &mut BddWorld) {
    expect::widget_checked(world, &["Reverse Direction"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user selects Y Axis as the rotate axis")]
fn select_y_axis_rotate(world: &mut BddWorld) {
    panel::pick_row(world, AXIS, "Y Axis");
}

#[then("OK becomes available and a rotation preview appears")]
fn ok_available_and_rotation_preview_appears(world: &mut BddWorld) {
    ok_available_and_axis_direction_displayed(world);
    preview_view::shown(world);
}

#[then("the user can cancel the edit.")]
fn user_can_cancel_the_edit(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
}

#[when("the user clicks OK and reopens Move1")]
fn click_ok_and_reopen_move1(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    move1_open_for_editing(world);
}

#[then("the ray entry displays 10 mm and the selected X Axis.")]
fn ray_entry_displays_10mm_and_x_axis(world: &mut BddWorld) {
    open_entry(world, RAY);
    panel::reveal(world, "Distance Along Axis");
    expect::field_value(world, "Distance Along Axis", "10 mm");
    panel::reveal(world, AXIS);
    expect::field_value(world, AXIS, "1/1");
}

#[then("the cylindrical body appears in a changed position")]
fn cylindrical_body_appears_in_changed_position(world: &mut BddWorld) {
    panel::healthy(world, "Move1");
    let before = world.part.last_place_cm.expect("the place before the move");
    assert!(
        (left_side(world) - before).abs() > PLACE_TOL_CM,
        "the body did not move"
    );
}

#[then("reopening Move1 displays the rotation entry, 90 degrees and Y Axis.")]
fn reopening_move1_displays_rotation_90deg_y_axis(world: &mut BddWorld) {
    move1_open_for_editing(world);
    open_entry(world, TURN);
    panel::reveal(world, AXIS);
    expect::field_value(world, AXIS, "1/1");
    panel::reveal(world, "Rotation Angle");
    expect::field_value(world, "Rotation Angle", "90 deg");
}
