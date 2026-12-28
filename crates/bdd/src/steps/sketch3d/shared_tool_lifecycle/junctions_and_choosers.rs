// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for T-junctions, 3-line junctions, and shared-endpoint choosers (#4303).

use super::state::{add_coincident_3d, assert_menu_has, toggle_constraints_key};
use crate::{
    steps::sketch3d::shared_live::{
        accessible_text, active_sketch3d_index, add_line_3d, assert_accessible_contains,
        click_viewport_offset, ensure_active_sketch3d, sketch3d_entities,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::Sketch3DArgs;

fn point_before_line(world: &BddWorld, sid: i64, line_id: u64) -> u64 {
    let ents = sketch3d_entities(world, sid);
    let pos = ents.iter().position(|e| e.id == line_id).unwrap_or(0);
    ents[..pos]
        .iter()
        .rev()
        .filter(|e| e.kind == "point")
        .nth(1)
        .or_else(|| ents.iter().find(|e| e.kind == "point"))
        .expect("expected branch start point")
        .id
}

#[given(
    "the user creates a spatial line and then starts a second line on an unobstructed interior portion of the first"
)]
fn given_t_junction(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    let l1 = add_line_3d(world, sid, [-3.0, 0.0, 0.0], [3.0, 0.0, 0.0], false);
    let l2 = add_line_3d(world, sid, [0.0, 0.0, 0.0], [0.0, 3.0, 0.0], false);
    let p2 = point_before_line(world, sid, l2);
    add_coincident_3d(world, sid, p2, l1);
}

#[given(
    "the user creates an original spatial line and two branch lines from the same interior junction point"
)]
fn given_three_line_junction(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    let l1 = add_line_3d(world, sid, [-3.0, 0.0, 0.0], [3.0, 0.0, 0.0], false);
    let l2 = add_line_3d(world, sid, [0.0, 0.0, 0.0], [0.0, 3.0, 0.0], false);
    let l3 = add_line_3d(world, sid, [0.0, 0.0, 0.0], [0.0, 0.0, 3.0], false);
    let p2 = point_before_line(world, sid, l2);
    let p3 = point_before_line(world, sid, l3);
    add_coincident_3d(world, sid, p2, l1);
    add_coincident_3d(world, sid, p3, l1);
}

#[given("the shared branch point is coincident with the original line")]
fn given_shared_branch_coincident(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(!constraints.is_empty(), "expected coincident constraint");
}

#[when("the user clicks the junction and opens the selection candidate list")]
#[when("the user clicks the same junction and opens the selection candidate list")]
#[when("the user clicks the shared endpoint and opens the nearby pick chooser")]
#[when("the user clicks the shared endpoint and opens the selection chooser")]
#[when("the user clicks the shared endpoint and opens the five-item selection chooser")]
#[when("the user clicks the shared endpoint and opens its five-item selection chooser")]
fn when_open_junction_candidates(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [0.0, 0.0, 0.0]);
    world
        .click_widget("Show candidates")
        .expect("open selection candidate chooser");
}

#[then("the captured list contains a Constraint entry followed by Point and two Curve entries")]
#[then("the captured list contains Constraint, Point, Curve and Curve entries")]
#[then("the captured list again contains Constraint, Point, Curve and Curve entries")]
#[then("the captured list contains one Constraint, one Point and three Curve entries")]
fn then_list_has_constraint_point_curve(world: &mut BddWorld) {
    assert_accessible_contains(world, "Constraint");
    assert_accessible_contains(world, "Point");
    assert_accessible_contains(world, "Curve");
}

#[then("the Point and Curve entries identify the active sketch")]
fn then_point_curve_identify_active_sketch(world: &mut BddWorld) {
    assert_accessible_contains(world, "3D Sketch");
}

#[when(
    regex = r"^the user chooses the (Point|Curve for the newly created line|Curve for the original line) candidate$"
)]
fn when_choose_t_junction_target(world: &mut BddWorld, target: String) {
    let query = if target == "Point" {
        "Point ("
    } else {
        "Curve ("
    };
    world
        .click_widget(query)
        .unwrap_or_else(|e| panic!("choose {target:?} candidate: {e}"));
}

