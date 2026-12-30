// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-feature 3D Sketch Cucumber background, input, and cue steps (#4303).

use crate::input_actions::KEYSYM_CONTROL_L;
use crate::steps::shell::live_shell::capture_and_verify_vulkan_frame;
use crate::steps::sketch3d::constraint_ops::{current_sketch3d, ids_of_kind, tap_key_live};
use crate::steps::sketch3d::shared_live::{
    assert_accessible_contains, assert_command_idle, status_text,
};
use crate::world::BddWorld;
use cucumber::{given, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_ARC;

#[when("no command or modal dialog is active")]
pub fn given_no_command_or_modal_dialog_active(world: &mut BddWorld) {
    if !status_text(world).contains("Ready") {
        tap_key_live(world, "Escape");
    }
    assert_command_idle(world);
}

#[when("the viewport pointer is idle")]
pub fn given_viewport_pointer_is_idle(world: &mut BddWorld) {
    assert!(world.app().is_ok(), "expected running live app");
}

#[when("no sketch command is active and geometric constraint glyphs are hidden")]
#[when("geometric constraint glyphs are hidden and no sketch command is active")]
pub fn given_no_sketch_command_and_glyphs_hidden(world: &mut BddWorld) {
    given_no_command_or_modal_dialog_active(world);
    tap_key_live(world, "F9");
}

#[when("no sketch command is active and geometric constraint glyphs are shown")]
#[when("geometric constraint glyphs are shown and no sketch command is active")]
pub fn given_no_sketch_command_and_glyphs_shown(world: &mut BddWorld) {
    given_no_command_or_modal_dialog_active(world);
    tap_key_live(world, "F8");
}

pub fn when_press_ctrl_y(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'y' as u32)
        .expect("press Ctrl+Y");
}

pub fn when_press_ctrl_z(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'z' as u32)
        .expect("press Ctrl+Z");
}

pub fn when_press_f8(world: &mut BddWorld) {
    tap_key_live(world, "F8");
}

#[when("geometric constraint glyphs are hidden with F9")]
pub fn when_press_f9(world: &mut BddWorld) {
    tap_key_live(world, "F9");
}

pub fn when_click_apply_btn(world: &mut BddWorld) {
    world.click_widget("Apply").expect("click Apply");
}

pub fn when_click_done_btn(world: &mut BddWorld) {
    world.click_widget("Done").expect("click Done");
}

pub fn then_apply_is_disabled(world: &mut BddWorld) {
    super::shared_live::assert_widget_disabled(world, "Apply");
}

pub fn then_no_dialog_opens(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let dialogs: Vec<&str> = nodes
        .iter()
        .filter(|n| n.role == "dialog")
        .map(|n| n.name.as_str())
        .collect();
    assert!(
        dialogs.is_empty(),
        "expected no open dialog, got dialogs {dialogs:?}"
    );
}

#[given("no sketch object is selected")]
pub fn then_sketch3d_selection_empty(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "sketch3d-empty-selection");
}

pub fn then_arc_remains_in_place_3d(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()).is_empty());
}

pub fn then_marking_menu_construction_and_curvature(world: &mut BddWorld) {
    assert_accessible_contains(world, "Construction");
    assert_accessible_contains(world, "Display Curvature");
}
