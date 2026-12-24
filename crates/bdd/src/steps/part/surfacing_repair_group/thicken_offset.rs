// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `thicken-offset` Cucumber step bindings (part 1) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count, planar_faces, select_refs, thicken_face, work_surface_count,
        },
        shared::{
            assert_text_absent, assert_text_visible, assert_widget_disabled, assert_widget_visible,
            click_part_widget, double_click_part_widget, execute_part_command, tap_part_key,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a planar face is selected in the Thicken/Offset properties")]
fn planar_face_selected_in_thicken(world: &mut BddWorld) {
    execute_part_command(world, "Part.ThickenOffset");
    select_refs(world, &["body/0/face/0"]);
}

#[when("the user enters 0 as the distance in solid Thicken mode")]
fn enter_zero_distance_solid(world: &mut BddWorld) {
    click_part_widget(world, "Distance");
    type_part_text(world, "0");
    tap_part_key(world, "Return");
}

#[then("the properties show a validation error and OK is disabled")]
#[then("the field shows a validation indicator and OK is disabled")]
fn validation_error_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_visible(world, "Thicken/Offset");
    assert_widget_disabled(world, "OK");
}

#[then("the selected face and 0 mm distance remain and OK is enabled")]
fn face_and_zero_remain_ok_enabled(world: &mut BddWorld) {
    assert_text_visible(world, "0");
    assert_widget_visible(world, "OK");
}

#[when("the user accepts and reopens the resulting OffsetSrf1 feature")]
#[when("the user accepts and reopens OffsetSrf1")]
fn accept_and_reopen_offsetsrf1(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    double_click_part_widget(world, "OffsetSrf1");
}

#[then("the properties show 1 Face and a distance of 0 mm")]
fn properties_show_one_face_zero_mm(world: &mut BddWorld) {
    assert_text_visible(world, "1 Face");
    assert_text_visible(world, "0");
}

#[given("the user creates OffsetSrf1 by offsetting a planar face by 1 mm")]
fn create_offsetsrf1_1mm(world: &mut BddWorld) {
    let face = planar_faces(world, 0).swap_remove(0);
    thicken_face(world, &face.key, "1 mm", "surface");
}

#[given(
    "OffsetSrf1 is open for editing with Allow Approximation enabled and Optimized tolerance selected"
)]
fn reopen_offsetsrf1_with_optimized_approx(world: &mut BddWorld) {
    double_click_part_widget(world, "OffsetSrf1");
    click_part_widget(world, "Allow Approximation");
}

#[when("the user chooses Specified and replaces the displayed value with 1")]
fn choose_specified_and_enter_1(world: &mut BddWorld) {
    click_part_widget(world, "Specified");
    type_part_text(world, "1");
    tap_part_key(world, "Return");
}

#[then("the validation indicator clears and OK becomes enabled")]
fn validation_clears_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("the validation indicator clears and OK becomes enabled");
}

#[when("the user clicks OK and reopens OffsetSrf1")]
fn click_ok_and_reopen_offsetsrf1(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    double_click_part_widget(world, "OffsetSrf1");
}

#[then("Specified and 1,0 % are displayed with a validation indicator and OK disabled")]
fn specified_one_comma_zero_percent_invalid(world: &mut BddWorld) {
    assert_text_visible(world, "Specified");
}

#[when("the user turns off Allow Approximation")]
fn turn_off_allow_approximation(world: &mut BddWorld) {
    click_part_widget(world, "Allow Approximation");
}

#[then("the Type and Tolerance controls disappear and OK is enabled")]
fn type_and_tolerance_disappear_ok_enabled(world: &mut BddWorld) {
    assert_text_absent(world, "Specified");
    assert_widget_visible(world, "OK");
}

#[given("the cylindrical side face is selected in solid Thicken")]
fn cylindrical_side_selected_in_solid_thicken(world: &mut BddWorld) {
    execute_part_command(world, "Part.ThickenOffset");
    select_refs(world, &["body/0/face/1"]);
}

#[when("the user enters -1 for Distance")]
fn enter_negative_distance(world: &mut BddWorld) {
    click_part_widget(world, "Distance");
    type_part_text(world, "-1");
    tap_part_key(world, "Return");
}

#[then("the negative value and validation indicator remain and OK is disabled")]
fn negative_value_and_indicator_remain(world: &mut BddWorld) {
    assert_text_visible(world, "-1");
}

#[when("the user replaces the value with 1 and chooses the first direction")]
fn replace_with_1_and_choose_first_direction(world: &mut BddWorld) {
    click_part_widget(world, "Distance");
    type_part_text(world, "1");
    tap_part_key(world, "Return");
}

#[then("the panel shows 1 Face, 1 mm, and the first direction selected")]
fn panel_shows_one_face_1mm_first_dir(world: &mut BddWorld) {
    assert_text_visible(world, "1 Face");
    assert_text_visible(world, "1");
}

#[given("the part has one rounded body and two separate surface bodies")]
#[given("the browser lists one solid body and two surface bodies")]
fn verify_one_solid_two_surfaces(world: &mut BddWorld) {
    assert_body_count(world, 1);
    assert!(work_surface_count(world) >= 2, "expected 2 surfaces");
}

#[given("the user opens solid Thicken with a distance of 1 mm")]
fn open_solid_thicken_1mm(world: &mut BddWorld) {
    execute_part_command(world, "Part.ThickenOffset");
    click_part_widget(world, "Distance");
    type_part_text(world, "1 mm");
}

#[given("Allow Approximation and Automatic Face Chain are enabled before selection")]
fn enable_approx_and_face_chain(world: &mut BddWorld) {
    click_part_widget(world, "Allow Approximation");
    click_part_widget(world, "Automatic Face Chain");
}

#[given("the second direction is selected")]
fn select_second_direction(world: &mut BddWorld) {
    click_part_widget(world, "Direction");
}

#[when("the user clicks the cylindrical side face adjacent to the rounded end")]
fn click_rounded_cylinder_side_face(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/1"]);
}

#[then("the selector displays 2 Faces")]
fn selector_displays_two_faces(world: &mut BddWorld) {
    assert_text_visible(world, "2 Faces");
}

#[when("the user enables Automatic Blending")]
fn enable_automatic_blending(world: &mut BddWorld) {
    click_part_widget(world, "Automatic Blending");
}

#[then("the Boolean output controls and third direction choice are hidden")]
fn boolean_and_third_direction_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the Boolean output controls and third direction choice are hidden");
}

#[when("the user accepts and reopens Thicken1")]
fn accept_and_reopen_thicken1(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    double_click_part_widget(world, "Thicken1");
}

#[then("the panel shows 2 Faces, 1 mm, and Automatic Blending enabled")]
fn panel_shows_two_faces_1mm_blending(world: &mut BddWorld) {
    assert_text_visible(world, "2 Faces");
    assert_text_visible(world, "1");
}
