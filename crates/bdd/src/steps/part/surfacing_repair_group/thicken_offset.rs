// SPDX-License-Identifier: GPL-2.0-only
//! Steps that check the fields of the Thicken / Offset panel (`solid-model/thicken-offset`, #4305,
//! #4432).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{
                assert_solids, face_keys, planar_faces, work_surface_count,
            },
            shared::replace_part_field_text,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

pub(super) const TITLE: &str = "Thicken / Offset";

pub(super) fn open_thicken(world: &mut BddWorld) {
    panel::open(world, "Modify.ThickenOffset", TITLE);
}

/// Open the panel for the top face of the first body, with a distance and an output.
pub(super) fn thicken_top(world: &mut BddWorld, distance: &str, output: &str) {
    open_thicken(world);
    let top = panel::top_face(world);
    panel::pick_faces(world, "Faces", &[top]);
    panel::enter(world, "Distance", distance);
    let anchor = if output == "Surface" {
        "New Solid"
    } else {
        output
    };
    panel::reveal(world, anchor);
    panel::press(world, output, "radio button");
}

pub(super) fn assert_one_face(world: &mut BddWorld, distance: &str) {
    panel::reveal(world, "Faces");
    expect::field_value(world, "Faces", "1 (min 1)");
    panel::reveal(world, "Distance");
    expect::field_value(world, "Distance", distance);
}

fn select_side_face(world: &mut BddWorld) {
    let flat: Vec<String> = planar_faces(world, 0).into_iter().map(|f| f.key).collect();
    let side = face_keys(world, 0)
        .into_iter()
        .find(|key| !flat.contains(key));
    panel::press(world, "Faces", "button");
    solid_pick::click_face(world, 0, &side.expect("a curved face"));
}

/// Type a value that the panel does not accept: the field keeps it.
fn type_distance(world: &mut BddWorld, value: &str) {
    replace_part_field_text(world, "Distance", value);
    expect::field_value(world, "Distance", value);
}

#[given("a planar face is selected in the Thicken/Offset properties")]
fn planar_face_selected_in_thicken(world: &mut BddWorld) {
    open_thicken(world);
    let top = panel::top_face(world);
    panel::pick_faces(world, "Faces", &[top]);
}

#[when("the user enters 0 as the distance in solid Thicken mode")]
fn enter_zero_distance_solid(world: &mut BddWorld) {
    panel::reveal(world, "Join");
    expect::widget_checked(world, &["Join"], true);
    panel::reveal(world, "Distance");
    type_distance(world, "0 mm");
}

