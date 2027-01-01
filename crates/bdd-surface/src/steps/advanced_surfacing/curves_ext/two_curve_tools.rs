// SPDX-License-Identifier: GPL-2.0-only
//! Combine Curves and Line Tangent: one new curve from two picked curves (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::reopened_surfaces::edit_last_feature,
            edit_panel::set_open_choice,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_degree, edge_samples, nearest_on_edge,
            },
            shared::{
                add_named_feature, click_ui_widget, create_cv_curve, list_model_features,
                start_named_tool,
            },
            tool_picks::{accept, assert_nothing_made, begin, made, pick_edge_near},
            tool_windows::set_checked,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const PLAN_CURVE: &str = "PlanCurve";
const ELEVATION_CURVE: &str = "ElevationCurve";
const COMBINED: &str = "CombinedCurve";
const FIRST_CIRCLE: &str = "FirstCircle";
const SECOND_CIRCLE: &str = "SecondCircle";
/// Center and radius in cm of the two circles beside each other.
const APART: [(Point3, f64); 2] = [([0.0; 3], 2.0), ([8.0, 1.0, 0.0], 3.0)];
/// The second circle is inside the first one.
const NESTED: [(Point3, f64); 2] = [([0.0; 3], 5.0), ([1.0, 0.0, 0.0], 2.0)];
/// Largest distance, in cm, between the new curve and its definition (0.01 mm).
const FIT_CM: f64 = 1e-3;

/// Make a planar plan curve (z = 0) and an elevation curve (y = 0) over two ranges of X.
fn create_plan_and_elevation(world: &mut BddWorld, plan: [f64; 2], elevation: [f64; 2]) {
    let at = |range: [f64; 2], part: f64| range[0] + (range[1] - range[0]) * part;
    let plan_cvs = [(0.0, 0.0), (0.3, 4.0), (0.7, -1.0), (1.0, 3.0)];
    let elevation_cvs = [(0.0, 0.0), (0.4, 3.0), (0.6, 1.0), (1.0, 4.0)];
    let plan_cvs = plan_cvs.map(|(part, y)| [at(plan, part), y, 0.0]);
    let elevation_cvs = elevation_cvs.map(|(part, z)| [at(elevation, part), 0.0, z]);
    create_cv_curve(world, PLAN_CURVE, &plan_cvs);
    create_cv_curve(world, ELEVATION_CURVE, &elevation_cvs);
}

#[given(
    "a plan-view curve on the XY plane and an elevation curve on the XZ plane spanning the same X range"
)]
fn given_plan_and_elevation_curves(world: &mut BddWorld) {
    create_plan_and_elevation(world, [0.0, 10.0], [0.0, 10.0]);
}

#[given(
    regex = r"^a plan curve spanning x ([0-9.]+)\.\.([0-9.]+) and an elevation curve spanning x ([0-9.]+)\.\.([0-9.]+)$"
)]
fn given_plan_and_elevation_ranges(world: &mut BddWorld, x0: f64, x1: f64, x2: f64, x3: f64) {
    create_plan_and_elevation(world, [x0, x1], [x2, x3]);
}

/// Start `tool`, and click the middle of each named curve in this order.
fn pick_two(world: &mut BddWorld, tool: &str, names: [&str; 2]) {
    begin(world, tool);
    for (field, name) in ["Curve", "Second Curve"].into_iter().zip(names) {
        let middle = edge_samples(world, name, 0, 9)[4];
        pick_edge_near(world, field, middle);
        expect::field_value(world, &format!("Picks of {field}"), name);
    }
}

#[when("I combine them")]
fn when_combine_curves(world: &mut BddWorld) {
    let features = list_model_features(world);
    if !features.iter().any(|feature| feature.name == PLAN_CURVE) {
        // Combine Surfaces uses the same words.
        return start_named_tool(world, "Combine Surfaces");
    }
    pick_two(world, "Combine Curves", [PLAN_CURVE, ELEVATION_CURVE]);
    click_ui_widget(world, "OK");
}

/// No accepted tool made a combined curve.
///
/// # Example
/// `assert_no_combined_curve(world);`
pub(crate) fn assert_no_combined_curve(world: &BddWorld) {
    let features = list_model_features(world);
    let is_combined = features.iter().any(|it| it.name.contains(COMBINED));
    assert!(!is_combined, "expected no combined curve, got {features:?}");
}

/// The view of `curve` along `axis` lies on the planar curve `name` and covers its full length.
fn assert_view_matches(world: &BddWorld, curve: &[Point3], axis: usize, name: &str) {
    let mut view = curve.to_vec();
    view.iter_mut().for_each(|p| p[axis] = 0.0);
    let hit = nearest_on_edge(world, name, 0, &view);
    let worst = hit.distances.iter().copied().fold(0.0, f64::max);
    assert!(
        worst <= FIT_CM,
        "view along axis {axis}: {worst} cm from {name}"
    );
    let mut params = hit.params;
    params.sort_by(f64::total_cmp);
    let (first, last) = (params[0], params[params.len() - 1]);
    assert!(
        first <= 1e-3 && last >= 1.0 - 1e-3,
        "view along axis {axis}: expected all of {name}, got {first}..{last}"
    );
}

