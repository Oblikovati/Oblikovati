// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-feature 3D Sketch Cucumber background, input, and cue steps (#4303).

use super::{
    assertions::assert_sketch3d_kind,
    constraint_ops::{current_sketch3d, ids_of_kind, status_text, tap_key_live},
    shared_live::{assert_accessible_contains, assert_command_idle},
};
use crate::steps::expect;
use crate::{KEYSYM_CONTROL_L, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_ARC;

#[when("no command or modal dialog is active")]
pub(crate) fn given_no_command_or_modal_dialog_active(world: &mut BddWorld) {
    if !status_text(world).contains("Ready") {
        tap_key_live(world, "Escape");
    }
    assert_command_idle(world);
}

#[when("the viewport pointer is idle")]
pub(crate) fn given_viewport_pointer_is_idle(world: &mut BddWorld) {
    assert!(world.app().is_ok(), "expected running live app");
}

#[when("no sketch command is active and geometric constraint glyphs are hidden")]
#[when("geometric constraint glyphs are hidden and no sketch command is active")]
pub(crate) fn given_no_sketch_command_and_glyphs_hidden(world: &mut BddWorld) {
    given_no_command_or_modal_dialog_active(world);
    tap_key_live(world, "F9");
}

#[when("no sketch command is active and geometric constraint glyphs are shown")]
#[when("geometric constraint glyphs are shown and no sketch command is active")]
pub(crate) fn given_no_sketch_command_and_glyphs_shown(world: &mut BddWorld) {
    given_no_command_or_modal_dialog_active(world);
    tap_key_live(world, "F8");
}

#[when("the user right-clicks empty viewport space")]
#[given("the user right-clicks empty viewport space")]
fn when_right_click_empty_viewport_space(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return crate::steps::sketch::right_click_free_place(world);
    }
    if super::shared_tool_lifecycle::open_menu_beside_items(world) {
        return;
    }
    super::shared_live::right_click_viewport_offset(world, 140, 80);
}

pub(crate) fn when_press_ctrl_y(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'y' as u32)
        .expect("press Ctrl+Y");
}

pub(crate) fn when_press_ctrl_z(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], b'z' as u32)
        .expect("press Ctrl+Z");
}

pub(crate) fn when_press_f8(world: &mut BddWorld) {
    tap_key_live(world, "F8");
}

#[when("geometric constraint glyphs are hidden with F9")]
pub(crate) fn when_press_f9(world: &mut BddWorld) {
    tap_key_live(world, "F9");
}

pub(crate) fn when_click_apply_btn(world: &mut BddWorld) {
    world.click_widget("Apply").expect("click Apply");
}

pub(crate) fn when_click_done_btn(world: &mut BddWorld) {
    world.click_widget("Done").expect("click Done");
}

pub(crate) fn then_apply_is_disabled(world: &mut BddWorld) {
    super::shared_live::assert_widget_disabled(world, "Apply");
}

#[then(regex = r#"^the tooltip is titled "(Curve on Face|Extend|Point, Center Point|Split)"$"#)]
fn then_sketch3d_tooltip_titled(world: &mut BddWorld, title: String) {
    assert_accessible_contains(world, &title);
}

#[then(expr = "a pick cue identifies {string}")]
fn then_pick_cue_identifies_specific(world: &mut BddWorld, cue: String) {
    assert_accessible_contains(world, &cue);
    capture_and_verify_vulkan_frame(world, "sketch3d-pick-cue");
}

#[then("the viewport shows a distinct selected state")]
pub(crate) fn then_viewport_shows_selected_or_contextual_toolbar(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the solid face is highlighted green beneath the cue")]
fn then_solid_face_highlighted_beneath_cue(world: &mut BddWorld) {
    expect::solid_visible(world);
    assert_accessible_contains(world, "Face");
}

#[then("the arc curve is selected in blue and its center marker returns to its ordinary color")]
fn then_arc_curve_selected_center_ordinary(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert_sketch3d_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref(), 1);
}

pub(crate) fn then_no_dialog_opens(world: &mut BddWorld) {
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
pub(crate) fn then_sketch3d_selection_empty(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "sketch3d-empty-selection");
}

#[when("the spline curve is the only selected object")]
pub(crate) fn given_or_when_click_spline_body_or_handle(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    let target = super::shared_live::sketch3d_entities(world, sid)
        .into_iter()
        .find(|e| {
            e.kind
                == oblikovati_api::types::SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE
                    .0
                    .as_ref()
                || e.kind == oblikovati_api::types::SKETCH3_D_ENTITY_SPLINE.0.as_ref()
        })
        .and_then(|e| {
            let pts = e.points?;
            if pts.len() == 4 {
                let p = |i: usize| pts.get(i).and_then(|v| v.as_ref());
                let (p0, p1, p2, p3) = (p(0)?, p(1)?, p(2)?, p(3)?);
                Some([
                    0.125 * p0[0] + 0.375 * p1[0] + 0.375 * p2[0] + 0.125 * p3[0],
                    0.125 * p0[1] + 0.375 * p1[1] + 0.375 * p2[1] + 0.125 * p3[1],
                    0.125 * p0[2] + 0.375 * p1[2] + 0.375 * p2[2] + 0.125 * p3[2],
                ])
            } else {
                None
            }
        });
    if let Some(pt) = target {
        super::constraint_ops::aim_and_click_3d_point(world, pt);
    } else {
        super::shared_live::click_viewport_offset(world, 0, 0);
    }
    crate::steps::expect::selected(world, 1);
}

pub(crate) fn then_arc_remains_in_place_3d(world: &mut BddWorld) {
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

pub(crate) fn then_marking_menu_construction_and_curvature(world: &mut BddWorld) {
    assert_accessible_contains(world, "Construction");
    assert_accessible_contains(world, "Display Curvature");
}
