// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part C: text, project, align) black-box steps (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            audit::{
                collections::add_centred_patch,
                drawn_panels::{click_place, look_down_at},
            },
            eval::blackbox::ensure_cv_curve,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_degree, edge_poles, edge_samples, edge_spans,
                edge_spline,
            },
            nav_pick::view_pick::pick_place_with,
            shared::{
                add_named_feature, assert_live_ui_text, assert_min_features, create_cv_curve,
                exec_cmd, list_model_features, start_named_tool, submit_line_raw,
            },
            tool_picks::{keep_features, made},
            tool_windows::fill_tool,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const PROJECT_TANGENT: &str = "Project Tangent";
/// The ends of the curve that `ensure_cv_curve` makes (cm).
const SOURCE_ENDS: [Point3; 2] = [[0.0; 3], [10.0, 0.0, 0.0]];

fn closed_curve_count(world: &BddWorld) -> usize {
    let is_closed = |name: &str| {
        let poles = edge_poles(world, name, 0);
        distance(poles[0], poles[poles.len() - 1]) < 1e-6
    };
    let features = list_model_features(world);
    features.iter().filter(|f| is_closed(&f.name)).count()
}

fn edit_curve_c_id(world: &BddWorld) -> u64 {
    let features = list_model_features(world);
    features
        .iter()
        .find(|f| f.name == "EditCrvC")
        .or_else(|| features.last())
        .expect("curve feature EditCrvC")
        .id
}

#[when("I create a circle centred at 0 0 0 with radius 10 mm")]
#[when("I click a centre and type radius 10")]
fn when_create_circle_r10(world: &mut BddWorld) {
    add_named_feature(
        world,
        "keypointCurve",
        json!({
            "shape": "circle",
            "points": [[0.0, 0.0, 0.0]],
            "radius": "10 mm",
            "axis": [0.0, 0.0, 1.0]
        }),
        "CircleR10",
    );
}

#[then("a closed planar NURBS curve of radius 10 mm is created on the construction plane")]
#[then("a circle of radius 10 mm is created on the construction plane")]
fn then_circle_r10_created(world: &mut BddWorld) {
    assert_feature_healthy(world, "CircleR10");
}

#[then("the curve's end tangent lies in the surface's tangent plane and its curvature matches")]
fn then_curve_edit_c_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve's end tangent lies in the surface's tangent plane and its curvature matches",
    );
}

#[then("closed outline curves forming the letters A, B and C are created")]
fn then_closed_outline_curves_abc(world: &mut BddWorld) {
    // A has one inner contour, B has two, and C has none.
    assert_eq!(closed_curve_count(world), 6, "closed curves of the text");
}

#[then("two closed curves are created")]
fn then_two_closed_curves_created(world: &mut BddWorld) {
    assert_eq!(closed_curve_count(world), 2, "closed curves of the text");
}

#[then("a new curve lies 5 mm outside the original everywhere")]
fn then_offset_curve_5mm_created(world: &mut BddWorld) {
    assert_feature_healthy(world, "OffsetCurve5");
    assert_min_features(world, 2);
}

#[then("the result has degree 3, 4 spans and no multi-knots")]
fn then_rebuilt_curve_deg3_4spans(world: &mut BddWorld) {
    let name = "RebuiltCurve1";
    assert_feature_healthy(world, name);
    let shape = [edge_degree(world, name, 0), edge_spans(world, name, 0)];
    assert_eq!(shape, [3, 4], "degree and spans of {name:?}");
    assert_eq!(repeated_knots(world, name), 0, "repeated knots of {name:?}");
}

#[then("its start becomes B and its end becomes A")]
#[then("the curve's start and end are swapped and the arrow flips")]
fn then_curve_reversed(world: &mut BddWorld) {
    let [start, end] = SOURCE_ENDS;
    let found = edge_samples(world, &made(world), 0, 2);
    let gap = distance(found[0], end).max(distance(found[1], start));
    assert!(
        gap <= SAME_POINT_CM,
        "expected {end:?} to {start:?}, got {found:?}"
    );
}

#[given("the NURBS circle prompt")]
fn given_nurbs_circle_prompt(world: &mut BddWorld) {
    exec_cmd(world, "Surface.KeypointCurve");
}

