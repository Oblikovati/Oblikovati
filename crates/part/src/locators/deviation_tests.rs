// SPDX-License-Identifier: GPL-2.0-only
use super::{
    pick::ShownLocator,
    tests::{DOWN, Model, flat_surface, line},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const CURVES: &str = "Inspect.CurveDeviation";
const TO_PLANE: &str = "Inspect.PlaneDeviation";

fn segment(from: [f64; 3], to: [f64; 3]) -> Value {
    json!({ "shape": "line", "points": [from, to] })
}

/// A line of 100 mm, and one that leaves it by 2 mm.
fn two_lines() -> Model {
    let mut model = Model::with("keypointCurve", &line([10.0, 0.0, 0.0]));
    model.add("keypointCurve", &line([10.0, 0.2, 0.0]));
    model
}

fn texts(shown: &ShownLocator) -> Vec<&str> {
    assert_eq!(shown.problem, None);
    shown.labels.iter().map(|label| label.1.as_str()).collect()
}

fn on(item: &str, shown: bool) -> (String, PanelValue) {
    (item.into(), PanelValue::Toggle(shown))
}

fn at(field: &str, part: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Expression(part.into()))
}

const ON_LINES: [[f64; 2]; 2] = [[9.0, 0.0], [9.0, 0.18]];

#[test]
fn the_two_limits_and_their_places_stay_in_the_file() {
    let mut model = two_lines();
    model.measure(CURVES, &ON_LINES, &[]);
    let before = model.shown();
    assert_eq!(texts(&before), ["Min: 0 mm", "Max: 2 mm"]);
    assert!(
        before
            .details
            .iter()
            .any(|row| row.starts_with("Max from 100 mm, 0 mm, 0 mm to "))
    );
    assert!(
        before
            .details
            .iter()
            .any(|row| row == "Tolerance: 0.001 mm" || row == "Tolerance: 0 mm")
    );
    model.reopen();
    assert_eq!(model.shown(), before);
}

#[test]
fn a_range_measures_only_its_part_of_the_first_curve() {
    let mut model = two_lines();
    model.measure(CURVES, &ON_LINES, &[at("start", "0.25"), at("end", "0.75")]);
    assert_eq!(texts(&model.shown()), ["Min: 0.5 mm", "Max: 1.5 mm"]);
    model.reopen();
    assert_eq!(texts(&model.shown()), ["Min: 0.5 mm", "Max: 1.5 mm"]);
    let anchors = model.clicks(CURVES, &ON_LINES).unwrap();
    let wrong = [at("start", "0.8"), at("end", "0.2")];
    let refused = model.doc.add_locator(CURVES, &anchors, &wrong, DOWN);
    assert!(refused.unwrap_err().to_string().contains("start < end"));
}

#[test]
fn the_switches_tell_what_is_shown() {
    let mut model = two_lines();
    model.measure(CURVES, &ON_LINES, &[on("Mean", true), on("Comb", false)]);
    let shown = model.shown();
    assert_eq!(texts(&shown), ["Min: 0 mm", "Mean: 1 mm", "Max: 2 mm"]);
    assert_eq!(shown.lines.len(), 2, "only the lines of the two limits");
    model.reopen();
    assert_eq!(model.shown(), shown);
}

/// The ends of the longer line are farther from the shorter line than the other way.
#[test]
fn the_direction_of_the_measurement_is_important() {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    model.add("keypointCurve", &segment([0.0, 1.0, 0.0], [10.0, 1.0, 0.0]));
    let mut most = |places: [[f64; 2]; 2]| {
        let id = model.measure(CURVES, &places, &[]);
        let text = texts(&model.shown())[1].to_owned();
        model.doc.delete_locator(id).unwrap();
        text
    };
    assert_eq!(most([[2.0, 0.0], [2.0, 1.0]]), "Max: 10 mm");
    assert_eq!(most([[2.0, 1.0], [2.0, 0.0]]), "Max: 50.99 mm");
}

