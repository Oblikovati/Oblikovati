// SPDX-License-Identifier: GPL-2.0-only
//! Construction Vector, and Work Points on a curve (#4405).

use super::{
    project_curve::{VECTOR_OPTIONS, add_above, assert_below_source, project_along_object},
    project_inputs::{AXIS_ROW, GUIDE_DIRECTION, add_beside},
};
use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::close_with,
            eval::blackbox::ensure_cv_curve,
            geometry_probe::{
                Point3, SAME_POINT_CM, distance, edge_poles, edge_samples, edit_arguments,
            },
            shared::{click_ui_widget, send_key, start_named_tool, submit_line, submit_line_raw},
            tool_picks::{accept, begin, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::scroll_to,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{WorkAxisInfo, WorkPointInfo};
use serde_json::json;

const TOOL: &str = "Construction Vector";
const CURVE: &str = "BaseCurve";
/// The X of the three places on a line.
const LINE_MM: [f64; 3] = [0.0, 10.0, 20.0];
const LAST_PLACE: &str = "work-point-place";
const FREE_CM: Point3 = [10.0, 5.0, 0.0];
/// Number of samples of the curve for the middle of its length.
const SAMPLES: usize = 401;
/// Largest distance in cm between the point and the middle from the samples.
const MIDDLE_CM: f64 = 1e-3; // tol:display

fn open_tool(world: &mut BddWorld) {
    start_named_tool(world, TOOL);
    expect::panel_open(world, &["Construction Vector Options"], true);
}

fn place_text(place_mm: Point3) -> String {
    let [x, y, z] = place_mm;
    format!("{x} {y} {z}")
}

/// Type the start and the end in mm.
fn type_vector(world: &mut BddWorld, start: Point3, end: Point3) {
    open_tool(world);
    submit_line(world, &place_text(start));
    submit_line(world, &place_text(end));
    accept(world);
}

/// The axes that are not those of the part.
fn vectors(world: &BddWorld) -> Vec<WorkAxisInfo> {
    let client = world.client().expect("wire client");
    let listed = client.work_axes().list();
    let axes = listed.expect("workAxes.list").axes.unwrap_or_default();
    axes.into_iter().filter(|axis| !axis.is_origin).collect()
}

#[when("I create a vector from 0 0 0 toward 0 0 1")]
fn when_create_vector_z(world: &mut BddWorld) {
    type_vector(world, [0.0; 3], [0.0, 0.0, 1.0]);
}

#[when("I create a vector from 1 1 1 to 1 1 1")]
fn when_create_zero_vector(world: &mut BddWorld) {
    open_tool(world);
    submit_line(world, "1 1 1");
    let refused = submit_line_raw(world, "1 1 1");
    assert!(!refused.error.is_empty(), "expected a refusal");
}

/// A projection along the vector lands directly below its source.
#[then("a vector object pointing along Z is created and can be picked as a direction input")]
fn then_vector_along_z_is_an_input(world: &mut BddWorld) {
    let found = vectors(world);
    assert_eq!(found.len(), 1, "expected one vector, got {found:?}");
    assert_eq!(found[0].direction, Some(vec![0.0, 0.0, 1.0]));
    expect::browser_rows(world, &[AXIS_ROW], true);
    add_above(world);
    project_along_object(world);
    assert_below_source(world);
}

#[then(regex = r#"^no vector is created and the prompt reads "([^"]+)"$"#)]
fn then_no_vector_created_and_prompt(world: &mut BddWorld, prompt: String) {
    expect::text_shown(world, &[&prompt]);
    let found = vectors(world);
    assert!(found.is_empty(), "expected no vector, got {found:?}");
}

#[given("a curve projected onto a surface along a picked construction vector")]
fn given_projection_along_vector(world: &mut BddWorld) {
    add_beside(world);
    let start = [-70.0, -30.0, 0.0];
    let end = std::array::from_fn(|i| start[i] + 50.0 * GUIDE_DIRECTION[i]);
    type_vector(world, start, end);
    project_along_object(world);
}

/// The step before this one opened the panel of the projection.
#[then("the projection names that construction vector as its direction")]
fn then_projection_names_vector(world: &mut BddWorld) {
    expect::field_value(world, VECTOR_OPTIONS, "Picked");
    expect::field_value(world, "Vector", "1/1");
    let line = format!("Vector: {AXIS_ROW}");
    scroll_to(world, &line, -2);
    expect::text_shown(world, &[&line]);
    close_with(world, "Cancel");
}

fn points(world: &BddWorld) -> Vec<WorkPointInfo> {
    let client = world.client().expect("wire client");
    let listed = client.work_points().list();
    let points = listed.expect("workPoints.list").points.unwrap_or_default();
    points
        .into_iter()
        .filter(|point| !point.is_origin)
        .collect()
}

fn position(point: WorkPointInfo) -> Point3 {
    let at = point.position.expect("a position");
    at.try_into().expect("three coordinates")
}

/// The places in cm of the Work Points of the part, which must be good.
fn places(world: &BddWorld) -> Vec<Point3> {
    let place = |point: WorkPointInfo| {
        assert!(point.healthy, "the point: {}", point.reason);
        position(point)
    };
    points(world).into_iter().map(place).collect()
}

/// The place of the one Work Point of the part.
fn work_point(world: &BddWorld) -> Point3 {
    let found = places(world);
    assert_eq!(found.len(), 1, "expected one Work Point, got {found:?}");
    found[0]
}

/// The place in cm at the half of the length of the curve.
fn middle_of_curve(world: &BddWorld) -> Point3 {
    let places = edge_samples(world, CURVE, 0, SAMPLES);
    let steps: Vec<f64> = places.windows(2).map(|it| distance(it[0], it[1])).collect();
    let mut rest = steps.iter().sum::<f64>() / 2.0;
    for (pair, step) in places.windows(2).zip(steps) {
        if rest <= step {
            let part = rest / step;
            return std::array::from_fn(|i| pair[0][i] + part * (pair[1][i] - pair[0][i]));
        }
        rest -= step;
    }
    unreachable!("the half of the length is on the curve")
}

fn assert_at_middle(world: &BddWorld) {
    assert_near_middle(world, work_point(world));
}

fn assert_near_middle(world: &BddWorld, found: Point3) {
    let middle = middle_of_curve(world);
    assert!(
        distance(found, middle) <= MIDDLE_CM,
        "expected the point at {middle:?} cm, got {found:?} cm"
    );
}

#[given("Creation type 3 Pt")]
fn given_three_point_plane(world: &mut BddWorld) {
    for x in LINE_MM {
        begin(world, "WorkPoint.Coordinates");
        fill_field(world, "X", &format!("{x} mm"));
        accept(world);
    }
    begin(world, "WorkPlane.ThroughThreePoints");
}

#[when("I pick 0 0 0, 10 0 0 and 20 0 0")]
fn when_pick_points_on_a_line(world: &mut BddWorld) {
    let found = points(world);
    let at = |mm: f64| Some(vec![mm / 10.0, 0.0, 0.0]);
    let expected: Vec<_> = LINE_MM.into_iter().map(at).collect();
    let places: Vec<_> = found.iter().map(|point| point.position.clone()).collect();
    assert_eq!(places, expected);
    click_ui_widget(world, "Points");
    for point in found {
        let row = world.click_widget_with_role(&point.name, "tree item");
        row.unwrap_or_else(|e| panic!("click the row of {:?}: {e}", point.name));
    }
    click_ui_widget(world, "OK");
}

#[then(r#"no plane is created and the prompt reads "points are collinear""#)]
fn then_no_plane_on_a_line(world: &mut BddWorld) {
    expect::text_shown(world, &["points are collinear"]);
    let client = world.client().expect("wire client");
    let listed = client.work_planes().list().expect("workPlanes.list");
    let planes = listed.planes.unwrap_or_default();
    assert!(planes.iter().all(|plane| plane.is_origin), "{planes:?}");
}

#[given("a curve is present")]
fn given_curve_present(world: &mut BddWorld) {
    ensure_cv_curve(world, CURVE);
}

#[given("a Work Point attached to a curve")]
fn given_point_on_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, CURVE);
    when_create_point_at_middle(world);
    assert_at_middle(world);
}

