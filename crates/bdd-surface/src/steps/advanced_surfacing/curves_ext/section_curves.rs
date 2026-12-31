// SPDX-License-Identifier: GPL-2.0-only
//! Sections of a surface and curves that a user draws on it (#4405).
//!
//! The application has no Dynamic Section or New Curve on Surface tool yet. Each step
//! starts the tool by its name, thus the failure names the tool that is not there.
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            edit_panel::set_open_choice,
            geometry_probe::{Point3, SAME_POINT_CM, body_edges, nearest_on_surface},
            shared::{add_named_feature, click_ui_widget, send_key, start_named_tool},
            tool_picks::{accept, begin, new_features, pick_at, pick_face_near},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const PANEL: &str = "CurvedPanel";
const LENGTH_CM: f64 = 9.0;
const STEP_CM: f64 = 1.0;
/// Four places in the plane of patch P1 of the fixture, in cm.
const DRAWN: [Point3; 4] = [
    [2.0, 2.0, 0.0],
    [4.0, 5.0, 0.0],
    [6.0, 4.0, 0.0],
    [8.0, 7.0, 0.0],
];

/// A panel with an arch along X and along Y, from the origin to 9 cm.
#[given("a curved panel")]
pub(super) fn given_curved_panel(world: &mut BddWorld) {
    let row = |y: f64, z: f64| {
        [
            [0.0, y, z],
            [3.0, y, z + 2.0],
            [6.0, y, z + 2.0],
            [LENGTH_CM, y, z],
        ]
    };
    let rows = [
        row(0.0, 0.0),
        row(3.0, 1.0),
        row(6.0, 1.0),
        row(LENGTH_CM, 0.0),
    ];
    add_named_feature(world, "networkSurface", json!({ "uCurves": rows }), PANEL);
}

#[when("I create contours perpendicular to X every 10 mm")]
fn when_create_contours(world: &mut BddWorld) {
    make_sections_along_x(world, ["0 mm", "90 mm"]);
}

/// Cut the panel each 10 mm between the two ends of `range`, across X.
///
/// # Example
/// `make_sections_along_x(world, ["0 mm", "90 mm"]);`
pub(super) fn make_sections_along_x(world: &mut BddWorld, range: [&str; 2]) {
    begin(world, "Contour");
    pick_face_near(world, "Surfaces", [4.5, 4.5, 2.0]);
    set_open_choice(world, "Direction Type", "X");
    set_open_choice(world, "Extent", "Range");
    fill_field(world, "Range Start", range[0]);
    fill_field(world, "Range End", range[1]);
    fill_field(world, "Step Size", "10 mm");
    accept(world);
}

#[given("a surface examined with 5 planes at step 10 and Persistent Sections on")]
fn given_persistent_sections(world: &mut BddWorld) {
    given_curved_panel(world);
    begin(world, "Dynamic Section");
    pick_face_near(world, "Surface", [4.5, 4.5, 2.0]);
    fill_field(world, "Number of Planes", "5");
    fill_field(world, "Step Size", "10 mm");
    click_ui_widget(world, "Persistent Sections");
}

#[when("I exit the tool")]
fn when_exit_tool(world: &mut BddWorld) {
    send_key(world, "Escape");
    expect::dialog_open(world, false);
}

/// X of each new curve, which is flat across X and lies on the panel; in rising order.
pub(super) fn section_places(world: &BddWorld) -> Vec<f64> {
    let made = new_features(world);
    let bodies = live_bodies(world).into_iter();
    let bodies = bodies.filter(|body| made.contains(&body.feature_name));
    let curves: Vec<_> = bodies.flat_map(|body| body_edges(world, body, 9)).collect();
    let place = |curve: &Vec<Point3>| {
        let x = curve[0][0];
        let is_flat = curve.iter().all(|at| (at[0] - x).abs() <= SAME_POINT_CM);
        assert!(is_flat, "expected a section across X, got {curve:?}");
        let (gap, _) = nearest_on_surface(world, PANEL, curve);
        assert!(
            gap <= SAME_POINT_CM,
            "the section at X {x} is {gap} cm from the panel"
        );
        x
    };
    let mut places: Vec<f64> = curves.iter().map(place).collect();
    places.sort_by(f64::total_cmp);
    places
}

fn assert_even_steps(places: &[f64]) {
    let is_step = |pair: &[f64]| (pair[1] - pair[0] - STEP_CM).abs() <= SAME_POINT_CM;
    assert!(
        places.windows(2).all(is_step),
        "expected steps of 1 cm, got {places:?}"
    );
}

/// A panel of 90 mm has at least 8 sections between its two sides.
#[then("curves-on-surface are created on the panel at 10 mm intervals along X")]
fn then_sections_each_10_mm(world: &mut BddWorld) {
    let places = section_places(world);
    assert_even_steps(&places);
    assert!(
        (8..=10).contains(&places.len()),
        "sections of the full panel: {places:?}"
    );
}

#[then("5 curves-on-surface remain")]
fn then_five_sections(world: &mut BddWorld) {
    let places = section_places(world);
    assert_even_steps(&places);
    assert_eq!(places.len(), 5, "sections at {places:?}");
}

#[given("New Curve on Surface is active with degree 3")]
fn given_new_curve_on_surface(world: &mut BddWorld) {
    begin(world, "New Curve on Surface");
    expect::field_value(world, "Degree", "3");
}

#[when("I pick patch P1 and click four points on it and finish")]
fn when_draw_on_patch(world: &mut BddWorld) {
    pick_face_near(world, "Surface", DRAWN[1]);
    for at in DRAWN {
        pick_at(world, "Points", at);
    }
    accept(world);
}

#[then("a curve-on-surface lies on P1 through those points")]
fn then_curve_through_points(world: &mut BddWorld) {
    let made = crate::steps::advanced_surfacing::tool_picks::made(world);
    let hit =
        crate::steps::advanced_surfacing::geometry_probe::nearest_on_edge(world, &made, 0, &DRAWN);
    let largest = hit.distances.iter().copied().fold(0.0, f64::max);
    // A click has the accuracy of one pixel of the view.
    assert!(
        largest <= 0.05,
        "the curve is {largest} cm from a clicked place"
    );
}

/// The trim takes the curve as its tool, and it then makes a surface with a smaller boundary.
#[then("it can be used as a trim boundary")]
fn then_curve_trims_patch(world: &mut BddWorld) {
    begin(world, "Surface.Trim");
    pick_face_near(world, "Surface", DRAWN[0]);
    pick_at(world, "Cutting Tool", DRAWN[1]);
    accept(world);
    assert_eq!(new_features(world).len(), 1, "the trimmed patch");
}

#[given("a Visual curve on surface")]
fn given_visual_curve(world: &mut BddWorld) {
    given_curved_panel(world);
    start_named_tool(world, "New Curve on Surface");
    click_ui_widget(world, "Visual");
}

#[when("I use it as a trim input")]
fn when_trim_with_visual_curve(world: &mut BddWorld) {
    begin(world, "Surface.Trim");
    pick_at(world, "Cutting Tool", DRAWN[1]);
}

/// The tool gives a reason, and OK stays unavailable.
#[then("it is rejected")]
fn then_visual_curve_rejected(world: &mut BddWorld) {
    expect::text_shown(world, &["visual"]);
    expect::widget_enabled(world, &["OK"], false);
}
