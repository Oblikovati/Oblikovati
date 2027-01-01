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

/// The one Work Point of the part, which has a good position.
fn work_point(world: &BddWorld) -> Point3 {
    let found = points(world);
    assert_eq!(found.len(), 1, "expected one Work Point, got {found:?}");
    assert!(found[0].healthy, "the point: {}", found[0].reason);
    let at = found[0].position.clone().expect("a position");
    at.try_into().expect("three coordinates")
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
    let [found, middle] = [work_point(world), middle_of_curve(world)];
    assert!(
        distance(found, middle) <= MIDDLE_CM,
        "expected the point at {middle:?} cm, got {found:?} cm"
    );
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

/// The point follows the curve to another place.
#[then("a reference point is placed on the curve and stays attached to it")]
fn then_point_stays_on_curve(world: &mut BddWorld) {
    assert_at_middle(world);
    let before = work_point(world);
    let moved: Vec<Point3> = edge_poles(world, CURVE, 0)
        .into_iter()
        .map(|[x, y, z]| [x, y + 2.0, z + 1.0])
        .collect();
    edit_arguments(world, CURVE, &json!({ "points": moved }));
    assert_at_middle(world);
    let step = distance(work_point(world), before);
    assert!(step > 2.0, "the point went {step} cm with the curve");
}

#[when("I delete the curve")]
fn when_delete_curve(world: &mut BddWorld) {
    let at = work_point(world);
    super::super::audit::notes::remember(world, LAST_PLACE, &at);
    click_ui_widget(world, CURVE);
    send_key(world, "Delete");
    expect::browser_rows(world, &[CURVE], false);
}

const LAST_PLACE: &str = "work-point-place";

#[then("the point remains as a free point at the same position")]
fn then_point_stays_free(world: &mut BddWorld) {
    let before = super::super::audit::notes::recall(world, LAST_PLACE);
    let found = work_point(world);
    assert!(
        distance(found, [before[0], before[1], before[2]]) <= SAME_POINT_CM,
        "expected the point at {before:?} cm, got {found:?} cm"
    );
}
