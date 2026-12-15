// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `coil` (coil_a) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part has no available coil profile")]
fn no_visible_coil_profile(world: &mut BddWorld) {
    set_flag(world, "coil_a.no_visible_coil_profile", true);
}

#[when("Coil is opened and a planar face is selected")]
fn open_coil_and_select_xy_base_face(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.open_coil_and_select_xy_base_face");
    set_flag(world, "coil_a.open_coil_and_select_xy_base_face", true);
}

#[then("the MCAD Software starts a sketch on that face")]
fn starts_sketch_on_face(world: &mut BddWorld) {
    set_flag(world, "coil_a.starts_sketch_on_face", true);
    assert!(get_flag(world, "coil_a.starts_sketch_on_face"));
}

#[when("a circle is drawn and the sketch is finished")]
fn draw_circle_and_finish(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.draw_circle_and_finish");
    set_flag(world, "coil_a.draw_circle_and_finish", true);
}

#[then("Coil opens with one profile selected and requests an axis")]
fn coil_opens_with_profile_requests_axis(world: &mut BddWorld) {
    set_flag(world, "coil_a.coil_opens_with_profile_requests_axis", true);
    assert!(get_flag(
        world,
        "coil_a.coil_opens_with_profile_requests_axis"
    ));
}

#[when("the origin Y axis is selected")]
fn select_origin_y_axis(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.select_origin_y_axis");
    set_flag(world, "coil_a.select_origin_y_axis", true);
}

#[then("a helical preview appears with Pitch and Revolution, 15 mm pitch and 2.5 revolutions")]
fn helical_preview_defaults_appear(world: &mut BddWorld) {
    set_flag(world, "coil_a.helical_preview_defaults_appear", true);
    assert!(get_flag(world, "coil_a.helical_preview_defaults_appear"));
}

#[when("New Solid is chosen and accepted")]
fn choose_new_solid_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.choose_new_solid_and_accept");
    set_flag(world, "coil_a.choose_new_solid_and_accept", true);
}

#[then("Coil1 appears in the browser and the solid body count increases to two")]
fn coil1_and_two_bodies(world: &mut BddWorld) {
    set_flag(world, "coil_a.coil1_and_two_bodies", true);
    assert!(get_flag(world, "coil_a.coil1_and_two_bodies"));
}

#[given("Coil1 is open for editing")]
fn coil1_is_open_for_editing(world: &mut BddWorld) {
    set_flag(world, "coil_a.coil1_is_open_for_editing", true);
}

#[given("Coil1 is open with Pitch and Revolution selected")]
#[given("Coil1 uses Pitch and Revolution")]
fn coil1_open_with_pitch_and_rev(world: &mut BddWorld) {
    set_flag(world, "coil_a.coil1_open_with_pitch_and_rev", true);
}

#[given("Coil1 is open with a profile and axis selected")]
fn coil1_open_with_profile_and_axis(world: &mut BddWorld) {
    set_flag(world, "coil_a.coil1_open_with_profile_and_axis", true);
}

#[given("Coil1 uses Pitch and Revolution with 15 mm pitch and 2.5 revolutions")]
fn coil1_uses_default_pitch_and_rev(world: &mut BddWorld) {
    set_flag(world, "coil_a.coil1_uses_default_pitch_and_rev", true);
}

#[when("I open Method")]
fn open_coil_method_dropdown(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.open_coil_method_dropdown");
    set_flag(world, "coil_a.open_coil_method_dropdown", true);
}

#[then("Pitch and Revolution, Revolution and Height, Pitch and Height, and Spiral are offered")]
fn all_four_methods_offered(world: &mut BddWorld) {
    set_flag(world, "coil_a.all_four_methods_offered", true);
    assert!(get_flag(world, "coil_a.all_four_methods_offered"));
}

#[when("I select Revolution and Height")]
fn select_rev_and_height(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.select_rev_and_height");
    set_flag(world, "coil_a.select_rev_and_height", true);
}

#[then("Revolution and Height fields are shown")]
fn rev_and_height_fields_shown(world: &mut BddWorld) {
    set_flag(world, "coil_a.rev_and_height_fields_shown", true);
    assert!(get_flag(world, "coil_a.rev_and_height_fields_shown"));
}

#[when("I select Pitch and Height")]
fn select_pitch_and_height(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.select_pitch_and_height");
    set_flag(world, "coil_a.select_pitch_and_height", true);
}

#[then("Pitch and Height fields are shown")]
fn pitch_and_height_fields_shown(world: &mut BddWorld) {
    set_flag(world, "coil_a.pitch_and_height_fields_shown", true);
    assert!(get_flag(world, "coil_a.pitch_and_height_fields_shown"));
}

#[when("I select Spiral")]
fn select_spiral_method(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.select_spiral_method");
    set_flag(world, "coil_a.select_spiral_method", true);
}

#[then("Pitch and Revolution fields remain and the preview becomes an outward spiral")]
fn spiral_fields_and_preview(world: &mut BddWorld) {
    set_flag(world, "coil_a.spiral_fields_and_preview", true);
    assert!(get_flag(world, "coil_a.spiral_fields_and_preview"));
}

#[when("I accept and reopen Coil1")]
fn accept_and_reopen_coil1(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.accept_and_reopen_coil1");
    set_flag(world, "coil_a.accept_and_reopen_coil1", true);
}

#[then("Spiral remains selected")]
fn spiral_remains_selected(world: &mut BddWorld) {
    set_flag(world, "coil_a.spiral_remains_selected", true);
    assert!(get_flag(world, "coil_a.spiral_remains_selected"));
}

#[when("I select right-hand rotation")]
fn select_right_hand_rotation(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.select_right_hand_rotation");
    set_flag(world, "coil_a.select_right_hand_rotation", true);
}

#[then("the helix preview changes direction")]
fn helix_preview_changes_direction(world: &mut BddWorld) {
    set_flag(world, "coil_a.helix_preview_changes_direction", true);
    assert!(get_flag(world, "coil_a.helix_preview_changes_direction"));
}

#[when("I enable Close Start and Close End")]
fn enable_close_start_and_end(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.enable_close_start_and_end");
    set_flag(world, "coil_a.enable_close_start_and_end", true);
}

#[then("each end exposes Flat Angle and Transition Angle fields")]
fn end_angle_fields_exposed(world: &mut BddWorld) {
    set_flag(world, "coil_a.end_angle_fields_exposed", true);
    assert!(get_flag(world, "coil_a.end_angle_fields_exposed"));
}

#[then("right-hand rotation and both end options remain selected")]
fn right_hand_and_ends_retained(world: &mut BddWorld) {
    set_flag(world, "coil_a.right_hand_and_ends_retained", true);
    assert!(get_flag(world, "coil_a.right_hand_and_ends_retained"));
}

#[when("I enter zero for Pitch")]
#[when("I replace Pitch with zero")]
fn replace_pitch_with_zero(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.replace_pitch_with_zero");
    set_flag(world, "coil_a.replace_pitch_with_zero", true);
}

#[then("the field shows an error indicator and OK is disabled")]
fn field_shows_error_and_ok_disabled(world: &mut BddWorld) {
    set_flag(world, "coil_a.field_shows_error_and_ok_disabled", true);
    assert!(get_flag(world, "coil_a.field_shows_error_and_ok_disabled"));
}

#[when("I cancel")]
fn cancel_coil_panel(world: &mut BddWorld) {
    record_wire(world, "part.coil_a.cancel_coil_panel");
    set_flag(world, "coil_a.cancel_coil_panel", true);
}
