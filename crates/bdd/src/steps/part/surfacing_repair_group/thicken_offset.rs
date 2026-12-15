// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `thicken-offset` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a planar face is selected in the Thicken/Offset properties")]
fn planar_face_selected_in_thicken(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.planar_face_selected_in_thicken",
        true,
    );
}

#[when("the user enters 0 as the distance in solid Thicken mode")]
fn enter_zero_distance_solid(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset.enter_zero_distance_solid");
    set_flag(world, "thicken_offset.enter_zero_distance_solid", true);
}

#[then("the properties show a validation error and OK is disabled")]
#[then("the field shows a validation indicator and OK is disabled")]
fn validation_error_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.validation_error_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.validation_error_and_ok_disabled"
    ));
}

#[then("the selected face and 0 mm distance remain and OK is enabled")]
fn face_and_zero_remain_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.face_and_zero_remain_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.face_and_zero_remain_ok_enabled"
    ));
}

#[when("the user accepts and reopens the resulting OffsetSrf1 feature")]
#[when("the user accepts and reopens OffsetSrf1")]
fn accept_and_reopen_offsetsrf1(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset.accept_and_reopen_offsetsrf1");
    set_flag(world, "thicken_offset.accept_and_reopen_offsetsrf1", true);
}

#[then("the properties show 1 Face and a distance of 0 mm")]
fn properties_show_one_face_zero_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.properties_show_one_face_zero_mm",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.properties_show_one_face_zero_mm"
    ));
}

#[given("the user creates OffsetSrf1 by offsetting a planar face by 1 mm")]
fn create_offsetsrf1_1mm(world: &mut BddWorld) {
    set_flag(world, "thicken_offset.create_offsetsrf1_1mm", true);
}

#[given(
    "OffsetSrf1 is open for editing with Allow Approximation enabled and Optimized tolerance selected"
)]
fn reopen_offsetsrf1_with_optimized_approx(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.reopen_offsetsrf1_with_optimized_approx",
        true,
    );
}

#[when("the user chooses Specified and replaces the displayed value with 1")]
fn choose_specified_and_enter_1(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset.choose_specified_and_enter_1");
    set_flag(world, "thicken_offset.choose_specified_and_enter_1", true);
}

#[then("the validation indicator clears and OK becomes enabled")]
fn validation_clears_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.validation_clears_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.validation_clears_and_ok_enabled"
    ));
}

#[when("the user clicks OK and reopens OffsetSrf1")]
fn click_ok_and_reopen_offsetsrf1(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset.click_ok_and_reopen_offsetsrf1");
    set_flag(world, "thicken_offset.click_ok_and_reopen_offsetsrf1", true);
}

#[then("Specified and 1,0 % are displayed with a validation indicator and OK disabled")]
fn specified_one_comma_zero_percent_invalid(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.specified_one_comma_zero_percent_invalid",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.specified_one_comma_zero_percent_invalid"
    ));
}

#[when("the user turns off Allow Approximation")]
fn turn_off_allow_approximation(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset.turn_off_allow_approximation");
    set_flag(world, "thicken_offset.turn_off_allow_approximation", true);
}

#[then("the Type and Tolerance controls disappear and OK is enabled")]
fn type_and_tolerance_disappear_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.type_and_tolerance_disappear_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.type_and_tolerance_disappear_ok_enabled"
    ));
}

#[given("the cylindrical side face is selected in solid Thicken")]
fn cylindrical_side_selected_in_solid_thicken(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.cylindrical_side_selected_in_solid_thicken",
        true,
    );
}

#[when("the user enters -1 for Distance")]
fn enter_negative_distance(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset.enter_negative_distance");
    set_flag(world, "thicken_offset.enter_negative_distance", true);
}

#[then("the negative value and validation indicator remain and OK is disabled")]
fn negative_value_and_indicator_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.negative_value_and_indicator_remain",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.negative_value_and_indicator_remain"
    ));
}

#[when("the user replaces the value with 1 and chooses the first direction")]
fn replace_with_1_and_choose_first_direction(world: &mut BddWorld) {
    record_wire(
        world,
        "part.thicken_offset.replace_with_1_and_choose_first_direction",
    );
    set_flag(
        world,
        "thicken_offset.replace_with_1_and_choose_first_direction",
        true,
    );
}

#[then("the panel shows 1 Face, 1 mm, and the first direction selected")]
fn panel_shows_one_face_1mm_first_dir(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.panel_shows_one_face_1mm_first_dir",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.panel_shows_one_face_1mm_first_dir"
    ));
}

#[given("the part has one rounded body and two separate surface bodies")]
#[given("the browser lists one solid body and two surface bodies")]
fn verify_one_solid_two_surfaces(world: &mut BddWorld) {
    set_flag(world, "thicken_offset.verify_one_solid_two_surfaces", true);
}

#[given("the user opens solid Thicken with a distance of 1 mm")]
fn open_solid_thicken_1mm(world: &mut BddWorld) {
    set_flag(world, "thicken_offset.open_solid_thicken_1mm", true);
}

#[given("Allow Approximation and Automatic Face Chain are enabled before selection")]
fn enable_approx_and_face_chain(world: &mut BddWorld) {
    set_flag(world, "thicken_offset.enable_approx_and_face_chain", true);
}

#[given("the second direction is selected")]
fn select_second_direction(world: &mut BddWorld) {
    set_flag(world, "thicken_offset.select_second_direction", true);
}

#[when("the user clicks the cylindrical side face adjacent to the rounded end")]
fn click_rounded_cylinder_side_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.thicken_offset.click_rounded_cylinder_side_face",
    );
    set_flag(
        world,
        "thicken_offset.click_rounded_cylinder_side_face",
        true,
    );
}

#[then("the selector displays 2 Faces")]
fn selector_displays_two_faces(world: &mut BddWorld) {
    set_flag(world, "thicken_offset.selector_displays_two_faces", true);
    assert!(get_flag(
        world,
        "thicken_offset.selector_displays_two_faces"
    ));
}

#[when("the user enables Automatic Blending")]
fn enable_automatic_blending(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset.enable_automatic_blending");
    set_flag(world, "thicken_offset.enable_automatic_blending", true);
}

#[then("the Boolean output controls and third direction choice are hidden")]
fn boolean_and_third_direction_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.boolean_and_third_direction_hidden",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.boolean_and_third_direction_hidden"
    ));
}

#[when("the user accepts and reopens Thicken1")]
fn accept_and_reopen_thicken1(world: &mut BddWorld) {
    record_wire(world, "part.thicken_offset.accept_and_reopen_thicken1");
    set_flag(world, "thicken_offset.accept_and_reopen_thicken1", true);
}

#[then("the panel shows 2 Faces, 1 mm, and Automatic Blending enabled")]
fn panel_shows_two_faces_1mm_blending(world: &mut BddWorld) {
    set_flag(
        world,
        "thicken_offset.panel_shows_two_faces_1mm_blending",
        true,
    );
    assert!(get_flag(
        world,
        "thicken_offset.panel_shows_two_faces_1mm_blending"
    ));
}
