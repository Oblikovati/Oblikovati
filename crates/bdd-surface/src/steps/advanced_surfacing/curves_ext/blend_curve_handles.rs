// SPDX-License-Identifier: GPL-2.0-only
//! Drags of the handles of Blend Curve Edit, the lowest degree of a blend curve, and the pick of a
//! shared blend point, with the pointer in the live window (#4405).

use crate::{
    a11y::A11yNode,
    steps::{
        advanced_surfacing::{
            audit::drawn_panels::{look_down_at, pixel_of},
            domain_checks::create_keypoint_line,
            edit_panel,
            eval_ext1::blend_constraints::SHARED,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_degree, edge_poles, edit_arguments,
                feature_id, minus,
            },
            nav_pick::view_pick::{assert_points_picked, drag_places, pick_place_with},
            selection_sets::choose_radio,
            shared::{add_named_feature, click_ui_widget, create_cv_curve},
            tool_picks::{accept, begin, made, pick_edge_near},
            tool_windows::open_tool,
        },
        expect,
        shell::live_controls::{eventually, nodes},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::{Value, json};
use std::time::Duration;

const RAIL: &str = "HandleRail";
const OTHER: &str = "HandleOther";
const BLEND: &str = "HandleBlend";
const RAIL_END: Point3 = [6.0, 0.0, 0.0];
/// The shortest tangent (cm): 0.01 mm.
const LEAST_CM: f64 = 0.001;
/// Distance in pixels from the grip of a tangent to the text with its length.
const LABEL_GAP: i16 = 8;

fn curve_of(world: &BddWorld, name: &str) -> Value {
    json!({ "featureId": feature_id(world, name) })
}

/// The blend starts at the end of a line along X.
#[given("a blend point attached to a curve")]
#[given("an active blend point")]
fn given_attached_point(world: &mut BddWorld) {
    create_keypoint_line(world, RAIL, [0.0; 3], RAIL_END);
    create_keypoint_line(world, OTHER, [12.0, 4.0, 0.0], [18.0, 4.0, 0.0]);
    let sides = json!({
        "curveA": curve_of(world, RAIL), "curveB": curve_of(world, OTHER),
        "atA": "end", "atB": "start", "continuityA": "g1", "continuityB": "g1"
    });
    add_named_feature(world, "blendCurve", sides, BLEND);
    open_tool(world, "Blend Curve Edit");
    // The panel is on the left, thus the curves must be on the right.
    look_down_at(world, [2.0, 2.0, 0.0]);
    std::thread::sleep(Duration::from_millis(500));
}

/// The pointer also goes 3 cm away from the line, thus only the attachment keeps the point there.
#[when("I drag its position handle")]
fn when_drag_position(world: &mut BddWorld) {
    drag_places(world, RAIL_END, [3.0, 3.0, 0.0]);
}

#[then("the point stays on the curve")]
fn then_point_on_curve(world: &mut BddWorld) {
    let [x, y, z] = edge_poles(world, BLEND, 0)[0];
    assert!(
        (x - 3.0).abs() < 0.1 && y.hypot(z) <= SAME_POINT_CM,
        "expected the point near 3, 0, 0 cm, got {x}, {y}, {z}"
    );
    // The point also follows the line afterwards.
    let moved = json!({ "points": [[0.0, 1.0, 0.0], [6.0, 1.0, 0.0]] });
    edit_arguments(world, RAIL, &moved);
    let follows = edge_poles(world, BLEND, 0)[0];
    let gap = distance(follows, [x, 1.0, 0.0]);
    assert!(gap <= SAME_POINT_CM, "expected y = 1 cm, got {follows:?}");
}

/// The text beside the grip of the tangent at the start.
fn tangent_text(world: &BddWorld) -> A11yNode {
    eventually("length of the tangent", || {
        let mut shown = nodes(world).into_iter();
        let text = shown.find(|node| node.name.starts_with("Tangent A "));
        text.ok_or_else(|| "expected a text \"Tangent A ... mm\" in the view".to_owned())
    })
}

#[when("I drag its tangent length handle past zero")]
fn when_drag_tangent(world: &mut BddWorld) {
    let [left, top, ..] = tangent_text(world).bounds.expect("bounds of the text");
    let grip = [left - LABEL_GAP, top - LABEL_GAP];
    let past = pixel_of(world, [2.0, 0.0, 0.0]);
    let dragged = world.drag_between(grip, [past[0], grip[1]], 8);
    dragged.unwrap_or_else(|e| panic!("drag from {grip:?} to {past:?}: {e}"));
    std::thread::sleep(Duration::from_millis(500));
}

#[then("the tangent length stays at 0.01 mm and direction is unchanged")]
fn then_tangent_is_shortest(world: &mut BddWorld) {
    let poles = edge_poles(world, BLEND, 0);
    let [x, y, z] = minus(poles[1], poles[0]);
    assert!(
        (x - LEAST_CM).abs() < 1e-6 && y.hypot(z) < 1e-6,
        "expected a tangent of {LEAST_CM} cm along X, got {x}, {y}, {z}"
    );
    expect::text_shown(world, &["Tangent A 0.010 mm"]);
}

#[given("a blend curve with G3 ends at degree 7")]
fn given_g3_ends(world: &mut BddWorld) {
    create_cv_curve(
        world,
        RAIL,
        &[[0.0; 3], [2.0, 1.0, 0.0], [4.0, 1.0, 0.0], RAIL_END],
    );
    let other = [
        [12.0, 3.0, 0.0],
        [14.0, 5.0, 0.0],
        [16.0, 5.0, 0.0],
        [18.0, 4.0, 0.0],
    ];
    create_cv_curve(world, OTHER, &other);
    let snap = |target, at| json!({ "target": target, "at": at, "continuity": "g3" });
    let args = json!({
        "points": [RAIL_END, other[0]],
        "degree": 7,
        "startSnap": snap(curve_of(world, RAIL), "end"),
        "endSnap": snap(curve_of(world, OTHER), "start")
    });
    add_named_feature(world, "editPointCurve", args, BLEND);
    assert_eq!(edge_degree(world, BLEND, 0), 7, "degree with G3 ends");
}

#[when("I set degree 3")]
fn when_set_degree_3(world: &mut BddWorld) {
    edit_panel::open(world, BLEND);
    choose_radio(world, "3");
    click_ui_widget(world, "OK");
}

#[then("the change is refused")]
fn then_change_refused(world: &mut BddWorld) {
    expect::text_shown(world, &["at least 7 for G3 at the start and G3 at the end"]);
    edit_panel::close_with(world, "Cancel");
    assert_eq!(edge_degree(world, BLEND, 0), 7, "degree after the refusal");
}

/// The panel keeps the continuity that it starts with.
#[when("I place a blend point on a curve end")]
fn when_place_on_curve_end(world: &mut BddWorld) {
    create_keypoint_line(world, RAIL, [0.0; 3], RAIL_END);
    create_keypoint_line(world, OTHER, [12.0, 4.0, 0.0], [18.0, 4.0, 0.0]);
    begin(world, "Surface.BlendCurve");
    for near in [[5.0, 0.0, 0.0], [13.0, 4.0, 0.0]] {
        pick_edge_near(world, "Curves", near);
    }
    accept(world);
}

#[then("that point has G1 continuity")]
fn then_point_is_g1(world: &mut BddWorld) {
    let blend = made(world);
    let poles = edge_poles(world, &blend, 0);
    let from_end = distance(poles[0], RAIL_END);
    assert!(from_end <= SAME_POINT_CM, "start at {:?} cm", poles[0]);
    let [x, y, z] = minus(poles[1], poles[0]);
    assert!(
        x > SAME_POINT_CM && y.hypot(z) < 1e-6,
        "expected a tangent along X, got {x}, {y}, {z}"
    );
    edit_panel::open(world, &blend);
    expect::field_value(world, "Continuity A", "G1");
}

#[when("I pick the shared blend point")]
fn when_pick_shared(world: &mut BddWorld) {
    pick_place_with(world, "Pick Blend Point", SHARED);
}

#[then("one blend point is picked")]
fn then_one_picked(world: &mut BddWorld) {
    assert_points_picked(world, &[SHARED], &[]);
}