#[test]
fn a_projected_deviation_keeps_the_view_from_above() {
    let mut model = Model::with("keypointCurve", &line([10.0, 0.0, 0.0]));
    model.add("keypointCurve", &segment([0.0, 3.0, 4.0], [10.0, 3.0, 4.0]));
    let mode = ("mode".to_owned(), PanelValue::Choice("Projected".into()));
    model.measure(CURVES, &[[5.0, 0.0], [5.0, 3.0]], &[mode]);
    model.reopen();
    assert_eq!(texts(&model.shown()), ["Min: 30 mm", "Max: 30 mm"]);
}

#[test]
fn a_curve_above_a_surface_has_its_height() {
    let mut model = Model::with("networkSurface", &flat_surface());
    model.add("keypointCurve", &segment([1.0, 5.0, 0.2], [9.0, 5.0, 0.3]));
    model.measure(
        "Inspect.CurveSurfaceDeviation",
        &[[5.0, 5.0], [5.0, 2.0]],
        &[],
    );
    assert_eq!(texts(&model.shown()), ["Min: 2 mm", "Max: 3 mm"]);
}

#[test]
fn two_parallel_surfaces_have_one_distance() {
    let mut model = Model::with("networkSurface", &flat_surface());
    let row = |y: f64| [11.0, 15.0, 20.0].map(|x| [x, y, 0.1]);
    model.add(
        "networkSurface",
        &json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] }),
    );
    model.measure("Inspect.SurfaceDeviation", &[[15.0, 5.0], [5.0, 5.0]], &[]);
    let shown = model.shown();
    assert_eq!(texts(&shown), ["Min: 10.05 mm", "Max: 100.005 mm"]);
}

/// The second plane is the first one after a move, thus both limits change by the same length.
#[test]
fn the_side_of_a_plane_gives_the_sign() {
    let mut model = Model::with("keypointCurve", &segment([0.0, 0.0, -1.0], [4.0, 0.0, 3.0]));
    let curve = model.clicks(TO_PLANE, &[[2.0, 0.0]]).unwrap().remove(0);
    let plane = "origin/plane/xy".to_owned();
    let both = [plane, curve];
    model.doc.add_locator(TO_PLANE, &both, &[], DOWN).unwrap();
    assert_eq!(
        texts(&model.shown()),
        ["Min: -10 mm", "Mean: 10 mm", "Max: 30 mm"]
    );
    model.doc.delete_locator(1).unwrap();
    let [plane, curve] = both;
    model
        .doc
        .add_locator(TO_PLANE, &[curve, plane], &[], DOWN)
        .unwrap();
    assert_eq!(texts(&model.shown())[0], "Min: -10 mm");
}

#[test]
fn two_planes_have_no_deviation() {
    let mut model = two_lines();
    let planes = ["origin/plane/xy", "origin/plane/xz"].map(String::from);
    model.doc.add_locator(TO_PLANE, &planes, &[], DOWN).unwrap();
    let problem = model.shown().problem.unwrap();
    assert!(
        problem.contains("expected a curve or a surface"),
        "{problem}"
    );
}

#[test]
fn needles_beyond_the_border_of_the_surface_have_dashes() {
    let mut model = Model::with("networkSurface", &flat_surface());
    model.add("keypointCurve", &segment([5.0, 5.0, 0.2], [14.0, 5.0, 0.2]));
    model.measure(
        "Inspect.CurveSurfaceDeviation",
        &[[12.0, 5.0], [5.0, 2.0]],
        &[],
    );
    let shown = model.shown();
    assert_eq!(texts(&shown), ["Min: 2 mm", "Max: 40.05 mm"]);
    let limits = 2;
    let full = shown.lines[limits..]
        .iter()
        .filter(|line| line[1][2] == 0.0 && line[0][2] == 0.2);
    let full = full.count();
    assert_eq!(full, 18, "the needles above the surface");
    assert_eq!(
        shown.lines.len(),
        limits + full + 14 * 5,
        "five dashes for each other needle"
    );
}