#[when("I create a Work Point on the curve at its middle")]
fn when_create_point_at_middle(world: &mut BddWorld) {
    let places = edge_samples(world, CURVE, 0, 3);
    begin(world, "WorkPoint.FromGeometry");
    pick_edge_near(world, "Edges", places[1]);
    accept(world);
}

fn move_curve(world: &mut BddWorld) {
    let moved: Vec<Point3> = edge_poles(world, CURVE, 0)
        .into_iter()
        .map(|[x, y, z]| [x, y + 2.0, z + 1.0])
        .collect();
    edit_arguments(world, CURVE, &json!({ "points": moved }));
}

/// The point follows the curve to another place.
#[then("a reference point is placed on the curve and stays attached to it")]
fn then_point_stays_on_curve(world: &mut BddWorld) {
    assert_at_middle(world);
    let before = work_point(world);
    move_curve(world);
    assert_at_middle(world);
    let step = distance(work_point(world), before);
    assert!(step > 2.0, "the point went {step} cm with the curve");
}

#[given("a free Work Point at 100 50 0 and a Work Point attached to a curve")]
fn given_free_and_attached_points(world: &mut BddWorld) {
    given_point_on_curve(world);
    begin(world, "WorkPoint.Coordinates");
    for (field, value) in [("X", "100 mm"), ("Y", "50 mm"), ("Z", "0 mm")] {
        fill_field(world, field, value);
    }
    accept(world);
}

/// The attached point still follows its curve.
#[then("the free point is at 100 50 0 and the other point is still attached to the curve")]
fn then_points_keep_kinds(world: &mut BddWorld) {
    let found = places(world);
    assert_eq!(found.len(), 2, "expected two Work Points, got {found:?}");
    assert!(
        distance(found[1], FREE_CM) <= SAME_POINT_CM,
        "expected the free point at {FREE_CM:?} cm, got {found:?}"
    );
    assert_near_middle(world, found[0]);
    move_curve(world);
    let moved = places(world);
    assert_near_middle(world, moved[0]);
    assert!(distance(moved[0], found[0]) > 2.0, "{moved:?}");
    assert!(distance(moved[1], found[1]) <= SAME_POINT_CM, "{moved:?}");
}

#[when("I delete the curve")]
fn when_delete_curve(world: &mut BddWorld) {
    let at = work_point(world);
    super::super::audit::notes::remember(world, LAST_PLACE, &at);
    click_ui_widget(world, CURVE);
    send_key(world, "Delete");
    expect::dialog_open(world, true);
    click_ui_widget(world, "OK");
    expect::browser_rows(world, &[CURVE], false);
}

/// The point also tells which curve it lost.
#[then("the point remains as a free point at the same position")]
fn then_point_stays_free(world: &mut BddWorld) {
    let before = super::super::audit::notes::recall(world, LAST_PLACE);
    let [point] = points(world).try_into().expect("one Work Point");
    let tells_loss = !point.healthy && point.reason.contains(CURVE);
    assert!(tells_loss, "expected the lost {CURVE}, got {point:?}");
    let found = position(point);
    assert!(
        distance(found, [before[0], before[1], before[2]]) <= SAME_POINT_CM,
        "expected the point at {before:?} cm, got {found:?} cm"
    );
}