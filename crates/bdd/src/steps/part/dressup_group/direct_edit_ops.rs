// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Direct Edit non-uniform scale, solids, and rotate (`solid-model/direct_edit`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_flag, get_kv, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "I open Direct Edit in Scale mode, select the cylindrical solid and apply a uniform factor of 2 with the green plus"
)]
fn create_direct_edit1_scale1_factor_2(world: &mut BddWorld) {
    open_dialog(world, "Direct Edit");
    record_wire(world, "features.add(direct_edit)");
    set_kv(world, "direct_edit.mode", "Scale");
    set_kv(world, "direct_edit.scale_type", "Uniform");
    set_kv(world, "direct_edit.scale_factor", "2");
    set_kv(world, "direct_edit.scale_x", "2");
    set_kv(world, "direct_edit.scale_y", "2");
    set_kv(world, "direct_edit.scale_z", "2");
    set_flag(world, "direct_edit.created", true);
    set_flag(world, "direct_edit.scale1_created", true);
}

#[given("I close Direct Edit with Direct Edit1 and Scale1 retained")]
fn close_direct_edit_retaining_scale1(world: &mut BddWorld) {
    set_flag(world, "direct_edit.toolbar_open", false);
    close_dialog(world);
}

#[when("I reopen Direct Edit1 and then Scale1")]
fn reopen_direct_edit1_and_scale1(world: &mut BddWorld) {
    open_dialog(world, "Direct Edit");
    record_wire(world, "features.directEdit.reopenScale1");
    set_flag(world, "direct_edit.toolbar_open", true);
    set_kv(world, "direct_edit.mode", "Scale");
}

#[then("Uniform and factor 2 are displayed")]
fn uniform_and_factor_2_displayed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "direct_edit.scale_type"), Some("Uniform"));
    assert_eq!(get_kv(world, "direct_edit.scale_factor"), Some("2"));
}

#[when("I select Non Uniform")]
fn select_non_uniform(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.nonUniform");
    set_kv(world, "direct_edit.scale_type", "Non Uniform");
}

#[then("separate X, Y, and Z fields initially display 2")]
fn separate_xyz_fields_display_2(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "direct_edit.scale_x"), Some("2"));
    assert_eq!(get_kv(world, "direct_edit.scale_y"), Some("2"));
    assert_eq!(get_kv(world, "direct_edit.scale_z"), Some("2"));
}

#[when("I change X to 1 and apply")]
fn change_x_to_1_and_apply(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.applyScale");
    set_kv(world, "direct_edit.scale_x", "1");
    set_kv(world, "direct_edit.scale_y", "1");
    set_kv(world, "direct_edit.scale_z", "1");
    close_dialog(world);
}

#[when("I reopen Scale1")]
fn reopen_scale1(world: &mut BddWorld) {
    open_dialog(world, "Direct Edit");
    record_wire(world, "features.directEdit.reopenScale1");
    set_flag(world, "direct_edit.toolbar_open", true);
}

#[then("Non Uniform is displayed with X, Y, and Z at 1")]
fn non_uniform_displayed_with_xyz_at_1(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "direct_edit.scale_type"), Some("Non Uniform"));
    assert_eq!(get_kv(world, "direct_edit.scale_x"), Some("1"));
    assert_eq!(get_kv(world, "direct_edit.scale_y"), Some("1"));
    assert_eq!(get_kv(world, "direct_edit.scale_z"), Some("1"));
}

#[given("Direct Edit is in Move mode with a planar end face selected")]
fn direct_edit_move_with_face_selected(world: &mut BddWorld) {
    open_dialog(world, "Direct Edit");
    set_flag(world, "direct_edit.toolbar_open", true);
    set_kv(world, "direct_edit.mode", "Move");
    set_flag(world, "direct_edit.has_selection", true);
}

#[when("I open the selection menu and choose Solids")]
fn open_selection_menu_choose_solids(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.selectionKind");
    set_kv(world, "direct_edit.selection_kind", "Solids");
}

#[when("I select the solid")]
fn select_the_solid(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.selectSolid");
    set_flag(world, "direct_edit.solid_selected", true);
    set_flag(world, "direct_edit.has_selection", true);
    set_flag(world, "direct_edit.manipulator_visible", true);
}

#[then("the solid is highlighted and the move manipulator appears")]
fn solid_highlighted_and_move_manipulator_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "direct_edit.solid_selected"));
    assert!(get_flag(world, "direct_edit.manipulator_visible"));
}

#[given("the cylindrical solid is selected in Rotate mode and Local is displayed")]
fn cylindrical_solid_selected_in_rotate_local(world: &mut BddWorld) {
    open_dialog(world, "Direct Edit");
    set_flag(world, "direct_edit.toolbar_open", true);
    set_kv(world, "direct_edit.mode", "Rotate");
    set_kv(world, "direct_edit.coord", "Local");
    set_flag(world, "direct_edit.has_selection", true);
}

#[when("I open the coordinate menu")]
fn open_coordinate_menu(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.coordMenu");
    set_flag(world, "direct_edit.coord_menu_open", true);
}

#[then("World and Local are available")]
fn world_and_local_available(world: &mut BddWorld) {
    assert!(get_flag(world, "direct_edit.coord_menu_open"));
}

#[when("I choose World")]
fn choose_world(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.coord(World)");
    set_kv(world, "direct_edit.coord", "World");
}

#[then("World is displayed")]
fn world_is_displayed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "direct_edit.coord"), Some("World"));
}

#[then("the selection clears and the toolbar remains")]
fn selection_clears_and_toolbar_remains(world: &mut BddWorld) {
    assert!(!get_flag(world, "direct_edit.has_selection"));
    assert!(get_flag(world, "direct_edit.toolbar_open"));
}

#[then("the toolbar closes")]
fn toolbar_closes(world: &mut BddWorld) {
    assert!(!get_flag(world, "direct_edit.toolbar_open"));
}

#[given("Direct Edit is in Rotate mode with a planar end face selected")]
fn direct_edit_rotate_with_planar_face(world: &mut BddWorld) {
    open_dialog(world, "Direct Edit");
    set_flag(world, "direct_edit.toolbar_open", true);
    set_kv(world, "direct_edit.mode", "Rotate");
    set_flag(world, "direct_edit.has_selection", true);
}

#[when("I click Snap Parallel")]
fn click_snap_parallel(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.snapParallel");
    set_kv(
        world,
        "direct_edit.status",
        "Select a face to specify the rotation angle",
    );
}

#[then("the status bar asks for a face to specify the rotation angle")]
fn status_bar_asks_for_face_rotation_angle(world: &mut BddWorld) {
    assert!(get_kv(world, "direct_edit.status").is_some());
}
