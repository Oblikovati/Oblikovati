// SPDX-License-Identifier: GPL-2.0-only
//! Rebuild Curve with its rebuild types (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel,
            geometry_probe::{
                Point3, edge_key, edge_samples, edge_spans, edge_spline, largest, nearest_on_edge,
            },
            shared::{add_named_feature, create_cv_curve, ensure_part_doc},
            tool_picks::{accept, begin, made, pick_edge_near},
            tool_windows::fill_field,
        },
        drawing::frame_probe::red_pixels_of_widget,
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const WAVY: &str = "WavyCurve";
const REFERENCE: &str = "KnotReference";
const SOURCE: &str = "RebuildSource";
const REBUILT: &str = "MatchedCurve";
const PLACES: usize = 101;
const TOLERANCE_CM: f64 = 0.001;
/// The start of the text about a curve that is too far from its source.
const FAULT: &str = "Deviation ";
const DEVIATION_MM: f64 = 0.01; // tol:display
/// A text has more pixels of its color than the border of a field.
const RED_PIXELS: usize = 50;

/// A wave of 1 cm with `count` CVs at each 5 mm.
fn add_wave(world: &mut BddWorld, name: &str, count: i32, y: f64) {
    let point = |step: i32| -> Point3 {
        let x = 0.5 * f64::from(step);
        [x, y + x.sin(), 0.0]
    };
    create_cv_curve(world, name, &(0..count).map(point).collect::<Vec<_>>());
}

#[given("a wavy curve and Curvature rebuild with Max Spans 2 and Tolerance 0.01")]
fn given_curvature_rebuild(world: &mut BddWorld) {
    ensure_part_doc(world);
    add_wave(world, WAVY, 24, 0.0);
    begin(world, "Rebuild Curve");
    let places = edge_samples(world, WAVY, 0, PLACES);
    pick_edge_near(world, "Curve", places[PLACES / 2]);
    edit_panel::set_open_choice(world, "Rebuild Type", "Curvature");
    fill_field(world, "Max Spans", "2");
    fill_field(world, "Tolerance", "0.01 mm");
}

#[when("I update")]
fn when_update_rebuild(world: &mut BddWorld) {
    accept(world);
}

/// The curve is there although it is too far from its source, and the panel tells it in red.
#[then("a curve is built and the prompt shows the actual deviation in red")]
fn then_built_with_red_deviation(world: &mut BddWorld) {
    let rebuilt = made(world);
    assert!(edge_spans(world, &rebuilt, 0) <= 2, "spans of {rebuilt:?}");
    let places = edge_samples(world, &rebuilt, 0, PLACES);
    let far = largest(&nearest_on_edge(world, WAVY, 0, &places).distances);
    assert!(far > TOLERANCE_CM, "deviation of {far} cm");
    edit_panel::open(world, &rebuilt);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let fault = nodes.into_iter().map(|node| node.name);
    let fault = fault.into_iter().find(|name| name.starts_with(FAULT));
    let fault = fault.unwrap_or_else(|| panic!("no text {FAULT:?} in the panel"));
    let shown = fault[FAULT.len()..].split_whitespace().next();
    let shown: f64 = shown
        .and_then(|text| text.parse().ok())
        .expect("a distance in mm");
    // The nearest of the places is not at the largest distance, thus the panel can have more.
    let measured = 10.0 * far;
    let is_near = shown >= measured - DEVIATION_MM && shown <= 1.5 * measured;
    assert!(
        is_near,
        "{fault:?}: the curve is {measured} mm from its source"
    );
    let red = red_pixels_of_widget(world, &fault);
    assert!(red > RED_PIXELS, "{red} red pixels in {fault:?}");
    edit_panel::close_with(world, "Cancel");
}

/// The source and the reference have different knots, thus the result shows which ones it has.
pub(crate) fn add_matched_curve(world: &mut BddWorld) {
    ensure_part_doc(world);
    add_wave(world, REFERENCE, 9, 5.0);
    add_wave(world, SOURCE, 6, 0.0);
    let curve = |name: &str| json!({ "referenceKey": edge_key(world, name, 0) });
    let args = json!({
        "curve": curve(SOURCE), "second": curve(REFERENCE),
        "operation": "rebuild", "rebuildType": "matchKnots"
    });
    add_named_feature(world, "editCurve", args, REBUILT);
    assert_reference_knots(world);
}

fn assert_reference_knots(world: &BddWorld) {
    let [own, other] = [REBUILT, REFERENCE].map(|name| {
        let knots = edge_spline(world, name, 0).knots.unwrap_or_default();
        let (start, end) = (knots[0], knots[knots.len() - 1]);
        let part = |knot: &f64| (knot - start) / (end - start);
        knots.iter().map(part).collect::<Vec<_>>()
    });
    assert_eq!(own.len(), other.len(), "knots: {own:?}, expected {other:?}");
    let steps = own.iter().zip(&other).map(|(a, b)| (a - b).abs());
    assert!(steps.fold(0.0, f64::max) < 1e-9, "{own:?} != {other:?}");
}

/// The reopened feature has the knots of the reference, and its panel has one reference curve.
pub(crate) fn assert_matched_curve(world: &mut BddWorld) {
    assert_reference_knots(world);
    edit_panel::open(world, REBUILT);
    expect::field_value(world, "Rebuild Type", "Match Knots");
    expect::field_value(world, "Reference Curve", "1");
    edit_panel::close_with(world, "Cancel");
}