#[given("a planar closed curve")]
#[given("a closed circle of radius 5 mm")]
#[given("a curve whose direction arrow points from A to B")]
#[given("a curve with its direction arrow shown")]
fn given_curve_edit_c_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "EditCrvC");
}

/// Number of the knots that come after an equal one between the two ends of the curve.
fn repeated_knots(world: &BddWorld, name: &str) -> usize {
    let spline = edge_spline(world, name, 0);
    let ends = usize::try_from(spline.degree).expect("a degree of zero or more") + 1;
    let knots = spline.knots.unwrap_or_default();
    let inner = &knots[ends..knots.len() - ends];
    inner
        .windows(2)
        .filter(|pair| pair[1] - pair[0] <= 1e-9)
        .count()
}

/// The knot in the middle has the multiplicity 2.
#[given("a curve with a multi-knot")]
fn given_curve_with_multi_knot(world: &mut BddWorld) {
    let args = json!({
        "points": [[0, 0, 0], [1, 2, 0], [3, 3, 0], [5, 3, 0], [7, 1, 0], [8, 2, 0]],
        "degree": 3,
        "knots": [0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0],
    });
    add_named_feature(world, "cvCurve", args, "EditCrvC");
    assert_eq!(repeated_knots(world, "EditCrvC"), 1);
}

#[when("I offset it by 5 mm outward")]
fn when_offset_5mm_outward(world: &mut BddWorld) {
    let id = edit_curve_c_id(world);
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "offset",
            "plane": "xy",
            "distance": "5 mm"
        }),
        "OffsetCurve5",
    );
}

#[when("I offset it inward by 6 mm")]
fn when_offset_inward_6mm(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "OFFSETCURVE -6");
}

#[then("the build fails per the common failure rule and the cusp is marked")]
fn then_build_fails_cusp_marked(world: &mut BddWorld) {
    assert_live_ui_text(world, "cusp");
}

#[given("a free curve whose end touches a surface")]
fn given_curve_end_on_surface(world: &mut BddWorld) {
    add_curve_above_surface(world, 0.0);
}

#[given("a curve ending 1 mm away from a surface")]
fn given_curve_end_away_from_surface(world: &mut BddWorld) {
    add_curve_above_surface(world, 0.1);
}

/// Add a flat surface, and a curve that ends `height` cm above its middle.
fn add_curve_above_surface(world: &mut BddWorld, height: f64) {
    add_centred_patch(world, "ProjTanSrf");
    let cvs = [
        [4.0, 0.0, height + 3.0],
        [3.0, 0.0, height + 3.0],
        [1.0, 0.0, height + 1.0],
        [0.0, 0.0, height],
    ];
    create_cv_curve(world, "ProjTanCrv", &cvs);
}

#[when("I project tangent at that end with curvature continuity")]
fn when_project_tangent_g2(world: &mut BddWorld) {
    start_named_tool(world, PROJECT_TANGENT);
}

#[when("I pick its end")]
fn when_pick_curve_end(world: &mut BddWorld) {
    pick_place_with(world, PROJECT_TANGENT, [0.0, 0.0, 0.1]);
}

#[when("I rebuild it to degree 3 with 4 spans")]
fn when_rebuild_deg3_4_spans(world: &mut BddWorld) {
    let id = edit_curve_c_id(world);
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id },
            "operation": "rebuild",
            "degree": 3,
            "spans": 4
        }),
        "RebuiltCurve1",
    );
}

/// The first click shows the arrow, which starts at the middle of the curve. The second click is on
/// the arrow.
#[when("I reverse it")]
#[when("I click the arrow")]
fn when_reverse_curve(world: &mut BddWorld) {
    let middle = edge_samples(world, "EditCrvC", 0, 3)[1];
    keep_features(world);
    start_named_tool(world, "Reverse Curve");
    look_down_at(world, middle);
    click_place(world, middle);
    expect::status(world, &["Click the arrow"]);
    click_place(world, middle);
}

#[when(regex = r#"^I create the text "([^"]+)" in a chosen system font$"#)]
#[when(regex = r#"^I create text "([^"]+)"$"#)]
fn when_create_text_in_font(world: &mut BddWorld, text: String) {
    fill_tool(world, "Text", &[("Text", &text)]);
}
