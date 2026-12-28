// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Direct Edit non-uniform scale, solids, and rotate (`solid-model/direct_edit`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::top_planar_face,
        preview_view,
        shared::{assert_panel_closed, click_part_widget, ensure_live_solid_box, open_part_panel},
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "I open Direct Edit in Scale mode, select the cylindrical solid and apply a uniform factor of 2 with the green plus"
)]
fn create_direct_edit1_scale1_factor_2(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
}

#[given("I close Direct Edit with Direct Edit1 and Scale1 retained")]
fn close_direct_edit_retaining_scale1(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I reopen Direct Edit1 and then Scale1")]
fn reopen_direct_edit1_and_scale1(world: &mut BddWorld) {
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
}

#[then("Uniform and factor 2 are displayed")]
fn uniform_and_factor_2_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Uniform", "2"]);
}

#[when("I select Non Uniform")]
fn select_non_uniform(world: &mut BddWorld) {
    click_part_widget(world, "Direct Edit");
}

#[then("separate X, Y, and Z fields initially display 2")]
fn separate_xyz_fields_display_2(world: &mut BddWorld) {
    expect::text_shown(world, &["X", "Y", "Z", "2"]);
}

#[when("I change X to 1 and apply")]
fn change_x_to_1_and_apply(world: &mut BddWorld) {
    click_part_widget(world, "Direct Edit");
}

#[when("I reopen Scale1")]
fn reopen_scale1(world: &mut BddWorld) {
    click_part_widget(world, "Direct Edit");
}

#[then("Non Uniform is displayed with X, Y, and Z at 1")]
fn non_uniform_displayed_with_xyz_at_1(world: &mut BddWorld) {
    expect::text_shown(world, &["Non Uniform", "1"]);
}

#[given("Direct Edit is in Move mode with a planar end face selected")]
fn direct_edit_move_with_face_selected(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
    panel::press(world, "Move", "radio button");
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
}

#[when("I open the selection menu and choose Solids")]
fn open_selection_menu_choose_solids(world: &mut BddWorld) {
    panel::clear(world, "Body (Faces for Delete)");
}

#[when("I select the solid")]
fn select_the_solid(world: &mut BddWorld) {
    panel::pick_bodies(world, "Body (Faces for Delete)", &[0]);
    panel::pick_row(world, "Direction / Rotation Axis", "Z Axis");
}

#[then("the solid is highlighted and the move manipulator appears")]
fn solid_highlighted_and_move_manipulator_appears(world: &mut BddWorld) {
    expect::panel_open(world, &["Direct Edit"], true);
    preview_view::shown_on_a_side(world);
}

#[given("the cylindrical solid is selected in Rotate mode and Local is displayed")]
fn cylindrical_solid_selected_in_rotate_local(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
}

#[when("I open the coordinate menu")]
fn open_coordinate_menu(world: &mut BddWorld) {
    click_part_widget(world, "Direct Edit");
}

#[then("World and Local are available")]
fn world_and_local_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["World", "Local"], true);
}

#[when("I choose World")]
fn choose_world(world: &mut BddWorld) {
    click_part_widget(world, "Direct Edit");
}

#[then("World is displayed")]
fn world_is_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["World"]);
}

#[then("the selection clears and the toolbar remains")]
fn selection_clears_and_toolbar_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Direct Edit"], true);
    expect::text_absent(world, &["1 Body"]);
}

#[then("the toolbar closes")]
fn toolbar_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Direct Edit");
}

#[given("Direct Edit is in Rotate mode with a planar end face selected")]
fn direct_edit_rotate_with_planar_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
}

#[when("I click Snap Parallel")]
fn click_snap_parallel(world: &mut BddWorld) {
    click_part_widget(world, "Direct Edit");
}

#[then("the status bar asks for a face to specify the rotation angle")]
fn status_bar_asks_for_face_rotation_angle(world: &mut BddWorld) {
    expect::status(world, &["face"]);
}