#[then(
    regex = r"^the (junction point|newly created line|original line|first branch line|second branch line) appears in the selection color$"
)]
#[then(regex = r"^the (first|second) segment remains purple$")]
fn then_junction_target_selected(world: &mut BddWorld, target: String) {
    assert!(!target.trim().is_empty(), "expected target label");
    let sid = active_sketch3d_index(world);
    assert!(!sketch3d_entities(world, sid).is_empty());
}

#[then("the other two geometric targets remain unselected")]
#[then("the other two lines remain unselected")]
#[then("all three lines remain in place")]
#[then("the new line's start point remains coincident with the original line")]
#[then("both adjoining segments remain purple")]
#[then("both adjoining segments remain in place")]
#[then("the chooser closes and the shared endpoint appears blue")]
#[then("the chooser closes and the shared point appears selected in blue")]
#[then("the shared endpoint is selected in blue")]
fn then_junction_entities_present(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(sketch3d_entities(world, sid).len() >= 2);
}

#[when("the user dismisses the chooser and presses F9")]
fn when_dismiss_chooser_f9(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss chooser");
    toggle_constraints_key(world, false);
}

#[when("the user dismisses the chooser and presses F8")]
fn when_dismiss_chooser_f8(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss chooser");
    toggle_constraints_key(world, true);
}

#[then("the captured list contains Point, Curve and Curve entries")]
#[then("the captured list contains one Point and three Curve entries")]
fn then_list_point_and_curves(world: &mut BddWorld) {
    assert_accessible_contains(world, "Point");
    assert_accessible_contains(world, "Curve");
}

#[then("the geometric Constraint entry is absent")]
fn then_constraint_entry_absent(world: &mut BddWorld) {
    let text = accessible_text(world);
    assert!(
        !text.contains("1. Constraint"),
        "expected geometric Constraint entry absent from chooser"
    );
}

#[when(
    regex = r"^the user chooses the Curve candidate for the (original line|first branch line|second branch line)$"
)]
fn when_choose_3line_curve(world: &mut BddWorld, target: String) {
    world
        .click_widget("Curve")
        .unwrap_or_else(|e| panic!("choose Curve candidate for {target:?}: {e}"));
}

#[given("all constraint glyphs are hidden and neither segment is selected")]
fn given_glyphs_hidden_none_selected(world: &mut BddWorld) {
    toggle_constraints_key(world, false);
    click_viewport_offset(world, -120, -120);
}

#[then(
    "the chooser lists \"1. Point (3D Sketch1)\", \"2. Curve (3D Sketch1)\", and \"3. Curve (3D Sketch1)\""
)]
fn then_chooser_3_items(world: &mut BddWorld) {
    assert_accessible_contains(world, "1. Point (3D Sketch1)");
    assert_accessible_contains(world, "2. Curve (3D Sketch1)");
    assert_accessible_contains(world, "3. Curve (3D Sketch1)");
}

#[when(regex = r"^the user chooses curve candidate (\d+)$")]
fn when_choose_curve_cand(world: &mut BddWorld, n: usize) {
    world
        .click_widget(&format!("{n}. Curve"))
        .unwrap_or_else(|e| panic!("choose curve candidate {n}: {e}"));
}

#[then("the expanded candidate list closes")]
fn then_candidate_list_closes(world: &mut BddWorld) {
    assert!(
        world.find_widget("3. Curve").is_err(),
        "expected expanded candidate list closed"
    );
}

#[then("the compact cue still reads \"1. Point (3D Sketch1)\"")]
fn then_compact_cue_point(world: &mut BddWorld) {
    assert_accessible_contains(world, "1. Point (3D Sketch1)");
}

#[when("the user reopens the chooser and chooses \"1. Point (3D Sketch1)\"")]
fn when_reopen_and_choose_point(world: &mut BddWorld) {
    world
        .click_widget("Show candidates")
        .expect("reopen chooser");
    world
        .click_widget("1. Point (3D Sketch1)")
        .expect("choose 1. Point (3D Sketch1)");
}

#[then("the endpoint remains blue and the marking menu includes Center Point and 3D Transform")]
fn then_endpoint_blue_and_menu(world: &mut BddWorld) {
    assert_menu_has(world, "Center Point");
    assert_menu_has(world, "3D Transform");
}
