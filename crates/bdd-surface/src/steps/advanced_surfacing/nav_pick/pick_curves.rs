// SPDX-License-Identifier: GPL-2.0-only
//! Picks of curves and of the points of curves with the pointer (#4304, review of #4453).

use super::view_pick::{
    assert_drawn_picked, assert_only_edge, assert_picked, assert_points_picked, drag_places,
    pick_place_with,
};
use crate::input_actions::{KEYSYM_ALT_L, KEYSYM_RIGHT};
use crate::steps::advanced_surfacing::{
    audit::{
        collections::add_flat_patch,
        drawn_panels::{click_place, look_down_at},
    },
    domain_checks::create_keypoint_line,
    geometry_probe::{Point3, face_key},
    ops::trim_stages::{SECOND_TRIM, given_surface_trimmed_twice},
    shared::{add_named_feature, click_ui_widget, send_key, start_named_tool},
    tool_windows::enter,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const POINTED: &str = "PointCurve";
/// The curves go through these points in cm.
const PLACES: [Point3; 5] = [
    [0.0, 0.0, 0.0],
    [3.0, 2.0, 0.0],
    [6.0, 3.0, 0.0],
    [9.0, 2.0, 0.0],
    [12.0, 0.0, 0.0],
];
const VISUAL: &str = "HighlightCurve";
/// A place on the side X = 8 cm of the trimmed surface, and one on each other side.
const CLICKED_SIDE: Point3 = [8.0, 5.0, 0.0];
const OTHER_SIDES: [Point3; 3] = [[2.0, 5.0, 0.0], [5.0, 0.0, 0.0], [5.0, 10.0, 0.0]];
const CHAIN: [&str; 3] = ["Chain1", "Chain2", "Chain3"];
const AFTER_GAP: &str = "AfterGap";

/// Add a curve through the first `count` places, with a point at each of them.
fn add_pointed_curve(world: &mut BddWorld, count: usize) {
    let args = json!({ "points": PLACES[..count], "degree": 3 });
    add_named_feature(world, "editPointCurve", args, POINTED);
    look_down_at(world, PLACES[count / 2]);
}

#[given("a blend curve with three blend points")]
fn given_blend_curve_three(world: &mut BddWorld) {
    add_pointed_curve(world, 3);
}

#[given("a blend curve with four points")]
fn given_blend_curve_four(world: &mut BddWorld) {
    add_pointed_curve(world, 4);
}

#[given("a curve with five edit points, the second one picked")]
fn given_curve_five_edit_points(world: &mut BddWorld) {
    add_pointed_curve(world, 5);
    pick_place_with(world, "Pick Edit Point", PLACES[1]);
    assert_points_picked(world, &PLACES[1..2], &PLACES[2..]);
}

#[given("the last edit point of an open curve is picked")]
fn given_last_edit_point_picked(world: &mut BddWorld) {
    add_pointed_curve(world, 5);
    pick_place_with(world, "Pick Edit Point", PLACES[4]);
    assert_points_picked(world, &PLACES[4..], &PLACES[..4]);
}

#[given("a trim loop of four segments")]
fn given_trim_loop_four_segments(world: &mut BddWorld) {
    given_surface_trimmed_twice(world);
    look_down_at(world, [5.0, 5.0, 0.0]);
}

#[given("a patch with a geometry curve-on-surface and a visual highlight curve")]
fn given_patch_cos_and_visual_curve(world: &mut BddWorld) {
    add_flat_patch(world, "CurvePatch", [0.0, 10.0], [0.0, 10.0]);
    for (name, usage, across) in [("GeometryCurve", "geometry", 0.3), (VISUAL, "visual", 0.7)] {
        let surface = json!({ "referenceKey": face_key(world, "CurvePatch") });
        let places = [[0.2, across], [0.5, across], [0.8, across]];
        let args = json!({ "surface": surface, "uvPoints": places, "usage": usage });
        add_named_feature(world, "curveOnSurface", args, name);
    }
}

#[given("three tangent-continuous curves joined end to end")]
fn given_three_tangent_curves(world: &mut BddWorld) {
    for (index, name) in CHAIN.into_iter().enumerate() {
        let start = 4.0 * index as f64;
        create_keypoint_line(world, name, [start, 0.0, 0.0], [start + 4.0, 0.0, 0.0]);
    }
}

/// The gap between the two curves is 0.05 mm, thus the chain with the default gap stops there.
#[given("an active chain stopped at a 0.05 mm gap")]
fn given_active_chain_gap_005(world: &mut BddWorld) {
    create_keypoint_line(world, CHAIN[0], [0.0; 3], [4.0, 0.0, 0.0]);
    create_keypoint_line(world, AFTER_GAP, [4.005, 0.0, 0.0], [8.0, 0.0, 0.0]);
    pick_place_with(world, "Pick Chain", [2.0, 0.0, 0.0]);
    assert_picked(world, &CHAIN[..1]);
}

#[when("I pick the middle blend point")]
fn when_pick_middle_blend_point(world: &mut BddWorld) {
    pick_place_with(world, "Pick Blend Point", PLACES[1]);
}

#[when("I box two of them")]
fn when_box_two_blend_points(world: &mut BddWorld) {
    start_named_tool(world, "Pick Blend Point");
    // The panel is on the left, thus the curve must be on the right.
    look_down_at(world, [-2.0, 1.0, 0.0]);
    drag_places(world, [-1.0, 3.5, 0.0], [4.0, -1.0, 0.0]);
}

#[when("I step the pick forward with the arrow key while holding the modifier")]
fn when_step_edit_point_forward(world: &mut BddWorld) {
    let stepped = world.key_combo(&[KEYSYM_ALT_L], KEYSYM_RIGHT);
    stepped.unwrap_or_else(|e| panic!("press Alt and Right: {e}"));
}

#[when("I click one segment")]
fn when_click_one_cos_segment(world: &mut BddWorld) {
    start_named_tool(world, "Pick Curve on Surface");
    click_place(world, CLICKED_SIDE);
}

/// With the option "Geometry" off, the tool takes only visual curves. The box has both curves.
#[when("I pick with the option restricted to visual curves")]
fn when_pick_visual_curves_only(world: &mut BddWorld) {
    start_named_tool(world, "Pick Curve on Surface");
    click_ui_widget(world, "Geometry");
    // The panel is on the left, thus the patch must be on the right.
    look_down_at(world, [0.0, 5.0, 0.0]);
    drag_places(world, [1.0, 9.0, 0.0], [9.0, 1.0, 0.0]);
}

#[when("I pick chain on the first curve")]
fn when_pick_chain_first(world: &mut BddWorld) {
    pick_place_with(world, "Pick Chain", [2.0, 0.0, 0.0]);
}

#[when("I set Maximum Gap to 0.1 mm")]
fn when_set_max_gap_01(world: &mut BddWorld) {
    enter(world, "Maximum Gap G0", "0.1 mm");
}

/// An edit that a user can do on the picked point: Delete removes it from the curve.
#[then("the blend point is picked and can be edited")]
fn then_blend_point_picked(world: &mut BddWorld) {
    assert_points_picked(world, &PLACES[1..2], &[PLACES[0], PLACES[2]]);
    send_key(world, "Delete");
    assert_drawn_picked(world, PLACES[1], false);
}

#[then("those two blend points are picked")]
fn then_two_blend_points_picked(world: &mut BddWorld) {
    assert_points_picked(world, &PLACES[..2], &PLACES[2..4]);
}

#[then("the third edit point becomes picked instead")]
fn then_third_edit_point_picked(world: &mut BddWorld) {
    assert_points_picked(world, &PLACES[2..3], &[PLACES[1], PLACES[3]]);
}

#[then("the pick is unchanged")]
fn then_edit_point_unchanged(world: &mut BddWorld) {
    assert_points_picked(world, &PLACES[4..], &PLACES[..4]);
}

#[then("only that segment is picked")]
fn then_only_that_cos_segment(world: &mut BddWorld) {
    assert_only_edge(world, SECOND_TRIM, CLICKED_SIDE);
    assert_drawn_picked(world, CLICKED_SIDE, true);
    for side in OTHER_SIDES {
        assert_drawn_picked(world, side, false);
    }
}

#[then("only the visual highlight curve is picked")]
fn then_only_visual_highlight_picked(world: &mut BddWorld) {
    assert_picked(world, &[VISUAL]);
}

#[then("all three curves are picked")]
fn then_all_three_curves_picked(world: &mut BddWorld) {
    assert_picked(world, &CHAIN);
}

#[then("the chain extends across the gap")]
fn then_chain_extends_across_gap(world: &mut BddWorld) {
    assert_picked(world, &[CHAIN[0], AFTER_GAP]);
}
