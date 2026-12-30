// SPDX-License-Identifier: GPL-2.0-only
//! Bevel and Extrude of a curve along a path. The application has none of the two commands
//! (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::body_box,
            geometry_probe::{Point3, edit_first_scalar, nearest_on_surface},
            shared::{add_named_feature, click_ui_widget, create_cv_curve},
            surfaces_ext::faces::{assert_extent, edges_of, face_count},
            tool_picks::{accept, assert_nothing_made, begin, edge_near, made, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const BEVEL: &str = "Bevel";
const EXTRUDE: &str = "Extrude Along Path";
const PROFILE: &str = "ClosedProfile1";
const PATH: &str = "PathCrv";
/// Radius in cm of the circle that is extruded along the path.
const CIRCLE_CM: f64 = 1.0;

/// A closed square with sides of `side` cm. A curve of degree 1 keeps the corners sharp.
fn add_square_curve(world: &mut BddWorld, name: &str, side: f64) {
    let corners = [
        [0.0, 0.0],
        [side, 0.0],
        [side, side],
        [0.0, side],
        [0.0, 0.0],
    ];
    let points = corners.map(|[x, y]| [x, y, 0.0]);
    let args = json!({ "points": points, "degree": 1 });
    add_named_feature(world, "cvCurve", args, name);
}

#[given("a disposable scene contains a closed planar profile curve")]
#[given("a closed planar square curve")]
fn given_closed_planar_profile(world: &mut BddWorld) {
    add_square_curve(world, PROFILE, 10.0);
}

/// A circle of 0.5 mm has the radius of the corner everywhere, thus also at the bevel.
#[given("a closed curve with a 0.5 mm radius corner")]
fn given_tight_corner_curve(world: &mut BddWorld) {
    let circle = json!({ "shape": "circle", "points": [[0.0, 0.0, 0.0]], "radius": "0.5 mm" });
    add_named_feature(world, "keypointCurve", circle, PROFILE);
}

/// Open the bevel panel, pick the profile near `at`, and enter the `values`.
fn bevel_with(world: &mut BddWorld, at: Point3, values: &[(&str, &str)]) {
    begin(world, BEVEL);
    pick_edge_near(world, "Curves", at);
    for (field, value) in values {
        fill_field(world, field, value);
    }
}

#[when(
    "I apply Bevel with Sides Double, Corner Type Arc, width 2 mm, depth 2 mm and extrusion depth 10 mm with both caps"
)]
fn when_apply_bevel_double(world: &mut BddWorld) {
    let sizes = [
        ("Bevel Width", "2 mm"),
        ("Bevel Depth", "2 mm"),
        ("Extrusion Depth", "10 mm"),
    ];
    bevel_with(world, [5.0, 0.0, 0.0], &sizes);
    for option in ["Double", "Arc", "Cap Start", "Cap End"] {
        click_ui_widget(world, option);
    }
    accept(world);
}

/// The two bevels add their depth to the extrusion, and their width to each side of the profile.
#[then("bevel surfaces surround the profile on both sides with rounded corners and capped ends")]
fn then_bevel_surfaces_created(world: &mut BddWorld) {
    let bevel = made(world);
    let [low, high] = body_box(world, &bevel);
    assert!(
        (high[2] - low[2] - 1.4).abs() < 1e-3,
        "thickness of {low:?} to {high:?}"
    );
    assert_extent(world, &bevel, 0, [-0.2, 10.2]);
    let edges = edges_of(world, &bevel);
    let is_arc = |edge: &&Vec<Point3>| (edge[4][0] - (edge[0][0] + edge[8][0]) / 2.0).abs() > 1e-3;
    assert!(
        edges.iter().any(|edge| is_arc(&edge)),
        "expected rounded corners"
    );
    assert!(
        face_count(world, &bevel) >= 14,
        "expected 4 walls, 8 bevels and 2 caps"
    );
}

#[then("editing the profile curve afterwards does not change the bevel")]
fn then_bevel_no_history(world: &mut BddWorld) {
    let bevel = made(world);
    let before = body_box(world, &bevel);
    edit_first_scalar(world, PROFILE, "50 mm");
    assert_eq!(
        body_box(world, &bevel),
        before,
        "extent after the edit of the profile"
    );
}

#[when(regex = r"^I bevel with Double-sided on, Bevel Depth (\d+) and Extrusion Depth (\d+)$")]
fn when_bevel_double_thickness(world: &mut BddWorld, bevel: String, extrusion: String) {
    let sizes = [
        ("Bevel Depth", bevel.as_str()),
        ("Extrusion Depth", &extrusion),
    ];
    bevel_with(world, [5.0, 0.0, 0.0], &sizes);
    click_ui_widget(world, "Double-sided");
    accept(world);
}

