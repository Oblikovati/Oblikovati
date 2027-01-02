// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation locator and measurement steps (#4304).

use crate::steps::advanced_surfacing::{
    audit::{
        collections::{add_centred_patch, add_flat_patch, add_level_patch, body_box},
        deviation_places::look_from_front,
        drawn_panels::{area_at, click_place, look_down_at, pixel_of},
        notes::{recall, remember},
    },
    domain_checks::create_keypoint_circle,
    eval_ext2::locators::{add_points, measure},
    geometry_probe::{Point3, edge_samples},
    label_drag::assert_leader,
    locator_text::{
        DEGREES, MM, assert_browser_row, assert_label_at, assert_value_shown, shown_with_unit,
    },
    shared::{add_named_feature, click_ui_widget, create_cv_curve, start_named_tool},
    tool_picks::{assert_nothing_made, keep_features},
    tool_windows::{fill_field, open_tool},
};
use crate::steps::{drawing::frame_probe::pictures_at, shell::live_controls::eventually};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const SIDES: [&str; 2] = ["CreaseSideA", "CreaseSideB"];
/// Middle in cm of the common edge of the two sides.
const ON_CREASE: Point3 = [5.0, 5.0, 0.0];
const NOTED: &str = "NotedSrf";
/// Place in cm of the annotation on the surface.
pub(crate) const NOTED_AT: Point3 = [2.0, 5.0, 0.0];
/// Distance in cm that the surface goes along X.
const MOVE_CM: f64 = 3.0;
const CIRCLE: &str = "SourceCircle";
/// Two places in cm on the shaded model.
const HOVERED: [Point3; 2] = [[-3.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
/// The place in cm where the drag leaves the second end.
const SHORTER: Point3 = [0.5, 0.0, 0.0];
const GAP_EDGES: [&str; 2] = ["GapSideA", "GapSideB"];

/// Add the first side flat, and the second one with a slope of `degrees` from the common edge.
fn add_crease(world: &mut BddWorld, degrees: f64) {
    add_flat_patch(world, SIDES[0], [0.0, 5.0], [0.0, 10.0]);
    let slope = degrees.to_radians().tan();
    let row = |y: f64| [5.0, 7.5, 10.0].map(|x| [x, y, (x - 5.0) * slope]);
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, SIDES[1]);
}

#[given(regex = r"^two (?:patches|surfaces) meeting at (?:a )?([0-9.]+) degrees?(?: crease)?$")]
fn given_two_patches_meeting_at_angle(world: &mut BddWorld, angle_deg: f64) {
    add_crease(world, angle_deg);
}

fn check_crease(world: &mut BddWorld) {
    measure(world, "Angular Deviation", &[ON_CREASE]);
}

#[when("I add an angular deviation locator on their shared edge")]
fn when_add_angular_deviation_locator(world: &mut BddWorld) {
    check_crease(world);
}

#[then(regex = r"^the locator reports about ([0-9.]+) degrees$")]
fn then_locator_reports_degrees(world: &mut BddWorld, expected_deg: f64) {
    assert_value_shown(world, expected_deg, DEGREES);
}

/// The scenario has no step that makes the locator, thus this step does it.
#[then(regex = r"^the samples are flagged red against the ([0-9.]+) degree threshold$")]
fn then_samples_flagged_red(world: &mut BddWorld, threshold_deg: f64) {
    check_crease(world);
    click_ui_widget(world, "OK");
    assert_browser_row(world, &format!("Angle Tolerance: {threshold_deg} deg"));
    assert_browser_row(world, "Too large at 20 of 20 stations");
    look_down_at(world, ON_CREASE);
    let area = area_at(world, ON_CREASE);
    let red = red_places(world, area);
    assert!(red > 0, "expected red samples at the edge, got none");
}

/// Number of places in `area` that are clearly red.
fn red_places(world: &mut BddWorld, area: [i16; 4]) -> usize {
    let colours = pictures_at(world, &[area], 40).remove(0);
    let is_red = |[red, green, blue]: &&[u8; 3]| *red > 150 && *green < 90 && *blue < 90;
    colours.iter().filter(is_red).count()
}

#[given("a surface")]
fn given_a_surface(world: &mut BddWorld) {
    add_flat_patch(world, NOTED, [0.0, 10.0], [0.0, 10.0]);
}

fn annotate(world: &mut BddWorld, text: &str) {
    measure(world, "Annotate", &[NOTED_AT]);
    fill_field(world, "Text", text);
    click_ui_widget(world, "OK");
}

#[when(regex = r#"^I annotate a point on it with "([^"]+)"$"#)]
fn when_annotate_point_on_surface(world: &mut BddWorld, text: String) {
    annotate(world, &text);
}

#[then(regex = r#"^a label reading "([^"]+)" is shown with a leader to the point$"#)]
fn then_label_reading_shown(world: &mut BddWorld, expected: String) {
    assert_label_at(world, &expected, NOTED_AT);
    assert_leader(world, NOTED_AT, [16, -16]);
}

/// Add a surface, and the annotation "datum A" on it at `NOTED_AT`.
///
/// # Example
/// `add_annotation(world);`
#[given("an annotation anchored on a surface")]
pub(crate) fn add_annotation(world: &mut BddWorld) {
    given_a_surface(world);
    annotate(world, "datum A");
}

#[when("I move the surface")]
fn when_move_the_surface(world: &mut BddWorld) {
    let args = json!({ "bodyIndex": 0, "translation": [MOVE_CM, 0.0, 0.0] });
    add_named_feature(world, "moveBody", args, "MovedSrf");
    let start = body_box(world, "MovedSrf")[0][0];
    assert!(
        (start - MOVE_CM).abs() < 1e-6,
        "surface starts at {start} cm"
    );
}

#[then("the leader start moves with it")]
fn then_leader_start_moves_with_it(world: &mut BddWorld) {
    let [x, y, z] = NOTED_AT;
    assert_label_at(world, "datum A", [x + MOVE_CM, y, z]);
    assert_leader(world, [x + MOVE_CM, y, z], [16, -16]);
}

#[given(regex = r"^a construction point ([0-9.]+) mm above a plane surface$")]
fn given_point_above_plane(world: &mut BddWorld, height_mm: f64) {
    given_a_surface(world);
    add_points(world, &[[5.0, 5.0, height_mm / 10.0]]);
}

/// The first click is on the point, and the second one on the surface away from the point.
#[when("I add a closest-point locator between them")]
fn when_add_closest_point_locator(world: &mut BddWorld) {
    measure(world, "Closest Point", &[[5.0, 5.0, 0.5], NOTED_AT]);
    click_ui_widget(world, "OK");
}

#[then(regex = r"^a locator displays ([0-9.]+) mm and marks the foot point on the surface$")]
fn then_locator_displays_distance_and_foot(world: &mut BddWorld, expected_mm: f64) {
    assert_value_shown(world, expected_mm, MM);
    assert_label_at(world, "mm", [5.0, 5.0, 0.0]);
}

#[given("the centre of a circle as source")]
fn given_centre_of_circle_as_source(world: &mut BddWorld) {
    create_keypoint_circle(world, CIRCLE, "20 mm");
    add_points(world, &[[0.0; 3]]);
}

#[when("I measure the closest point to the circle")]
fn when_measure_closest_point_to_circle(world: &mut BddWorld) {
    let on_circle = edge_samples(world, CIRCLE, 0, 9)[2];
    measure(world, "Closest Point", &[[0.0; 3], on_circle]);
}

/// Each point of the circle is 20 mm from its centre.
#[then("the label is marked with an asterisk")]
fn then_label_marked_with_asterisk(world: &mut BddWorld) {
    assert_value_shown(world, 20.0, MM);
    assert_label_at(world, " mm *", [0.0; 3]);
}

#[given("two nearly coincident curves")]
fn given_two_nearly_coincident_curves(world: &mut BddWorld) {
    let line = |z: f64| [0.0, 3.3, 6.6, 10.0].map(|x| [x, 0.0, z]);
    create_cv_curve(world, "DevCrvA01", &line(0.0));
    create_cv_curve(world, "DevCrvB01", &line(0.05));
}

#[when("I add a deviation locator")]
fn when_add_deviation_locator(world: &mut BddWorld) {
    start_named_tool(world, "Deviation");
    look_from_front(world, [5.0, 0.0, 0.0]);
    for height in [0.0, 0.05] {
        click_place(world, [5.0, 0.0, height]);
    }
}

/// Add two curves that are 0.5 mm apart, and a Deviation locator at their middle.
///
/// # Example
/// `add_curve_deviation(world);`
pub(crate) fn add_curve_deviation(world: &mut BddWorld) {
    given_two_nearly_coincident_curves(world);
    when_add_deviation_locator(world);
    assert_value_shown(world, 0.5, MM);
}

#[then("a locator displays the distance between the curves at the chosen location")]
fn then_locator_displays_curve_distance(world: &mut BddWorld) {
    // The second curve is 0.05 cm above the first one at each location.
    assert_value_shown(world, 0.5, MM);
}

#[given(regex = r"^a curve ([0-9.]+) mm above a surface$")]
fn given_curve_above_surface(world: &mut BddWorld, height_mm: f64) {
    add_centred_patch(world, "DeviationSrf");
    let height = height_mm / 10.0;
    let cvs = [-3.0, -1.0, 1.0, 3.0].map(|x| [x, 0.0, height]);
    create_cv_curve(world, "BaseCurve", &cvs);
}

#[when("I pick a point on the curve then the surface")]
fn when_pick_point_on_curve_then_surface(world: &mut BddWorld) {
    measure(world, "Deviation", &[[1.0, 0.0, 0.2], [1.0, 3.0, 0.0]]);
}

#[then(regex = r"^the deviation shows ([0-9.]+)$")]
fn then_deviation_shows(world: &mut BddWorld, expected: f64) {
    assert_value_shown(world, expected, MM);
}

/// Click the first place, and move the pointer to the second one.
#[when("I hover between two surface points with Dynamic Measurement")]
fn when_hover_dynamic_measurement(world: &mut BddWorld) {
    keep_features(world);
    measure(world, "Dynamic Measurement", &HOVERED[..1]);
    let [x, y] = pixel_of(world, HOVERED[1]);
    let moved = world.hover_at([x, y]);
    moved.unwrap_or_else(|e| panic!("hover at [{x}, {y}]: {e}"));
}

/// A pointer stops at a full pixel, thus the distance can differ by a small part.
fn assert_hovered_distance(world: &BddWorld) {
    let expected = 10.0 * (HOVERED[1][0] - HOVERED[0][0]);
    let shown = shown_with_unit(world, MM);
    let is_near = |value: &f64| (value - expected).abs() < 1.0;
    assert!(
        shown.iter().any(is_near),
        "expected {expected} mm, got {shown:?}"
    );
}

#[then("the distance between them is shown live and nothing is added to the scene")]
fn then_dynamic_distance_shown_nothing_added(world: &mut BddWorld) {
    assert_hovered_distance(world);
    assert_end_follows_drag(world);
    assert_nothing_made(world);
}

/// The second click keeps the ruler. Then a drag of its end along X makes it shorter.
fn assert_end_follows_drag(world: &mut BddWorld) {
    click_place(world, HOVERED[1]);
    let [from, to] = [HOVERED[1], SHORTER].map(|at| pixel_of(world, at));
    let dragged = world.drag_between(from, to, 8);
    dragged.unwrap_or_else(|e| panic!("drag from {from:?} to {to:?}: {e}"));
    let expected = 10.0 * (SHORTER[0] - HOVERED[0][0]);
    eventually("the length after the drag", || {
        let shown = shown_with_unit(world, MM);
        let is_near = |value: &f64| (value - expected).abs() < 1.0;
        let message = || format!("expected {expected} mm, got {shown:?}");
        shown.iter().any(is_near).then_some(()).ok_or_else(message)
    });
}

#[given("an anchored measurement between two surface points")]
fn given_anchored_measurement(world: &mut BddWorld) {
    add_centred_patch(world, "BasePatch");
    measure(world, "Dynamic Measurement", &HOVERED);
    assert_hovered_distance(world);
    let shown = shown_with_unit(world, MM);
    remember(world, "anchored-measurement", &shown);
}

#[then("the measurement remains with the same value")]
fn then_measurement_remains_same(world: &mut BddWorld) {
    assert_hovered_distance(world);
    let before = recall(world, "anchored-measurement");
    assert_eq!(shown_with_unit(world, MM), before, "lengths in the window");
}

/// The second panel starts `start` cm away from the first one, and it ends `end` cm away.
///
/// # Example
/// `add_panels_with_gap(world, [0.3, 0.4]);`
pub(crate) fn add_panels_with_gap(world: &mut BddWorld, [start, end]: [f64; 2]) {
    add_level_patch(world, GAP_EDGES[0], [[0.0, 10.0], [-5.0, 0.0]], 0.0);
    let row = |part: f64| {
        [0.0, 5.0, 10.0].map(|x| {
            let near = start + (end - start) * x / 10.0;
            [x, near + (5.0 - near) * part, 0.0]
        })
    };
    let args = json!({ "uCurves": [row(0.0), row(0.5), row(1.0)] });
    add_named_feature(world, "networkSurface", args, GAP_EDGES[1]);
}

#[given(regex = r"^two panels separated by a ([0-9.]+) to ([0-9.]+) mm gap$")]
fn given_two_panels_varying_gap(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    add_panels_with_gap(world, [min_mm / 10.0, max_mm / 10.0]);
}

/// Open the tool and click the two panels of `add_panels_with_gap`. The panel stays open.
///
/// # Example
/// `click_gap_sides(world);`
pub(crate) fn click_gap_sides(world: &mut BddWorld) {
    open_tool(world, "Gap Check");
    look_down_at(world, [5.0, 0.0, 0.0]);
    for y in [-3.0, 3.0] {
        click_place(world, [5.0, y, 0.0]);
    }
}

fn check_gap(world: &mut BddWorld) {
    click_gap_sides(world);
    click_ui_widget(world, "OK");
}

#[when("I add a gap check between them")]
fn when_add_gap_check(world: &mut BddWorld) {
    check_gap(world);
}

fn assert_gap(world: &BddWorld, [least, most]: [f64; 2]) {
    let shown = shown_with_unit(world, MM);
    for expected in [least, most] {
        let is_near = |value: &f64| (value - expected).abs() <= 0.05;
        assert!(
            shown.iter().any(is_near),
            "expected {expected} mm, got {shown:?}"
        );
    }
}

/// The gap is smallest at the start of the edge, and it is largest at its end.
#[then(
    regex = r"^a comb locator displays the gap along the edge with minimum about ([0-9.]+) mm and maximum about ([0-9.]+) mm$"
)]
fn then_comb_displays_gap_min_max(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    assert_gap(world, [min_mm, max_mm]);
    assert_label_at(world, "Min", [0.0; 3]);
    assert_label_at(world, "Max", [10.0, 0.0, 0.0]);
}

#[given(regex = r"^two edges ([0-9.]+) mm apart everywhere$")]
fn given_two_edges_uniform_gap(world: &mut BddWorld, gap_mm: f64) {
    add_panels_with_gap(world, [gap_mm / 10.0; 2]);
}

/// The scenario has no step that makes the locator, thus this step does it.
#[then(regex = r"^the gap check shows min ([0-9.]+) and max ([0-9.]+)$")]
fn then_gap_check_shows_exact(world: &mut BddWorld, min_mm: f64, max_mm: f64) {
    check_gap(world);
    assert_gap(world, [min_mm, max_mm]);
}
