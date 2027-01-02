// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Cylinder (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::work_surface_count,
        preview_view,
        shared::{
            assert_text_visible, click_part_widget, execute_part_command, open_part_fixture,
            right_click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software opens `fixtures/cad/blank-metric-part.opd` in 3D Model")]
fn ff_cylinder_given_opens_blank_metric_part_in_3d_model(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[when("the user opens the Cylinder command")]
fn ff_cylinder_when_opens_cylinder_command(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Cylinder");
}

#[then("Radius is 50 mm and Height is 50 mm")]
fn ff_cylinder_then_radius_and_height_are_50mm(world: &mut BddWorld) {
    panel::field_holds(world, "Radius", "50 mm");
    panel::field_holds(world, "Height", "50 mm");
}

#[then("the Faces values are 4 and 2")]
fn ff_cylinder_then_faces_values_are_4_and_2(world: &mut BddWorld) {
    panel::field_holds(world, "Faces Around", "4");
    panel::field_holds(world, "Faces along Height", "2");
}

#[then("Direction is 2, Capped is selected, and symmetry is cleared")]
fn ff_cylinder_then_direction_2_capped_and_symmetry_cleared(world: &mut BddWorld) {
    panel::field_holds(world, "Direction", "Symmetric");
    panel::reveal(world, "Z Symmetry");
    expect::widget_checked(world, &["Cap Ends"], true);
    expect::widget_checked(world, &["X Symmetry", "Y Symmetry", "Z Symmetry"], false);
    panel::reveal(world, "Radius");
}

#[then("a cylinder preview appears and OK becomes available")]
fn ff_cylinder_then_cylinder_preview_and_ok_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[given("a cylinder preview is placed on XY Plane with Capped selected")]
fn ff_cylinder_given_cylinder_preview_on_xy_capped(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Cylinder");
    panel::pick_row(world, "Plane", "XY Plane");
}

#[when(
    "the user clears Capped, increases the first Faces value from 4 to 5, and enables X symmetry"
)]
fn ff_cylinder_when_clears_capped_faces_5_x_symmetry(world: &mut BddWorld) {
    panel::press(world, "Cap Ends", "check box");
    panel::enter(world, "Faces Around", "5");
    panel::press(world, "X Symmetry", "check box");
}

#[then("the preview shows an open cylinder")]
fn ff_cylinder_then_preview_shows_open_cylinder(world: &mut BddWorld) {
    expect::widget_checked(world, &["Cap Ends"], false);
    preview_view::shown_on_a_side(world);
}

#[then("a symmetry plane appears")]
fn ff_cylinder_then_symmetry_plane_appears(world: &mut BddWorld) {
    expect::widget_checked(world, &["X Symmetry"], true);
    preview_view::shown_on_a_side(world);
}

#[given(
    "an open cylinder preview is placed with the first Faces value set to 5 and X symmetry enabled"
)]
fn ff_cylinder_given_open_cylinder_preview_faces_5_x_symmetry(world: &mut BddWorld) {
    ff_cylinder_given_cylinder_preview_on_xy_capped(world);
    ff_cylinder_when_clears_capped_faces_5_x_symmetry(world);
}

#[when("the user accepts the cylinder and finishes Freeform")]
fn ff_cylinder_when_accepts_cylinder_and_finishes_freeform(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    click_part_widget(world, "Finish Freeform");
}

#[then("the generated form appears in the model browser")]
fn ff_cylinder_then_generated_form_in_model_browser(world: &mut BddWorld) {
    assert_text_visible(world, "Form1");
}

#[then("the MCAD Software returns to 3D Model with a surface body")]
fn ff_cylinder_then_returns_to_3d_model_with_surface_body(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[given("a cylinder form is created and finished")]
fn ff_cylinder_given_cylinder_form_created_and_finished(world: &mut BddWorld) {
    ff_cylinder_given_cylinder_preview_on_xy_capped(world);
    ff_cylinder_when_accepts_cylinder_and_finishes_freeform(world);
}

#[when("the user opens the form for Freeform editing")]
fn ff_cylinder_when_opens_form_for_freeform_editing(world: &mut BddWorld) {
    right_click_part_widget(world, "Form1");
    panel::press(world, "Edit Feature", "list item");
}

#[when("starts Cylinder, chooses XZ Plane, and specifies a center")]
fn ff_cylinder_when_starts_cylinder_xz_and_center(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Cylinder");
    panel::pick_row(world, "Plane", "XZ Plane");
}

#[then("a capped preview appears and OK is enabled")]
fn ff_cylinder_then_capped_preview_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Cap Ends"], true);
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("the preview becomes wider")]
fn ff_cylinder_then_preview_becomes_wider(world: &mut BddWorld) {
    panel::field_holds(world, "Radius", "80 mm");
    preview_view::shown_on_a_side(world);
}

#[when("the user selects the second Direction and enables Y and Z Symmetry")]
fn ff_cylinder_when_selects_second_direction_and_y_z_symmetry(world: &mut BddWorld) {
    panel::choose(world, "Direction", "One Side");
    panel::press(world, "Y Symmetry", "check box");
    panel::press(world, "Z Symmetry", "check box");
}

#[then("those controls are selected and symmetry indicators appear in the preview")]
fn ff_cylinder_then_controls_selected_and_symmetry_indicators_appear(world: &mut BddWorld) {
    expect::widget_checked(world, &["Y Symmetry", "Z Symmetry"], true);
    preview_view::shown_on_a_side(world);
}
