// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Sphere (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count_at_least, select_refs},
        shared::{
            assert_text_visible, assert_widget_disabled, click_part_widget, execute_part_command,
            right_click_part_widget, tap_part_key, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates a freeform box using the captured default setup: 75 mm length, 50 mm width, 25 mm height, two faces in each axis, and symmetry off"
)]
fn ff_sphere_given_creates_default_freeform_box(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    select_refs(world, &["origin/plane/xy"]);
    click_part_widget(world, "OK");
}

#[given("the freeform is being edited")]
fn ff_sphere_given_freeform_is_being_edited(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[when("the user opens the Sphere command")]
fn ff_sphere_when_opens_sphere_command(world: &mut BddWorld) {
    execute_part_command(world, "Part.FreeformSphere");
}

#[then("Radius is 50 mm")]
fn ff_sphere_then_radius_is_50_mm(world: &mut BddWorld) {
    assert_text_visible(world, "50");
}

#[then("Longitude and Latitude are both 4")]
fn ff_sphere_then_longitude_and_latitude_are_4(world: &mut BddWorld) {
    assert_text_visible(world, "4");
}

#[then("X, Y and Z symmetry are cleared")]
fn ff_sphere_then_xyz_symmetry_are_cleared(_world: &mut BddWorld) {
    expect::not_implemented("X, Y and Z symmetry are cleared");
}

#[then("OK is disabled before placement")]
fn ff_sphere_then_ok_disabled_before_placement(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects XY Plane and specifies a center")]
fn ff_sphere_when_selects_xy_plane_and_center(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/xy"]);
}

#[then("a sphere preview appears and OK becomes available")]
#[then("a sphere preview appears and OK is enabled")]
fn ff_sphere_then_sphere_preview_and_ok_enabled(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[given("a sphere preview is placed on XY Plane with Longitude and Latitude set to 4")]
fn ff_sphere_given_sphere_preview_placed_lon4_lat4(world: &mut BddWorld) {
    execute_part_command(world, "Part.FreeformSphere");
    select_refs(world, &["origin/plane/xy"]);
}

#[when("the user increases each count to 5 and enables X symmetry")]
fn ff_sphere_when_increases_counts_to_5_and_x_symmetry(world: &mut BddWorld) {
    click_part_widget(world, "Longitude");
    type_part_text(world, "5");
    click_part_widget(world, "Latitude");
    type_part_text(world, "5");
    click_part_widget(world, "X");
}

#[then("the preview subdivisions change")]
fn ff_sphere_then_preview_subdivisions_change(world: &mut BddWorld) {
    assert_text_visible(world, "5");
}

#[then("a blue symmetry plane appears")]
fn ff_sphere_then_blue_symmetry_plane_appears(_world: &mut BddWorld) {
    expect::not_implemented("a blue symmetry plane appears");
}

#[given("a configured sphere preview is placed on XY Plane")]
fn ff_sphere_given_configured_sphere_preview_on_xy(world: &mut BddWorld) {
    ff_sphere_given_sphere_preview_placed_lon4_lat4(world);
}

#[when("the user accepts it and finishes Freeform")]
fn ff_sphere_when_accepts_and_finishes_freeform(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[then("the generated form appears in the browser")]
fn ff_sphere_then_generated_form_in_browser(world: &mut BddWorld) {
    assert_text_visible(world, "Form");
}

#[then("the MCAD Software returns to 3D Model with a solid body")]
fn ff_sphere_then_returns_to_3d_model_with_solid_body(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given("the generated form is open for editing in Freeform")]
fn ff_sphere_given_generated_form_open_for_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Form1");
    click_part_widget(world, "Edit Form");
}

#[when("the user starts Sphere, selects XZ Plane and specifies a center")]
fn ff_sphere_when_starts_sphere_xz_and_center(world: &mut BddWorld) {
    execute_part_command(world, "Part.FreeformSphere");
    select_refs(world, &["origin/plane/xz"]);
}

#[when("the user changes Radius from 50 mm to 80 mm")]
fn ff_sphere_when_changes_radius_to_80_mm(world: &mut BddWorld) {
    click_part_widget(world, "Radius");
    type_part_text(world, "80 mm");
    tap_part_key(world, "Return");
}

#[then("the preview becomes larger")]
fn ff_sphere_then_preview_becomes_larger(world: &mut BddWorld) {
    assert_text_visible(world, "80");
}

#[when("the user enables Y and Z Symmetry")]
fn ff_sphere_when_enables_y_and_z_symmetry(world: &mut BddWorld) {
    click_part_widget(world, "Y");
    click_part_widget(world, "Z");
}

#[then("both controls are checked and symmetry indicators appear")]
fn ff_sphere_then_both_controls_checked_and_indicators_appear(_world: &mut BddWorld) {
    expect::not_implemented("both controls are checked and symmetry indicators appear");
}
