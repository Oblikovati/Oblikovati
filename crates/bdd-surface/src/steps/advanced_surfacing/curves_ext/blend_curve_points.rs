// SPDX-License-Identifier: GPL-2.0-only
//! Blend Curve Add Points with real clicks in the view (#4405). A blend curve has a knot at each
//! of its blend points, thus the evaluated curve tells where the points are.

use crate::{
    steps::{
        advanced_surfacing::{
            audit::drawn_panels::{click_place, look_down_at},
            domain_checks::create_keypoint_line,
            drawn_marks::{assert_marks, remember_places},
            edit_panel::set_open_choice,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_samples, edge_spline, edit_arguments,
                eval_edge, largest, nearest_on_edge, points,
            },
            nav_pick::view_pick::assert_drawn_picked,
            shared::{add_named_feature, click_ui_widget},
            tool_windows::open_tool,
        },
        expect,
        sketch3d::shared_live::status_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::EDGE_EVAL_POINT;
use serde_json::json;

const TOOL: &str = "Blend Curve Add Points";
const EXTEND: &str = "Add blend points to the end of a blend curve";
const REMOVE: &str = "Remove the picked blend point";
const HIDE: &str = "Hide or show the blend points of a curve";
const CURVE: &str = "PointBlend";
/// A line from the inserted point, which shows after the reopen where the point was.
const MARKER: &str = "InsertedPlace";
const THREE: [Point3; 3] = [[0.0, 0.0, 0.0], [4.0, 2.0, 0.0], [8.0, 0.0, 0.0]];
const TWO: [Point3; 2] = [THREE[0], THREE[2]];
const BEYOND: Point3 = [11.0, 1.0, 0.0];
/// A click is at a whole pixel, and one pixel shows less than this length (cm).
const CLICK_CM: f64 = 0.1;
/// The largest change of a shape that stays the same: 0.01 mm.
const SAME_SHAPE_CM: f64 = 1e-3;

fn add_curve(world: &mut BddWorld, name: &str, through: &[Point3]) {
    let args = json!({ "points": through, "degree": 3 });
    add_named_feature(world, "editPointCurve", args, name);
}

/// The places of the blend points, in the order of the curve.
///
/// # Example
/// `let places = blend_points(world, "PointBlend");`
pub(super) fn blend_points(world: &BddWorld, name: &str) -> Vec<Point3> {
    let mut knots = edge_spline(world, name, 0).knots.unwrap_or_default();
    knots.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    points(eval_edge(world, name, 0, EDGE_EVAL_POINT, knots).points)
}

fn assert_blend_points(world: &BddWorld, wanted: &[Point3]) {
    let read = blend_points(world, CURVE);
    let is_same = read.len() == wanted.len()
        && read
            .iter()
            .zip(wanted)
            .all(|(a, b)| distance(*a, *b) < CLICK_CM);
    assert!(
        is_same,
        "blend points: expected {wanted:?} cm, got {read:?} cm, status {:?}",
        status_text(world)
    );
}

/// The place in the middle of the first span of the curve through `THREE`, which is symmetric.
fn middle_of_first_span(world: &BddWorld) -> Point3 {
    edge_samples(world, CURVE, 0, 5)[1]
}

/// Compare with a new curve through the points that the curve had at the start.
fn assert_original_shape(world: &mut BddWorld) {
    add_curve(world, "OriginalBlend", &THREE);
    let original = edge_samples(world, "OriginalBlend", 0, 41);
    let gap = largest(&nearest_on_edge(world, CURVE, 0, &original).distances);
    assert!(
        gap <= SAME_SHAPE_CM,
        "change of the shape: expected at most 0.001 cm, got {gap} cm"
    );
}

fn insert_in_first_span(world: &mut BddWorld) {
    let at = middle_of_first_span(world);
    open_tool(world, TOOL);
    // The panel covers the left side of the view.
    look_down_at(world, THREE[0]);
    click_place(world, at);
    assert_blend_points(world, &[THREE[0], at, THREE[1], THREE[2]]);
}

#[given("a blend curve with three blend points is present")]
#[given("a blend curve")]
fn given_three_points(world: &mut BddWorld) {
    add_curve(world, CURVE, &THREE);
    assert_blend_points(world, &THREE);
}

#[given("a blend curve with two points")]
fn given_two_points(world: &mut BddWorld) {
    add_curve(world, CURVE, &TWO);
    assert_blend_points(world, &TWO);
}

#[given("the blend curve's end point is active")]
fn given_active_end(world: &mut BddWorld) {
    given_three_points(world);
    open_tool(world, TOOL);
    set_open_choice(world, "Click", EXTEND);
    look_down_at(world, THREE[2]);
    click_place(world, THREE[2]);
    assert_drawn_picked(world, THREE[2], true);
}

#[given(
    "a blend curve with three blend points and a fourth point inserted between the first and the second"
)]
fn given_inserted_point(world: &mut BddWorld) {
    given_three_points(world);
    insert_in_first_span(world);
    let inserted = blend_points(world, CURVE)[1];
    create_keypoint_line(world, MARKER, inserted, BEYOND);
}

