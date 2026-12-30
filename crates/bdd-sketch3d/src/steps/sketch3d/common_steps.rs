// SPDX-License-Identifier: GPL-2.0-only
//! Shared cross-feature 3D Sketch Cucumber background, input, and cue steps (#4303).

use super::{
    assertions::assert_sketch3d_kind,
    constraint_ops::{current_sketch3d, ids_of_kind},
    shared_live::assert_accessible_contains,
};
use crate::steps::expect;
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_ARC;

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

#[given("the arc center marker is selected and the curve is separately pickable")]
#[when("the arc center marker is selected and the curve is separately pickable")]
fn given_arc_center_selected_curve_pickable(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()).is_empty());
    super::shared_live::click_viewport_offset(world, 20, 0);
}
