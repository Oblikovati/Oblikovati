// SPDX-License-Identifier: GPL-2.0-only
use super::tests::{Model, line};
use serde_json::{Value, json};

const LENGTH: &str = "Inspect.MeasureArcLength";

/// A circle with a length of 100 mm that starts on the X axis.
fn circle() -> Value {
    json!({ "shape": "circle", "points": [[0, 0, 0]], "radius": "15.915494309189535 mm" })
}

fn half_circle(radius: f64) -> Value {
    let points = [[radius, 0.0, 0.0], [0.0, radius, 0.0], [-radius, 0.0, 0.0]];
    json!({ "shape": "arc", "points": points })
}

fn texts(model: &mut Model) -> Vec<String> {
    let shown = model.shown();
    assert_eq!(shown.problem, None);
    shown.labels.into_iter().map(|label| label.1).collect()
}

#[test]
fn a_curve_has_its_full_length_and_the_length_to_the_click() {
    let mut model = Model::with("keypointCurve", &half_circle(1.0));
    model.measure(LENGTH, &[[0.0, 1.0]], &[]);
    model.reopen();
    assert_eq!(
        texts(&mut model),
        ["Partial Length: 15.708 mm", "Length: 31.416 mm"]
    );
}

#[test]
fn the_marker_stays_at_its_part_of_the_length() {
    let mut model = Model::with("keypointCurve", &line([8.0, 0.0, 0.0]));
    model.measure(LENGTH, &[[2.0, 0.0]], &[]);
    model.edit(&line([4.0, 0.0, 0.0]));
    assert_eq!(
        texts(&mut model),
        ["Partial Length: 10 mm", "Length: 40 mm"]
    );
}

/// The parameter of this spline is not in proportion to its length.
#[test]
fn a_marker_on_a_spline_is_at_the_click() {
    let cvs = [
        [0.0, 0.0, 0.0],
        [0.5, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [9.0, 0.0, 0.0],
    ];
    let mut model = Model::with("cvCurve", &json!({ "degree": 3, "points": cvs }));
    model.measure(LENGTH, &[[3.0, 0.0]], &[]);
    assert_eq!(
        texts(&mut model),
        ["Partial Length: 30 mm", "Length: 90 mm"]
    );
}

#[test]
fn a_closed_curve_has_the_shorter_way_to_its_marker() {
    let mut model = Model::with("keypointCurve", &circle());
    let id = model.measure(LENGTH, &[[0.0, 1.591_549]], &[]);
    for (part, partial) in [(0.3, "30 mm"), (0.7, "30 mm"), (0.5, "50 mm")] {
        model.doc.move_locator_marker(id, part).unwrap();
        assert_eq!(texts(&mut model)[0], format!("Partial Length: {partial}"));
    }
    assert!(model.doc.move_locator_marker(id, 1.5).is_err());
}

#[test]
fn the_marker_goes_to_the_nearest_place_of_its_curve() {
    let mut model = Model::with("keypointCurve", &line([8.0, 0.0, 0.0]));
    let id = model.measure(LENGTH, &[[2.0, 0.0]], &[]);
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let (part, at) = evaluated
        .locator_marker_near(&model.doc, id, [6.0, 3.0, 0.0])
        .unwrap();
    let is_near = |a: f64, b: f64| (a - b).abs() < crate::tolerances::CONFUSION_TOL;
    assert!(
        is_near(part, 0.75) && is_near(at[0], 6.0),
        "{part} at {at:?}"
    );
}
