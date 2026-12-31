// SPDX-License-Identifier: GPL-2.0-only
use super::{
    continuity_tests::{assert_row, chosen, switched},
    tests::{DOWN, Model, line},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const CHECK: &str = "Inspect.CurveContinuity";
const ON_CURVES: [[f64; 2]; 2] = [[-2.0, 0.0], [2.0, 0.0]];

/// A line of 50 mm that ends at the origin.
fn first() -> Value {
    json!({ "shape": "line", "points": [[-5, 0, 0], [0, 0, 0]] })
}

/// A line that starts at the origin and goes up from the first one.
fn second(degrees: f64) -> Value {
    line([5.0, 0.0, 5.0 * degrees.to_radians().tan()])
}

fn two_lines(degrees: f64) -> Model {
    let mut model = Model::with("keypointCurve", &first());
    model.add("keypointCurve", &second(degrees));
    model
}

#[test]
fn a_tangent_break_has_its_angle_at_the_joint() {
    let mut model = two_lines(2.0);
    model.measure(CHECK, &ON_CURVES, &[chosen("display", "Tangent")]);
    model.reopen();
    let shown = model.shown();
    assert_eq!(shown.labels[0].1, "Tangent: 2 deg");
    assert!(shown.labels[0].3.iter().all(|it| it.abs() < 1e-9));
    assert_eq!(shown.stations[0].1.as_deref(), Some("2.00 deg"));
    for row in ["G0: pass", "G1: fail with 2.00 deg", "Display: Tangent"] {
        assert_row(&shown, row);
    }
}

#[test]
fn an_edit_of_a_curve_changes_the_result() {
    let mut model = two_lines(2.0);
    model.measure(CHECK, &ON_CURVES, &[]);
    model.edit(&second(0.0));
    let shown = model.shown();
    assert_eq!(shown.labels[0].1, "Curvature: 0.0 %");
    assert_row(&shown, "G1: pass");
}

/// The direction of a curve is not important, and the bar has the scale of the user.
#[test]
fn a_reversed_curve_and_an_arc_have_a_curvature_break() {
    // The arc has its center at (0, 2), thus this place is at 45 degrees on it.
    let side = std::f64::consts::SQRT_2;
    let arc = json!({ "shape": "arc", "points": [[2, 2, 0], [side, 2.0 - side, 0], [0, 0, 0]] });
    let mut model = Model::with("keypointCurve", &first());
    model.add("keypointCurve", &arc);
    let scale = (
        "curvatureScale".to_owned(),
        PanelValue::Expression("8".into()),
    );
    let places = [[-1.0, 0.0], [side, 2.0 - side]];
    model.measure(CHECK, &places, &[scale, switched("Locator Persistence")]);
    let shown = model.shown();
    assert_row(&shown, "G1: pass");
    assert_row(&shown, "G2: fail with 100.0 %");
    let [from, to] = shown.lines[0][..] else {
        panic!("one bar: {:?}", shown.lines);
    };
    // The curvature is 0.5 / cm toward +Y.
    assert!((to[1] - from[1] - 4.0).abs() < 1e-6, "{from:?} to {to:?}");
}

#[test]
fn the_simple_display_has_no_bar() {
    let mut model = two_lines(2.0);
    model.measure(CHECK, &ON_CURVES, &[switched("Simple Display")]);
    let shown = model.shown();
    assert!(shown.lines.is_empty() && shown.stations[0].1.is_some());
}

#[test]
fn curves_that_do_not_meet_have_no_result() {
    let mut model = Model::with("keypointCurve", &first());
    let far = json!({ "shape": "line", "points": [[1, 0, 0], [5, 0, 0]] });
    model.add("keypointCurve", &far);
    let anchors = model.clicks(CHECK, &ON_CURVES).unwrap();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let shown = evaluated.preview_locator(&model.doc, CHECK, &anchors, &[], DOWN);
    assert_eq!(
        shown.unwrap().problem.as_deref(),
        Some("Curves do not meet")
    );
}

#[test]
fn a_closed_curve_is_checked_at_its_own_seam() {
    let circle = json!({ "shape": "circle", "points": [[0, 0, 0]], "radius": "10 mm" });
    let mut model = Model::with("keypointCurve", &circle);
    model.measure(CHECK, &[[0.0, 1.0], [0.0, -1.0]], &[]);
    assert_row(&model.shown(), "G2: pass");
}