#[when("I add a blend point in the middle of a span")]
#[when("I insert a blend point in its interior")]
fn when_insert_point(world: &mut BddWorld) {
    insert_in_first_span(world);
}

#[when("I add a point beyond the end")]
fn when_add_beyond_end(world: &mut BddWorld) {
    click_place(world, BEYOND);
}

#[when("I remove one")]
fn when_remove_one(world: &mut BddWorld) {
    open_tool(world, TOOL);
    set_open_choice(world, "Click", REMOVE);
    look_down_at(world, THREE[1]);
    click_place(world, TWO[1]);
}

#[then("the curve gains a fourth blend point without changing shape until the point is moved")]
fn then_shape_changes_only_after_move(world: &mut BddWorld) {
    let mut through = blend_points(world, CURVE);
    assert_eq!(through.len(), 4, "blend points: {through:?}");
    assert_original_shape(world);
    through[1][1] += 1.0;
    edit_arguments(world, CURVE, &json!({ "points": through }));
    assert_blend_points(world, &through);
}

#[then("the blend curve is extended to the new point")]
fn then_curve_is_longer(world: &mut BddWorld) {
    assert_blend_points(world, &[THREE[0], THREE[1], THREE[2], BEYOND]);
    assert_drawn_picked(world, BEYOND, true);
}

#[then("the curve shape is unchanged within 0.01 mm")]
fn then_shape_is_unchanged(world: &mut BddWorld) {
    assert_original_shape(world);
}

#[then("the removal is refused")]
fn then_removal_is_refused(world: &mut BddWorld) {
    expect::status(
        world,
        &["refused: a blend curve must keep 2 blend points, got 1"],
    );
    assert_blend_points(world, &TWO);
}

#[then("the blend curve has four blend points in the same order")]
fn then_four_points_in_order(world: &mut BddWorld) {
    let marked = edge_samples(world, MARKER, 0, 2)[0];
    assert_blend_points(world, &[THREE[0], marked, THREE[1], THREE[2]]);
}

#[then("the inserted point is at the same position on the curve")]
fn then_inserted_point_stays(world: &mut BddWorld) {
    let [marked, read] = [
        edge_samples(world, MARKER, 0, 2)[0],
        blend_points(world, CURVE)[1],
    ];
    let gap = distance(marked, read);
    assert!(
        gap <= SAME_POINT_CM,
        "inserted point: expected {marked:?} cm, got {read:?} cm"
    );
    assert_original_shape(world);
}

/// Two blend points that the panel does not cover. The camera looks at the first one.
const SEEN: [Point3; 2] = [THREE[0], THREE[1]];

/// Open the tool that shows the blend points, and click the curve beside its points.
fn toggle_points(world: &mut BddWorld) {
    let beside = middle_of_first_span(world);
    set_open_choice(world, "Click", HIDE);
    look_down_at(world, SEEN[0]);
    click_place(world, beside);
}

/// The tool marks each blend point that is not hidden. The picture with the marks is kept, thus the
/// step knows that the view had them.
#[given("a blend curve whose blend points are hidden")]
fn given_hidden_points(world: &mut BddWorld) {
    given_three_points(world);
    open_tool(world, TOOL);
    remember_places(world, "shown points", &SEEN);
    toggle_points(world);
    expect::status(world, &["The blend points of the curve are hidden"]);
    assert_marks(world, "shown points", &SEEN, true);
    remember_places(world, "hidden points", &SEEN);
    click_ui_widget(world, "OK");
}

#[when("I start Pick Blend Point, pick one of its blend points and end the tool")]
fn when_pick_a_hidden_point(world: &mut BddWorld) {
    open_tool(world, "Pick Blend Point");
    look_down_at(world, SEEN[0]);
    click_place(world, SEEN[1]);
    assert_drawn_picked(world, SEEN[1], true);
    click_ui_widget(world, "OK");
    crate::steps::advanced_surfacing::shared::send_key(world, "Escape");
}

/// A second click shows the points again, thus the view could have shown them.
#[then("the blend points of that curve are not shown")]
#[then("the blend points of that curve are hidden again")]
fn then_points_are_hidden(world: &mut BddWorld) {
    open_tool(world, TOOL);
    assert_marks(world, "hidden points", &SEEN, false);
    toggle_points(world);
    expect::status(world, &["The blend points of the curve are shown"]);
    assert_marks(world, "shown points", &SEEN, false);
}