#[then(regex = r"^the result is (\d+) mm thick along the extrusion direction$")]
fn then_bevel_thickness(world: &mut BddWorld, expected_mm: f64) {
    let [low, high] = body_box(world, &made(world));
    let thickness = (high[2] - low[2]) * 10.0;
    assert!(
        (thickness - expected_mm).abs() < 0.01,
        "expected {expected_mm} mm, got {thickness}"
    );
}

#[when("I bevel with Bevel Width 2")]
fn when_bevel_too_wide(world: &mut BddWorld) {
    bevel_with(world, [0.05, 0.0, 0.0], &[("Bevel Width", "2")]);
    click_ui_widget(world, "OK");
}

#[then("nothing is created and the prompt names the offending parameter")]
fn then_bevel_refused(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["Bevel Width"]);
}

#[given(
    "a disposable scene contains a circle profile and a curved path starting at the circle's centre"
)]
#[given("a circle in the XY plane and a quarter-arc path rising in Z")]
fn given_circle_and_curved_path(world: &mut BddWorld) {
    let circle = json!({ "shape": "circle", "points": [[0.0, 0.0, 0.0]], "radius": "10 mm" });
    add_named_feature(world, "keypointCurve", circle, "CircleProf");
    // The control vertices of a quarter circle with a radius of 10 cm from Z to X.
    let arc = [
        [0.0; 3],
        [0.0, 0.0, 5.523],
        [4.477, 0.0, 10.0],
        [10.0, 0.0, 10.0],
    ];
    create_cv_curve(world, PATH, &arc);
}

/// Open the panel, pick the profile near `profile` and the path near `path`.
fn pick_profile_and_path(world: &mut BddWorld, profile: Point3, path: Point3) {
    begin(world, EXTRUDE);
    pick_edge_near(world, "Profile", profile);
    pick_edge_near(world, "Path", path);
}

fn pick_circle_and_arc(world: &mut BddWorld) {
    pick_profile_and_path(world, [0.0, CIRCLE_CM, 0.0], [6.0, 0.0, 9.0]);
}

#[when("I extrude the circle along the path with Style Tube and Cap Both")]
fn when_extrude_tube_cap_both(world: &mut BddWorld) {
    pick_circle_and_arc(world);
    click_ui_widget(world, "Tube");
    click_ui_widget(world, "Cap Both");
    accept(world);
}

/// All points of a tube have the radius of the circle as their distance to the path.
#[then("a tubular surface follows the path with capping surfaces at both ends")]
fn then_tube_and_caps(world: &mut BddWorld) {
    let tube = made(world);
    assert_eq!(face_count(world, &tube), 3, "one tube and two caps");
    let path = edge_near(world, [6.0, 0.0, 9.0]);
    let (gap, _) = nearest_on_surface(world, &tube, &path);
    assert!(
        (gap - CIRCLE_CM).abs() < 0.01,
        "the path is {gap} cm from the tube"
    );
}

#[when("I extrude with Style Flat")]
fn when_extrude_flat(world: &mut BddWorld) {
    pick_circle_and_arc(world);
    click_ui_widget(world, "Flat");
    accept(world);
}

/// The end sections are edges of the surface. A section that turned with the path is not level.
#[then("every section of the surface is parallel to the XY plane")]
fn then_every_section_parallel_xy(world: &mut BddWorld) {
    let level = |edge: &Vec<Point3>| edge.iter().all(|at| (at[2] - edge[0][2]).abs() < 1e-3);
    let edges = edges_of(world, &made(world));
    let count = edges.iter().filter(|edge| level(edge)).count();
    assert!(
        count >= 2,
        "expected a level section at each end, got {edges:?}"
    );
}

#[given("an open arc profile and a straight path")]
fn given_open_arc_straight_path(world: &mut BddWorld) {
    let arc = [[0.0; 3], [2.0, 2.0, 0.0], [4.0, 2.0, 0.0], [6.0, 0.0, 0.0]];
    create_cv_curve(world, "OpenArc", &arc);
    // The path leans a little, because a line along Z is one point for a camera that looks down.
    let line = [
        [0.0; 3],
        [-1.0, 0.0, 3.0],
        [-2.0, 0.0, 6.0],
        [-3.0, 0.0, 9.0],
    ];
    create_cv_curve(world, PATH, &line);
}

#[when("I extrude with Cap Both")]
fn when_extrude_open_cap_both(world: &mut BddWorld) {
    pick_profile_and_path(world, [3.0, 1.5, 0.0], [-1.5, 0.0, 4.5]);
    click_ui_widget(world, "Cap Both");
    accept(world);
}

#[then("the surface is created without caps and a warning is shown")]
fn then_open_extrude_no_caps_warning(world: &mut BddWorld) {
    assert_eq!(face_count(world, &made(world)), 1, "surfaces without a cap");
    expect::status(world, &["cap", "open"]);
}
