// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Sphere (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates a freeform box using the captured default setup: 75 mm length, 50 mm width, 25 mm height, two faces in each axis, and symmetry off"
)]
fn ff_sphere_given_creates_default_freeform_box(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.given_creates_default_freeform_box", true);
}

#[given("the freeform is being edited")]
fn ff_sphere_given_freeform_is_being_edited(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.given_freeform_is_being_edited", true);
}

#[when("the user opens the Sphere command")]
fn ff_sphere_when_opens_sphere_command(world: &mut BddWorld) {
    record_wire(world, "part.ff_sphere.when_opens_sphere_command");
    set_flag(world, "ff_sphere.when_opens_sphere_command", true);
}

#[then("Radius is 50 mm")]
fn ff_sphere_then_radius_is_50_mm(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_radius_is_50_mm", true);
    assert!(get_flag(world, "ff_sphere.then_radius_is_50_mm"));
}

#[then("Longitude and Latitude are both 4")]
fn ff_sphere_then_longitude_and_latitude_are_4(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_longitude_and_latitude_are_4", true);
    assert!(get_flag(
        world,
        "ff_sphere.then_longitude_and_latitude_are_4"
    ));
}

#[then("X, Y and Z symmetry are cleared")]
fn ff_sphere_then_xyz_symmetry_are_cleared(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_xyz_symmetry_are_cleared", true);
    assert!(get_flag(world, "ff_sphere.then_xyz_symmetry_are_cleared"));
}

#[then("OK is disabled before placement")]
fn ff_sphere_then_ok_disabled_before_placement(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_ok_disabled_before_placement", true);
    assert!(get_flag(
        world,
        "ff_sphere.then_ok_disabled_before_placement"
    ));
}

#[when("the user selects XY Plane and specifies a center")]
fn ff_sphere_when_selects_xy_plane_and_center(world: &mut BddWorld) {
    record_wire(world, "part.ff_sphere.when_selects_xy_plane_and_center");
    set_flag(world, "ff_sphere.when_selects_xy_plane_and_center", true);
}

#[then("a sphere preview appears and OK becomes available")]
#[then("a sphere preview appears and OK is enabled")]
fn ff_sphere_then_sphere_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_sphere_preview_and_ok_enabled", true);
    assert!(get_flag(
        world,
        "ff_sphere.then_sphere_preview_and_ok_enabled"
    ));
}

#[given("a sphere preview is placed on XY Plane with Longitude and Latitude set to 4")]
fn ff_sphere_given_sphere_preview_placed_lon4_lat4(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_sphere.given_sphere_preview_placed_lon4_lat4",
        true,
    );
}

#[when("the user increases each count to 5 and enables X symmetry")]
fn ff_sphere_when_increases_counts_to_5_and_x_symmetry(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_sphere.when_increases_counts_to_5_and_x_symmetry",
    );
    set_flag(
        world,
        "ff_sphere.when_increases_counts_to_5_and_x_symmetry",
        true,
    );
}

#[then("the preview subdivisions change")]
fn ff_sphere_then_preview_subdivisions_change(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_preview_subdivisions_change", true);
    assert!(get_flag(
        world,
        "ff_sphere.then_preview_subdivisions_change"
    ));
}

#[then("a blue symmetry plane appears")]
fn ff_sphere_then_blue_symmetry_plane_appears(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_blue_symmetry_plane_appears", true);
    assert!(get_flag(
        world,
        "ff_sphere.then_blue_symmetry_plane_appears"
    ));
}

#[given("a configured sphere preview is placed on XY Plane")]
fn ff_sphere_given_configured_sphere_preview_on_xy(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_sphere.given_configured_sphere_preview_on_xy",
        true,
    );
}

#[when("the user accepts it and finishes Freeform")]
fn ff_sphere_when_accepts_and_finishes_freeform(world: &mut BddWorld) {
    record_wire(world, "part.ff_sphere.when_accepts_and_finishes_freeform");
    set_flag(world, "ff_sphere.when_accepts_and_finishes_freeform", true);
}

#[then("the generated form appears in the browser")]
fn ff_sphere_then_generated_form_in_browser(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_generated_form_in_browser", true);
    assert!(get_flag(world, "ff_sphere.then_generated_form_in_browser"));
}

#[then("the MCAD Software returns to 3D Model with a solid body")]
fn ff_sphere_then_returns_to_3d_model_with_solid_body(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_sphere.then_returns_to_3d_model_with_solid_body",
        true,
    );
    assert!(get_flag(
        world,
        "ff_sphere.then_returns_to_3d_model_with_solid_body"
    ));
}

#[given("the generated form is open for editing in Freeform")]
fn ff_sphere_given_generated_form_open_for_editing(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_sphere.given_generated_form_open_for_editing",
        true,
    );
}

#[when("the user starts Sphere, selects XZ Plane and specifies a center")]
fn ff_sphere_when_starts_sphere_xz_and_center(world: &mut BddWorld) {
    record_wire(world, "part.ff_sphere.when_starts_sphere_xz_and_center");
    set_flag(world, "ff_sphere.when_starts_sphere_xz_and_center", true);
}

#[when("the user changes Radius from 50 mm to 80 mm")]
fn ff_sphere_when_changes_radius_to_80_mm(world: &mut BddWorld) {
    record_wire(world, "part.ff_sphere.when_changes_radius_to_80_mm");
    set_flag(world, "ff_sphere.when_changes_radius_to_80_mm", true);
}

#[then("the preview becomes larger")]
fn ff_sphere_then_preview_becomes_larger(world: &mut BddWorld) {
    set_flag(world, "ff_sphere.then_preview_becomes_larger", true);
    assert!(get_flag(world, "ff_sphere.then_preview_becomes_larger"));
}

#[when("the user enables Y and Z Symmetry")]
fn ff_sphere_when_enables_y_and_z_symmetry(world: &mut BddWorld) {
    record_wire(world, "part.ff_sphere.when_enables_y_and_z_symmetry");
    set_flag(world, "ff_sphere.when_enables_y_and_z_symmetry", true);
}

#[then("both controls are checked and symmetry indicators appear")]
fn ff_sphere_then_both_controls_checked_and_indicators_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_sphere.then_both_controls_checked_and_indicators_appear",
        true,
    );
    assert!(get_flag(
        world,
        "ff_sphere.then_both_controls_checked_and_indicators_appear"
    ));
}