#[then(
    "a 3D curve is created whose top view matches the plan curve and whose side view matches the elevation curve"
)]
fn then_combined_curve_matches_views(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    let curve = edge_samples(world, &made(world), 0, 41);
    assert_view_matches(world, &curve, 2, PLAN_CURVE);
    assert_view_matches(world, &curve, 1, ELEVATION_CURVE);
}

/// The elevation is the first curve, thus no list shows its usual option.
const DIRECTIONS: [(&str, &str); 2] = [
    ("Direction of Curve", "Y"),
    ("Direction of Second Curve", "Z"),
];

#[given(
    "a 3D curve combined from a plan curve and an elevation curve with Automatic Direction off and a direction set for each curve"
)]
fn given_combined_with_directions(world: &mut BddWorld) {
    given_plan_and_elevation_curves(world);
    pick_two(world, "Combine Curves", [ELEVATION_CURVE, PLAN_CURVE]);
    set_checked(world, "Automatic Direction", false);
    for (field, axis) in DIRECTIONS {
        reveal(world, field);
        set_open_choice(world, field, axis);
    }
    accept(world);
}

#[then("Edit Feature shows the same two input curves in the same order")]
fn then_same_input_curves(world: &mut BddWorld) {
    edit_last_feature(world);
    expect::field_value(world, "Picks of Curve", ELEVATION_CURVE);
    expect::field_value(world, "Picks of Second Curve", PLAN_CURVE);
}

#[then("it shows the same direction for each curve")]
fn then_same_directions(world: &mut BddWorld) {
    expect::widget_checked(world, &["Automatic Direction"], false);
    for (field, axis) in DIRECTIONS {
        reveal(world, field);
        expect::field_value(world, field, axis);
    }
}

fn create_circles(world: &mut BddWorld, circles: [(Point3, f64); 2]) {
    for (name, (center, radius)) in [FIRST_CIRCLE, SECOND_CIRCLE].into_iter().zip(circles) {
        let args = json!({
            "shape": "circle", "points": [center], "radius": format!("{radius} cm"),
            "axis": [0.0, 0.0, 1.0]
        });
        add_named_feature(world, "keypointCurve", args, name);
    }
}

#[given("two circles are present")]
fn given_two_circles(world: &mut BddWorld) {
    create_circles(world, APART);
}

#[given("one circle inside another")]
fn given_nested_circles(world: &mut BddWorld) {
    create_circles(world, NESTED);
}

#[when("I create a line tangent from the first circle to the second")]
fn when_create_tangent_between_circles(world: &mut BddWorld) {
    pick_two(world, "Line Tangent", [FIRST_CIRCLE, SECOND_CIRCLE]);
    accept(world);
}

#[when("I request a line tangent between them")]
fn when_request_tangent_nested(world: &mut BddWorld) {
    pick_two(world, "Line Tangent", [FIRST_CIRCLE, SECOND_CIRCLE]);
    click_ui_widget(world, "OK");
}

#[then("I am told no tangent exists")]
fn then_told_no_tangent_exists(world: &mut BddWorld) {
    expect::text_shown(world, &["no tangent exists"]);
    assert_nothing_made(world);
}

/// An end of the line is on the circle, and the line there is square to the radius.
fn assert_touches(ends: [Point3; 2], (center, radius): (Point3, f64)) {
    let [near, far] = ends.map(|end| distance(end, center));
    let length = distance(ends[0], ends[1]);
    let slack = length.hypot(radius) - far;
    assert!(
        (near - radius).abs() <= SAME_POINT_CM && slack.abs() <= SAME_POINT_CM,
        "the line {ends:?} does not touch the circle at {center:?} with the radius {radius} cm"
    );
}

#[then("a straight line touches both circles tangentially")]
fn then_line_touches_both(world: &mut BddWorld) {
    let line = made(world);
    assert_eq!(edge_degree(world, &line, 0), 1, "degree of a straight line");
    let ends = edge_samples(world, &line, 0, 2);
    assert_touches([ends[0], ends[1]], APART[0]);
    assert_touches([ends[1], ends[0]], APART[1]);
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNIT: (Point3, f64) = ([0.0; 3], 1.0);

    #[test]
    fn a_line_square_to_the_radius_touches_the_circle() {
        assert_touches([[0.0, 1.0, 0.0], [5.0, 1.0, 0.0]], UNIT);
    }

    #[test]
    #[should_panic(expected = "does not touch")]
    fn a_line_through_the_circle_does_not_touch_it() {
        assert_touches([[0.0, 1.0, 0.0], [5.0, 0.0, 0.0]], UNIT);
    }
}
