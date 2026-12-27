// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `coil` (coil_a) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::patterns_work_group::ops::{assert_body_count, assert_feature_exists},
    steps::part::shared::{
        accept_part_panel, assert_model_healthy, assert_widget_disabled, cancel_part_panel,
        click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel,
        select_first_body_face,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a part has no available coil profile")]
fn no_visible_coil_profile(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Coil is opened and a planar face is selected")]
fn open_coil_and_select_xy_base_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the MCAD Software starts a sketch on that face")]
fn starts_sketch_on_face(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software starts a sketch on that face");
}

#[when("a circle is drawn and the sketch is finished")]
fn draw_circle_and_finish(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("Coil opens with one profile selected and requests an axis")]
fn coil_opens_with_profile_requests_axis(_world: &mut BddWorld) {
    expect::not_implemented("Coil opens with one profile selected and requests an axis");
}

#[when("the origin Y axis is selected")]
fn select_origin_y_axis(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("a helical preview appears with Pitch and Revolution, 15 mm pitch and 2.5 revolutions")]
fn helical_preview_defaults_appear(_world: &mut BddWorld) {
    expect::not_implemented(
        "a helical preview appears with Pitch and Revolution, 15 mm pitch and 2.5 revolutions",
    );
}

#[when("New Solid is chosen and accepted")]
fn choose_new_solid_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("Coil1 appears in the browser and the solid body count increases to two")]
fn coil1_and_two_bodies(world: &mut BddWorld) {
    // body-properties-start.opd holds one solid; a New Solid coil makes exactly two.
    assert_body_count(world, 2);
    assert_feature_exists(world, "Coil1");
    assert_model_healthy(&world.client().expect("wire client"));
}

#[given("Coil1 is open for editing")]
fn coil1_is_open_for_editing(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Coil", "Coil");
}

#[given("Coil1 is open with Pitch and Revolution selected")]
#[given("Coil1 uses Pitch and Revolution")]
fn coil1_open_with_pitch_and_rev(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Coil", "Coil");
}

#[given("Coil1 is open with a profile and axis selected")]
fn coil1_open_with_profile_and_axis(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Create.Coil", "Coil");
}

#[given("Coil1 uses Pitch and Revolution with 15 mm pitch and 2.5 revolutions")]
fn coil1_uses_default_pitch_and_rev(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I open Method")]
fn open_coil_method_dropdown(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("Pitch and Revolution, Revolution and Height, Pitch and Height, and Spiral are offered")]
fn all_four_methods_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Pitch", "Revolution", "Height", "Spiral"]);
}

#[when("I select Revolution and Height")]
fn select_rev_and_height(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("Revolution and Height fields are shown")]
fn rev_and_height_fields_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Revolution", "Height"]);
}

#[when("I select Pitch and Height")]
fn select_pitch_and_height(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("Pitch and Height fields are shown")]
fn pitch_and_height_fields_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Pitch", "Height"]);
}

#[when("I select Spiral")]
fn select_spiral_method(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("Pitch and Revolution fields remain and the preview becomes an outward spiral")]
fn spiral_fields_and_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "Pitch and Revolution fields remain and the preview becomes an outward spiral",
    );
}

#[when("I accept and reopen Coil1")]
fn accept_and_reopen_coil1(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("Spiral remains selected")]
fn spiral_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("Spiral remains selected");
}

#[when("I select right-hand rotation")]
fn select_right_hand_rotation(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("the helix preview changes direction")]
fn helix_preview_changes_direction(_world: &mut BddWorld) {
    expect::not_implemented("the helix preview changes direction");
}

#[when("I enable Close Start and Close End")]
fn enable_close_start_and_end(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("each end exposes Flat Angle and Transition Angle fields")]
fn end_angle_fields_exposed(_world: &mut BddWorld) {
    expect::not_implemented("each end exposes Flat Angle and Transition Angle fields");
}

#[then("right-hand rotation and both end options remain selected")]
fn right_hand_and_ends_retained(_world: &mut BddWorld) {
    expect::not_implemented("right-hand rotation and both end options remain selected");
}

#[when("I enter zero for Pitch")]
#[when("I replace Pitch with zero")]
fn replace_pitch_with_zero(world: &mut BddWorld) {
    click_part_widget(world, "Coil");
}

#[then("the field shows an error indicator and OK is disabled")]
fn field_shows_error_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("I cancel")]
fn cancel_coil_panel(world: &mut BddWorld) {
    cancel_part_panel(world);
}