#[then("the properties show a validation error and OK is disabled")]
#[then("the field shows a validation indicator and OK is disabled")]
fn validation_error_and_ok_disabled(world: &mut BddWorld) {
    // The panel writes the wrong field and its value below the fields.
    expect::text_shown(world, &["got", "expected"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[then("the selected face and 0 mm distance remain and OK is enabled")]
fn face_and_zero_remain_ok_enabled(world: &mut BddWorld) {
    assert_one_face(world, "0 mm");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user accepts and reopens the resulting OffsetSrf1 feature")]
#[when("the user accepts and reopens OffsetSrf1")]
fn accept_and_reopen_offsetsrf1(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::healthy(world, "OffsetSrf1");
    panel::reopen(world, "OffsetSrf1", TITLE);
}

#[then("the properties show 1 Face and a distance of 0 mm")]
fn properties_show_one_face_zero_mm(world: &mut BddWorld) {
    assert_one_face(world, "0 mm");
}

#[given("the user creates OffsetSrf1 by offsetting a planar face by 1 mm")]
fn create_offsetsrf1_1mm(world: &mut BddWorld) {
    thicken_top(world, "1 mm", "Surface");
    panel::accept(world, TITLE);
    panel::healthy(world, "OffsetSrf1");
}

#[given(
    "OffsetSrf1 is open for editing with Allow Approximation enabled and Optimized tolerance selected"
)]
fn reopen_offsetsrf1_with_optimized_approx(world: &mut BddWorld) {
    panel::reopen(world, "OffsetSrf1", TITLE);
    panel::reveal(world, "Allow Approximation");
    panel::press(world, "Allow Approximation", "check box");
    panel::reveal(world, "Tolerance");
    expect::field_value(world, "Tolerance", "Optimized");
}

#[when("the user chooses Specified and replaces the displayed value with 1")]
fn choose_specified_and_enter_1(world: &mut BddWorld) {
    panel::reveal(world, "Tolerance");
    panel::choose(world, "Tolerance", "Specified");
    panel::reveal(world, "Tolerance %");
    panel::enter(world, "Tolerance %", "1");
}

#[then("the validation indicator clears and OK becomes enabled")]
fn validation_clears_and_ok_enabled(world: &mut BddWorld) {
    expect::text_absent(world, &["expected"]);
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user clicks OK and reopens OffsetSrf1")]
fn click_ok_and_reopen_offsetsrf1(world: &mut BddWorld) {
    accept_and_reopen_offsetsrf1(world);
}

#[then("Specified and 1,0 % are displayed with a validation indicator and OK disabled")]
fn specified_one_comma_zero_percent_invalid(world: &mut BddWorld) {
    panel::reveal(world, "Tolerance %");
    expect::text_shown(world, &["Specified", "1,0 %"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user turns off Allow Approximation")]
fn turn_off_allow_approximation(world: &mut BddWorld) {
    panel::reveal(world, "Allow Approximation");
    panel::press(world, "Allow Approximation", "check box");
}

#[then("the Type and Tolerance controls disappear and OK is enabled")]
fn type_and_tolerance_disappear_ok_enabled(world: &mut BddWorld) {
    expect::text_absent(world, &["Type", "Tolerance"]);
    expect::widget_enabled(world, &["OK"], true);
}

#[given("the cylindrical side face is selected in solid Thicken")]
fn cylindrical_side_selected_in_solid_thicken(world: &mut BddWorld) {
    open_thicken(world);
    select_side_face(world);
    expect::field_value(world, "Faces", "1 (min 1)");
}

#[when("the user enters -1 for Distance")]
fn enter_negative_distance(world: &mut BddWorld) {
    type_distance(world, "-1 mm");
}

#[then("the negative value and validation indicator remain and OK is disabled")]
fn negative_value_and_indicator_remain(world: &mut BddWorld) {
    expect::field_value(world, "Distance", "-1 mm");
    validation_error_and_ok_disabled(world);
}

#[when("the user replaces the value with 1 and chooses the first direction")]
fn replace_with_1_and_choose_first_direction(world: &mut BddWorld) {
    panel::enter(world, "Distance", "1 mm");
    panel::press(world, "Positive", "radio button");
}

#[then("the panel shows 1 Face, 1 mm, and the first direction selected")]
fn panel_shows_one_face_1mm_first_dir(world: &mut BddWorld) {
    assert_one_face(world, "1 mm");
    expect::radio_chosen(world, "Positive");
    panel::reveal(world, "New Solid");
    expect::radio_chosen(world, "Surface");
}

#[given("the part has one rounded body and two separate surface bodies")]
#[given("the browser lists one solid body and two surface bodies")]
fn verify_one_solid_two_surfaces(world: &mut BddWorld) {
    assert_solids(world, 1);
    assert_eq!(work_surface_count(world), 2, "surface bodies");
}

#[given("the user opens solid Thicken with a distance of 1 mm")]
fn open_solid_thicken_1mm(world: &mut BddWorld) {
    open_thicken(world);
    panel::enter(world, "Distance", "1 mm");
}

#[given("Allow Approximation and Automatic Face Chain are enabled before selection")]
fn enable_approx_and_face_chain(world: &mut BddWorld) {
    panel::reveal(world, "Allow Approximation");
    panel::press(world, "Allow Approximation", "check box");
    panel::reveal(world, "Automatic Face Chain");
    panel::press(world, "Automatic Face Chain", "check box");
}

#[given("the second direction is selected")]
fn select_second_direction(world: &mut BddWorld) {
    panel::press(world, "Negative", "radio button");
}

#[when("the user clicks the cylindrical side face adjacent to the rounded end")]
fn click_rounded_cylinder_side_face(world: &mut BddWorld) {
    select_side_face(world);
}

#[then("the selector displays 2 Faces")]
fn selector_displays_two_faces(world: &mut BddWorld) {
    expect::field_value(world, "Faces", "2 (min 1)");
}

#[when("the user enables Automatic Blending")]
fn enable_automatic_blending(world: &mut BddWorld) {
    panel::press(world, "Automatic Blending", "check box");
}

#[then("the Boolean output controls and third direction choice are hidden")]
fn boolean_and_third_direction_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Join", "Cut", "Intersect", "Symmetric"]);
}

#[when("the user accepts and reopens Thicken1")]
fn accept_and_reopen_thicken1(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::reopen(world, "Thicken1", TITLE);
}

#[then("the panel shows 2 Faces, 1 mm, and Automatic Blending enabled")]
fn panel_shows_two_faces_1mm_blending(world: &mut BddWorld) {
    expect::field_value(world, "Faces", "2 (min 1)");
    expect::field_value(world, "Distance", "1 mm");
    expect::widget_checked(world, &["Automatic Blending"], true);
}
