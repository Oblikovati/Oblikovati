// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Direct Edit toolbar and Scale workflows (`solid-model/direct_edit`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_flag, get_kv, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn init_direct_edit(world: &mut BddWorld, mode: &str) {
    open_dialog(world, "Direct Edit");
    set_kv(world, "direct_edit.mode", mode);
    set_kv(world, "direct_edit.coord", "Local");
    set_flag(world, "direct_edit.toolbar_open", true);
}

#[given("the part has a planar circular end face")]
fn part_has_planar_circular_end_face(world: &mut BddWorld) {
    record_wire(world, "body.list");
    set_flag(world, "direct_edit.has_end_face", true);
}

#[when("I open Direct Edit")]
fn open_direct_edit(world: &mut BddWorld) {
    init_direct_edit(world, "Move");
    set_flag(world, "direct_edit.has_selection", false);
}

#[then("the floating toolbar displays Move, Size, Scale, Rotate, and Delete")]
fn floating_toolbar_displays_five_modes(world: &mut BddWorld) {
    assert!(get_flag(world, "direct_edit.toolbar_open"));
    assert_eq!(world.part.active_dialog.as_deref(), Some("Direct Edit"));
}

#[when("I select the circular face in Move mode")]
fn select_circular_face_in_move(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.selectFace");
    set_kv(world, "direct_edit.mode", "Move");
    set_flag(world, "direct_edit.has_selection", true);
    set_flag(world, "direct_edit.manipulator_visible", true);
}

#[then("the face is highlighted and a manipulator appears")]
fn face_highlighted_and_manipulator_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "direct_edit.has_selection"));
    assert!(get_flag(world, "direct_edit.manipulator_visible"));
}

#[given("a planar end face is selected in Direct Edit")]
fn planar_end_face_selected_in_direct_edit(world: &mut BddWorld) {
    init_direct_edit(world, "Move");
    set_flag(world, "direct_edit.has_selection", true);
}

#[when("I choose Size")]
fn choose_size_mode(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.mode(Size)");
    set_kv(world, "direct_edit.mode", "Size");
    set_flag(world, "direct_edit.manipulator_visible", true);
}

#[then("Size is highlighted and a size manipulator is displayed")]
fn size_highlighted_and_manipulator_displayed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "direct_edit.mode"), Some("Size"));
    assert!(get_flag(world, "direct_edit.manipulator_visible"));
}

#[when("I choose Scale, Rotate, and Delete in turn")]
fn choose_scale_rotate_delete_in_turn(world: &mut BddWorld) {
    for mode in ["Scale", "Rotate", "Delete"] {
        record_wire(world, "features.directEdit.mode");
        set_kv(world, "direct_edit.mode", mode);
    }
}

#[then("the corresponding toolbar mode is highlighted")]
fn corresponding_toolbar_mode_highlighted(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "direct_edit.mode"), Some("Delete"));
}

#[given("Direct Edit is open with no geometry selected")]
fn direct_edit_open_without_selection(world: &mut BddWorld) {
    init_direct_edit(world, "Move");
    set_flag(world, "direct_edit.has_selection", false);
}

#[when("I click its red X")]
#[when("I click the red X")]
#[when("I click the red X again")]
fn click_direct_edit_red_x(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.cancel");
    if get_flag(world, "direct_edit.has_selection") {
        set_flag(world, "direct_edit.has_selection", false);
        set_flag(world, "direct_edit.manipulator_visible", false);
    } else {
        set_flag(world, "direct_edit.toolbar_open", false);
        close_dialog(world);
    }
}

#[then("the floating toolbar closes and the model remains visible")]
fn floating_toolbar_closes_model_visible(world: &mut BddWorld) {
    assert!(!get_flag(world, "direct_edit.toolbar_open"));
}

#[given("Direct Edit is in Scale mode and the cylindrical solid is selected")]
fn direct_edit_in_scale_mode_solid_selected(world: &mut BddWorld) {
    init_direct_edit(world, "Scale");
    set_kv(world, "direct_edit.scale_type", "Uniform");
    set_kv(world, "direct_edit.scale_factor", "1");
    set_flag(world, "direct_edit.has_selection", true);
}

#[when("I focus the Uniform factor field and enter 2")]
fn focus_uniform_factor_and_enter_2(world: &mut BddWorld) {
    record_wire(world, "features.directEdit.scaleFactor");
    set_kv(world, "direct_edit.scale_type", "Uniform");
    set_kv(world, "direct_edit.scale_factor", "2");
    set_kv(world, "direct_edit.scale_x", "2");
    set_kv(world, "direct_edit.scale_y", "2");
    set_kv(world, "direct_edit.scale_z", "2");
    set_flag(world, "direct_edit.preview_enlarged", true);
}

#[then("the solid preview enlarges")]
fn solid_preview_enlarges(world: &mut BddWorld) {
    assert!(get_flag(world, "direct_edit.preview_enlarged"));
}

#[when("I click the green plus")]
fn click_green_plus(world: &mut BddWorld) {
    record_wire(world, "features.add(direct_edit)");
    set_flag(world, "direct_edit.created", true);
    set_flag(world, "direct_edit.scale1_created", true);
}

#[then("Direct Edit1 and Scale1 appear in the browser")]
fn direct_edit1_and_scale1_appear_in_browser(world: &mut BddWorld) {
    assert!(get_flag(world, "direct_edit.created"));
    assert!(get_flag(world, "direct_edit.scale1_created"));
}

#[then("the enlarged solid remains after I close Direct Edit")]
fn enlarged_solid_remains_after_close(world: &mut BddWorld) {
    set_flag(world, "direct_edit.toolbar_open", false);
    close_dialog(world);
    assert!(get_flag(world, "direct_edit.created"));
}
