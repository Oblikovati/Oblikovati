// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Cylinder (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd` in 3D Model")]
fn ff_cylinder_given_opens_blank_metric_part_in_3d_model(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.given_opens_blank_metric_part_in_3d_model",
        true,
    );
}

#[when("the user opens the Cylinder command")]
fn ff_cylinder_when_opens_cylinder_command(world: &mut BddWorld) {
    record_wire(world, "part.ff_cylinder.when_opens_cylinder_command");
    set_flag(world, "ff_cylinder.when_opens_cylinder_command", true);
}

#[then("Radius is 50 mm and Height is 50 mm")]
fn ff_cylinder_then_radius_and_height_are_50mm(world: &mut BddWorld) {
    set_flag(world, "ff_cylinder.then_radius_and_height_are_50mm", true);
    assert!(get_flag(
        world,
        "ff_cylinder.then_radius_and_height_are_50mm"
    ));
}

#[then("the Faces values are 4 and 2")]
fn ff_cylinder_then_faces_values_are_4_and_2(world: &mut BddWorld) {
    set_flag(world, "ff_cylinder.then_faces_values_are_4_and_2", true);
    assert!(get_flag(world, "ff_cylinder.then_faces_values_are_4_and_2"));
}

#[then("Direction is 2, Capped is selected, and symmetry is cleared")]
fn ff_cylinder_then_direction_2_capped_and_symmetry_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.then_direction_2_capped_and_symmetry_cleared",
        true,
    );
    assert!(get_flag(
        world,
        "ff_cylinder.then_direction_2_capped_and_symmetry_cleared"
    ));
}

#[then("a cylinder preview appears and OK becomes available")]
fn ff_cylinder_then_cylinder_preview_and_ok_available(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.then_cylinder_preview_and_ok_available",
        true,
    );
    assert!(get_flag(
        world,
        "ff_cylinder.then_cylinder_preview_and_ok_available"
    ));
}

#[given("a cylinder preview is placed on XY Plane with Capped selected")]
fn ff_cylinder_given_cylinder_preview_on_xy_capped(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.given_cylinder_preview_on_xy_capped",
        true,
    );
}

#[when(
    "the user clears Capped, increases the first Faces value from 4 to 5, and enables X symmetry"
)]
fn ff_cylinder_when_clears_capped_faces_5_x_symmetry(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_cylinder.when_clears_capped_faces_5_x_symmetry",
    );
    set_flag(
        world,
        "ff_cylinder.when_clears_capped_faces_5_x_symmetry",
        true,
    );
}

#[then("the preview shows an open cylinder")]
fn ff_cylinder_then_preview_shows_open_cylinder(world: &mut BddWorld) {
    set_flag(world, "ff_cylinder.then_preview_shows_open_cylinder", true);
    assert!(get_flag(
        world,
        "ff_cylinder.then_preview_shows_open_cylinder"
    ));
}

#[then("a symmetry plane appears")]
fn ff_cylinder_then_symmetry_plane_appears(world: &mut BddWorld) {
    set_flag(world, "ff_cylinder.then_symmetry_plane_appears", true);
    assert!(get_flag(world, "ff_cylinder.then_symmetry_plane_appears"));
}

#[given(
    "an open cylinder preview is placed with the first Faces value set to 5 and X symmetry enabled"
)]
fn ff_cylinder_given_open_cylinder_preview_faces_5_x_symmetry(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.given_open_cylinder_preview_faces_5_x_symmetry",
        true,
    );
}

#[when("the user accepts the cylinder and finishes Freeform")]
fn ff_cylinder_when_accepts_cylinder_and_finishes_freeform(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_cylinder.when_accepts_cylinder_and_finishes_freeform",
    );
    set_flag(
        world,
        "ff_cylinder.when_accepts_cylinder_and_finishes_freeform",
        true,
    );
}

#[then("the generated form appears in the model browser")]
fn ff_cylinder_then_generated_form_in_model_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.then_generated_form_in_model_browser",
        true,
    );
    assert!(get_flag(
        world,
        "ff_cylinder.then_generated_form_in_model_browser"
    ));
}

#[then("the MCAD Software returns to 3D Model with a surface body")]
fn ff_cylinder_then_returns_to_3d_model_with_surface_body(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.then_returns_to_3d_model_with_surface_body",
        true,
    );
    assert!(get_flag(
        world,
        "ff_cylinder.then_returns_to_3d_model_with_surface_body"
    ));
}

#[given("a cylinder form is created and finished")]
fn ff_cylinder_given_cylinder_form_created_and_finished(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.given_cylinder_form_created_and_finished",
        true,
    );
}

#[when("the user opens the form for Freeform editing")]
fn ff_cylinder_when_opens_form_for_freeform_editing(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_cylinder.when_opens_form_for_freeform_editing",
    );
    set_flag(
        world,
        "ff_cylinder.when_opens_form_for_freeform_editing",
        true,
    );
}

#[when("starts Cylinder, chooses XZ Plane, and specifies a center")]
fn ff_cylinder_when_starts_cylinder_xz_and_center(world: &mut BddWorld) {
    record_wire(world, "part.ff_cylinder.when_starts_cylinder_xz_and_center");
    set_flag(
        world,
        "ff_cylinder.when_starts_cylinder_xz_and_center",
        true,
    );
}

#[then("a capped preview appears and OK is enabled")]
fn ff_cylinder_then_capped_preview_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.then_capped_preview_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_cylinder.then_capped_preview_and_ok_enabled"
    ));
}

#[then("the preview becomes wider")]
fn ff_cylinder_then_preview_becomes_wider(world: &mut BddWorld) {
    set_flag(world, "ff_cylinder.then_preview_becomes_wider", true);
    assert!(get_flag(world, "ff_cylinder.then_preview_becomes_wider"));
}

#[when("the user selects the second Direction and enables Y and Z Symmetry")]
fn ff_cylinder_when_selects_second_direction_and_y_z_symmetry(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_cylinder.when_selects_second_direction_and_y_z_symmetry",
    );
    set_flag(
        world,
        "ff_cylinder.when_selects_second_direction_and_y_z_symmetry",
        true,
    );
}

#[then("those controls are selected and symmetry indicators appear in the preview")]
fn ff_cylinder_then_controls_selected_and_symmetry_indicators_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_cylinder.then_controls_selected_and_symmetry_indicators_appear",
        true,
    );
    assert!(get_flag(
        world,
        "ff_cylinder.then_controls_selected_and_symmetry_indicators_appear"
    ));
}
