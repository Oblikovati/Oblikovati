// SPDX-License-Identifier: GPL-2.0-only
use super::{
    pick::ShownLocator,
    tests::{Model, flat_surface},
};
use crate::kernel::body_queries::hex_key;
use serde_json::json;

/// The numbers, and whether they are relative.
type Entry = ([i64; 2], bool);

fn absolute(numbers: [i64; 2]) -> Entry {
    (numbers, false)
}

fn relative(number: i64) -> Entry {
    ([number; 2], true)
}

fn body(model: &mut Model) -> [String; 1] {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let key = body.body_reference_key(evaluated.scope(), evaluated.document_guid());
    [format!("body:{}", hex_key(key.unwrap()))]
}

fn set(model: &mut Model, (numbers, is_relative): Entry) -> ShownLocator {
    let body = body(model);
    model
        .doc
        .set_patch_precision(&body, numbers, is_relative)
        .unwrap();
    model.shown()
}

/// The places on X of the lines that go along Y.
fn across_x(shown: &ShownLocator) -> Vec<f64> {
    let lines = shown
        .lines
        .iter()
        .map(|line| (line[0], line[line.len() - 1]));
    let along_y = lines.filter(|(from, to)| (from[0] - to[0]).abs() < 1e-9);
    along_y.map(|(from, _)| from[0]).collect()
}

#[test]
fn each_span_has_the_number_of_curves_with_the_one_at_its_knot() {
    let mut model = Model::with("networkSurface", &flat_surface());
    let shown = set(&mut model, absolute([1; 2]));
    assert_eq!(shown.labels[0].1, "1 isoparms per span");
    let knots = across_x(&shown);
    let spans = knots.len() - 1;
    let shown = set(&mut model, absolute([4; 2]));
    assert_eq!(shown.labels[0].1, "4 isoparms per span");
    let places = across_x(&shown);
    assert_eq!(places.len(), 4 * spans + 1);
    assert!(
        knots
            .iter()
            .all(|knot| places.iter().any(|x| (x - knot).abs() < 1e-9))
    );
    assert_eq!(model.doc.locator_names().len(), 1, "one for each surface");
}

#[test]
fn the_two_directions_can_be_different_and_a_file_keeps_them() {
    let mut model = Model::with("networkSurface", &flat_surface());
    set(&mut model, absolute([2, 5]));
    model.reopen();
    let shown = model.shown();
    assert_eq!(shown.labels[0].1, "2 x 5 isoparms per span");
    assert_eq!(shown.problem, None);
}

#[test]
fn a_relative_number_adds_and_the_limits_are_1_and_64() {
    let mut model = Model::with("networkSurface", &flat_surface());
    set(&mut model, absolute([2; 2]));
    let text = |model: &mut Model, entry| set(model, entry).labels[0].1.clone();
    assert_eq!(text(&mut model, relative(3)), "5 isoparms per span");
    assert_eq!(text(&mut model, relative(0)), "5 isoparms per span");
    assert_eq!(text(&mut model, relative(-9)), "1 isoparms per span");
    assert_eq!(text(&mut model, absolute([99; 2])), "64 isoparms per span");
    let body = body(&mut model);
    let refused = model.doc.set_patch_precision(&body, [0; 2], false);
    assert!(refused.unwrap_err().to_string().contains("1 or more"));
}

/// The top of a cylinder is a plane inside a circle.
#[test]
fn a_curve_stops_at_the_border_of_a_trimmed_surface() {
    let disc = json!({ "shape": "cylinder", "radius": "10 mm", "height": "20 mm" });
    let mut model = Model::with("surfacePrimitive", &disc);
    let shown = set(&mut model, absolute([8; 2]));
    assert_eq!(shown.problem, None);
    let farthest = shown.lines.iter().flatten();
    let farthest = farthest.map(|at| at[0].hypot(at[1])).fold(0.0, f64::max);
    assert!((farthest - 1.0).abs() < 1e-4, "{farthest} cm");
}
