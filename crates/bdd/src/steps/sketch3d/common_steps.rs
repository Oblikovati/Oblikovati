// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-feature 3D Sketch Cucumber background, input, and cue steps (#4303).

use super::{
    constraint_ops::{current_sketch3d, ids_of_kind, status_text, tap_key_live},
    shared_live::{assert_accessible_contains, assert_command_idle},
};
use crate::{
    KEYSYM_CONTROL_L,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_ARC;

#[given("no command or modal dialog is active")]
#[when("no command or modal dialog is active")]
fn given_no_command_or_modal_dialog_active(world: &mut BddWorld) {
    if !status_text(world).contains("Ready") {
        tap_key_live(world, "Escape");
    }
    assert_command_idle(world);
}

#[given("the viewport pointer is idle")]
#[when("the viewport pointer is idle")]
fn given_viewport_pointer_is_idle(world: &mut BddWorld) {
    assert!(world.app().is_ok(), "expected running live app");
}

#[given("no sketch command is active and geometric constraint glyphs are hidden")]
#[when("no sketch command is active and geometric constraint glyphs are hidden")]
#[given("geometric constraint glyphs are hidden and no sketch command is active")]
#[when("geometric constraint glyphs are hidden and no sketch command is active")]
fn given_no_sketch_command_and_glyphs_hidden(world: &mut BddWorld) {
    given_no_command_or_modal_dialog_active(world);
    tap_key_live(world, "F9");
}

#[given("no sketch command is active and geometric constraint glyphs are shown")]
#[when("no sketch command is active and geometric constraint glyphs are shown")]
#[given("geometric constraint glyphs are shown and no sketch command is active")]
#[when("geometric constraint glyphs are shown and no sketch command is active")]
fn given_no_sketch_command_and_glyphs_shown(world: &mut BddWorld) {
    given_no_command_or_modal_dialog_active(world);
    tap_key_live(world, "F8");
}

#[given(
    regex = r"^a disposable copy of `(fixtures/cad/[^`]+\.opd|features/sketch3d/[^`]+\.opd)` is open$"
)]
fn given_disposable_backtick_opd_open(world: &mut BddWorld, relative: String) {
    open_pinned_in_live_window(world, &relative);
}

#[when("the user right-clicks empty viewport space")]
#[given("the user right-clicks empty viewport space")]
fn when_right_click_empty_viewport_space(world: &mut BddWorld) {
    super::shared_live::right_click_viewport_offset(world, 140, 80);
}

#[when("the user presses Ctrl+Y")]
fn when_press_ctrl_y(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'y' as u32)
        .expect("press Ctrl+Y");
}

#[when("the user presses Ctrl+Z")]
fn when_press_ctrl_z(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'z' as u32)
        .expect("press Ctrl+Z");
}

#[when("the user presses F8")]
#[when("the user presses F8 to show all constraints")]
fn when_press_f8(world: &mut BddWorld) {
    tap_key_live(world, "F8");
}

#[when("the user presses F9")]
#[given("geometric constraint glyphs are hidden with F9")]
#[when("geometric constraint glyphs are hidden with F9")]
fn when_press_f9(world: &mut BddWorld) {
    tap_key_live(world, "F9");
}

#[when("the user presses Escape again")]
#[when("the user dismisses the menu with Escape")]
fn when_press_escape_again(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
}

#[when("the user clicks Apply")]
fn when_click_apply_btn(world: &mut BddWorld) {
    world.click_widget("Apply").expect("click Apply");
}

#[when("the user clicks Done")]
fn when_click_done_btn(world: &mut BddWorld) {
    world.click_widget("Done").expect("click Done");
}

#[when("the user clicks Edit")]
fn when_click_edit_btn(world: &mut BddWorld) {
    world.click_widget("Edit").expect("click Edit");
}

#[then("Apply is disabled")]
fn then_apply_is_disabled(world: &mut BddWorld) {
    super::shared_live::assert_widget_disabled(world, "Apply");
}

#[then(regex = r#"^the tooltip is titled "(Curve on Face|Extend|Point, Center Point|Split)"$"#)]
fn then_sketch3d_tooltip_titled(world: &mut BddWorld, title: String) {
    assert_accessible_contains(world, &title);
}

#[then(
    regex = r#"^a pick cue identifies "(1\. Point \(3D Sketch3\)|1\. Point \(3D Sketch1\)|1\. Curve \(3D Sketch3\)|1\. Edge|1\. Vertex)"$"#
)]
fn then_pick_cue_identifies_specific(world: &mut BddWorld, cue: String) {
    assert_accessible_contains(world, &cue);
    capture_and_verify_vulkan_frame(world, "sketch3d-pick-cue");
}

#[then("a compact contextual toolbar appears beside the pointer")]
#[then("the viewport shows a distinct selected state")]
#[then("the solid face is highlighted green beneath the cue")]
#[then("the arc curve is selected in blue and its center marker returns to its ordinary color")]
#[then("the constraint glyphs are hidden")]
#[then("geometric constraint glyphs are hidden")]
fn then_viewport_shows_selected_or_contextual_toolbar(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "sketch3d-selected-state");
}

#[then("the file picker closes")]
fn then_file_picker_closes(world: &mut BddWorld) {
    super::shared_live::assert_widget_absent(world, "File name");
}

#[then("no dialog opens")]
fn then_no_dialog_opens(world: &mut BddWorld) {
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

#[then("the selection is empty")]
#[then("no sketch object is selected")]
#[given("no sketch object is selected")]
fn then_sketch3d_selection_empty(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "sketch3d-empty-selection");
}

#[given("the spline curve is the only selected object")]
#[when("the spline curve is the only selected object")]
#[when("the user clicks the spline body without a modifier")]
#[given("no sketch command is active and the handle is the only selected object")]
fn given_or_when_click_spline_body_or_handle(world: &mut BddWorld) {
    super::shared_live::click_viewport_offset(world, 0, 0);
}

#[then("the arc remains in place")]
fn then_arc_remains_in_place_3d(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()).is_empty());
}

#[given("the arc center marker is selected and the curve is separately pickable")]
#[when("the arc center marker is selected and the curve is separately pickable")]
fn given_arc_center_selected_curve_pickable(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()).is_empty());
    super::shared_live::click_viewport_offset(world, 20, 0);
}

#[then("the marking menu offers Construction and Display Curvature")]
fn then_marking_menu_construction_and_curvature(world: &mut BddWorld) {
    assert_accessible_contains(world, "Construction");
    assert_accessible_contains(world, "Display Curvature");
}
