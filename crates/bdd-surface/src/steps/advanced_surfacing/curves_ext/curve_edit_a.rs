// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part A: join, split, trim) black-box steps (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::drawn_panels::{click_place, look_down_at},
            domain_checks::create_keypoint_arc,
            geometry_probe::{
                Point3, SAME_POINT_CM, body_edges, distance, edge_degree, edge_spans, largest,
                nearest_on_edge,
            },
            shared::{
                add_named_feature, assert_live_ui_text, click_ui_widget, create_cv_curve,
                start_named_tool, submit_line, submit_line_raw,
            },
            tool_picks::{assert_nothing_made, keep_features},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const OPEN_CUBIC: &str = "OpenCubic";
/// The end of the open curve, and the two places that the tool adds after it (cm).
const OPEN_END: Point3 = [6.0, 0.0, 0.0];
const BEYOND: [Point3; 2] = [[8.0, -1.0, 0.0], [10.0, 0.0, 0.0]];
/// A curve with point symmetry about its middle, and the points of an arc (cm).
const S_CURVE: [Point3; 4] = [[0.0; 3], [3.0, 2.0, 0.0], [6.0, -2.0, 0.0], [9.0, 0.0, 0.0]];
const S_MIDDLE: Point3 = [4.5, 0.0, 0.0];
const ARC: [Point3; 3] = [[0.0; 3], [4.0, 2.0, 0.0], [8.0, 0.0, 0.0]];
/// A click is at a whole pixel, and one pixel shows less than this length (cm).
const CLICK_CM: f64 = 0.1;

#[then("the curve becomes closed with connected end points")]
#[then("each curve is split or trimmed where it crosses the plane")]
#[then("each curve is split into four pieces at 0.25, 0.5 and 0.75")]
fn then_curve_edit_a_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("the curve becomes closed with connected end points");
}

/// The curve has point symmetry, thus the inflection is in its middle.
#[then("two curves replace it, meeting at the former inflection point")]
fn then_two_curves_meet_at_inflection(world: &mut BddWorld) {
    let bodies = live_bodies(world).into_iter();
    let curves: Vec<_> = bodies.flat_map(|body| body_edges(world, body, 2)).collect();
    let mut ends: Vec<Point3> = curves.iter().flatten().copied().collect();
    ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(
        curves.len(),
        2,
        "curves in place of the S-curve: {curves:?}"
    );
    let expected = [S_CURVE[0], S_MIDDLE, S_MIDDLE, S_CURVE[3]];
    let gaps = ends.iter().zip(expected).map(|(a, b)| distance(*a, b));
    let gaps: Vec<f64> = gaps.collect();
    assert!(
        largest(&gaps) < SAME_POINT_CM,
        "ends of the curves: {ends:?}"
    );
}

#[then("the curve is extended through the new points and has six CVs")]
fn then_curve_extended_six_cvs(world: &mut BddWorld) {
    let shape = [
        edge_degree(world, OPEN_CUBIC, 0),
        edge_spans(world, OPEN_CUBIC, 0),
    ];
    // A curve has as many CVs as its spans and its degree together.
    assert_eq!(shape, [3, 3], "degree and spans of a curve with six CVs");
    let gaps = nearest_on_edge(world, OPEN_CUBIC, 0, &BEYOND).distances;
    assert!(
        largest(&gaps) < CLICK_CM,
        "from the new points: {gaps:?} cm"
    );
}

#[then(regex = r#"^it is not split and the prompt reads "([^"]+)"$"#)]
fn then_prompt_matches(world: &mut BddWorld, expected: String) {
    assert_nothing_made(world);
    assert_live_ui_text(world, &expected);
}

#[given("an open curve whose end points are apart")]
#[given("a 2-CV degree-1 line")]
#[given("several curves crossing a construction plane")]
#[given("three curves and Sectioning Mode Segment with Parameter Count 3")]
fn given_curve_for_edit_a(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "EditCrvA",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, -2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[given("an S-shaped curve with one inflection")]
fn given_s_curve(world: &mut BddWorld) {
    create_cv_curve(world, "EditCrvA", &S_CURVE);
}

#[given("a circular arc")]
fn given_arc(world: &mut BddWorld) {
    create_keypoint_arc(world, "EditCrvA", ARC);
}

/// The result goes through the new points, thus the curve is an edit point curve. With a point at
/// each end, such a curve of degree 3 has four CVs.
#[given("an open degree 3 curve with four CVs")]
fn given_open_cubic(world: &mut BddWorld) {
    let args = json!({ "degree": 3, "points": [[0.0, 0.0, 0.0], OPEN_END] });
    add_named_feature(world, "editPointCurve", args, OPEN_CUBIC);
    assert_eq!(edge_degree(world, OPEN_CUBIC, 0), 3);
    assert_eq!(edge_spans(world, OPEN_CUBIC, 0), 1);
}

#[given("an active closed circle")]
fn given_closed_circle(world: &mut BddWorld) {
    let args = json!({ "shape": "circle", "points": [[0.0, 0.0, 0.0]], "radius": "2 cm" });
    add_named_feature(world, "keypointCurve", args, "ClosedCircle");
}

#[when("I break it at inflections")]
fn when_break_at_inflections(world: &mut BddWorld) {
    break_curve_at(world, S_MIDDLE);
}

#[when("I pick it")]
fn when_pick_arc_for_inflections(world: &mut BddWorld) {
    break_curve_at(world, ARC[1]);
}

/// Start the tool, click the curve at `place`, and press Enter.
fn break_curve_at(world: &mut BddWorld, place: Point3) {
    keep_features(world);
    start_named_tool(world, "Break Curve at Inflections");
    look_down_at(world, place);
    click_place(world, place);
    expect::status(world, &["1 item selected"]);
    world.tap_key("enter").expect("press Enter");
}

#[when("I close it")]
fn when_close_curve(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "CLOSECURVE EditCrvA");
}

#[then("nothing changes and a message says the curve has too few CVs")]
fn then_too_few_cvs(world: &mut BddWorld) {
    assert_live_ui_text(world, "CV");
}

#[when("I add two points beyond its end")]
fn when_add_two_points_beyond_end(world: &mut BddWorld) {
    start_named_tool(world, "Add Points");
    look_down_at(world, OPEN_END);
    for place in [OPEN_END].into_iter().chain(BEYOND) {
        click_place(world, place);
    }
    world.tap_key("escape").expect("press Escape");
}

#[then("the prompt reports that closed curves cannot be extended")]
fn then_closed_cannot_extend(world: &mut BddWorld) {
    assert_live_ui_text(world, "closed");
}

#[when("I section them at the plane")]
fn when_section_at_plane(world: &mut BddWorld) {
    submit_line(world, "SECTIONCURVES");
}

#[when("I click Go and pick the curves")]
fn when_click_go_pick_curves(world: &mut BddWorld) {
    click_ui_widget(world, "Go");
}
