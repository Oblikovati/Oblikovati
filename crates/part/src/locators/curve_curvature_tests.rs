// SPDX-License-Identifier: GPL-2.0-only
use super::{
    continuity_tests::{assert_row, chosen},
    tests::Model,
};
use crate::vec3::dist;
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use serde_json::{Value, json};

const COMB: &str = "Inspect.CurveCurvature";
/// A place on the arch.
const ON_ARCH: [[f64; 2]; 1] = [[0.0, 2.25]];

fn arch(height: f64) -> Value {
    json!({ "points": [[-5, 0, 0], [-2, height, 0], [2, height, 0], [5, 0, 0]], "degree": 3 })
}

fn typed(field: &str, value: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Expression(value.into()))
}

fn off(item: &str) -> (String, PanelValue) {
    (item.into(), PanelValue::Toggle(false))
}

/// The needles of a comb without its outline.
fn needles(model: &mut Model, options: &[(String, PanelValue)]) -> Vec<Vec<[f64; 3]>> {
    let options = [&[chosen("combDisplay", "Comb")], options].concat();
    model.measure(COMB, &ON_ARCH, &options);
    model.shown().lines
}

fn length(needle: &[[f64; 3]]) -> f64 {
    dist(needle[0], needle[1])
}

#[test]
fn a_needle_has_the_length_of_the_curvature_and_follows_the_curve() {
    let mut model = Model::with("cvCurve", &arch(3.0));
    let options = [off("Auto Scale"), typed("combScale", "5")];
    let comb = needles(&mut model, &options);
    assert_eq!(comb.len(), 20);
    // C'(0) = (9, 9) and C''(0) = (6, -18), thus the curvature is 216 / 162^1.5.
    let at_start = 5.0 * 216.0 / 162.0_f64.powf(1.5);
    assert!((length(&comb[0]) - at_start).abs() < 1e-9, "{:?}", comb[0]);
    assert!(comb[10][1][1] > comb[10][0][1], "away from the center");
    model.edit(&arch(6.0));
    let edited = model.shown().lines;
    // C'(0) = (9, 18) and C''(0) = (6, -36).
    let at_start = 5.0 * 432.0 / 405.0_f64.powf(1.5);
    assert!((length(&edited[0]) - at_start).abs() < 1e-9);
}

#[test]
fn the_automatic_scale_gives_a_tenth_of_the_size() {
    let mut model = Model::with("cvCurve", &arch(3.0));
    let comb = needles(&mut model, &[]);
    let longest = comb.iter().map(|it| length(it)).fold(0.0, f64::max);
    assert!((longest - 1.0).abs() < 1e-9, "{longest}");
}

#[test]
fn the_options_stay_in_the_file() {
    let mut model = Model::with("cvCurve", &arch(3.0));
    let options = [
        chosen("plotValue", "Radius"),
        typed("combSamples", "40"),
        typed("start", "0.25"),
        typed("end", "0.75"),
    ];
    assert_eq!(needles(&mut model, &options).len(), 40);
    model.reopen();
    let shown = model.shown();
    for row in [
        "Plot Value: Radius",
        "Samples: 40",
        "Display: Comb",
        "Auto Scale: on",
        "Range: 0.25 to 0.75",
    ] {
        assert_row(&shown, row);
    }
    let first = shown.lines[0][0];
    // The arch at 0.25: x = -5 * 27/64 - 2 * 27/64 + 2 * 9/64 + 5 / 64.
    assert!((first[0] - (-166.0 / 64.0)).abs() < 1e-9, "{first:?}");
    assert!(shown.labels[0].1.starts_with("Min: "), "{:?}", shown.labels);
}

/// Both sides have the same direction at the knot, and only the left side is bent there.
#[test]
fn the_outline_stops_where_the_curvature_jumps() {
    let bent = json!({
        "points": [[0, 0, 0], [0, 3, 0], [4, 4, 0], [6, 4, 0], [10, 4, 0], [12, 1, 0]],
        "degree": 3,
        "knots": [0, 0, 0, 0, 0.5, 0.5, 1, 1, 1, 1],
    });
    let mut model = Model::with("cvCurve", &bent);
    model.measure(COMB, &[[5.0, 4.0]], &[chosen("combDisplay", "Outline")]);
    let lines = model.shown().lines;
    assert_eq!(lines.len(), 2, "{lines:?}");
    let (left, right) = (*lines[0].last().unwrap(), lines[1][0]);
    assert!((left[0] - 5.0).abs() < 1e-9 && left[1] > 4.1, "{left:?}");
    assert!(dist(right, [5.0, 4.0, 0.0]) < 1e-9, "{right:?}");
}

/// A circle has knots in its spline, but its curvature is constant.
#[test]
fn a_circle_has_one_outline_and_a_line_has_no_radius() {
    let circle = json!({ "shape": "circle", "points": [[0, 0, 0]], "radius": "10 mm" });
    let mut model = Model::with("keypointCurve", &circle);
    model.measure(COMB, &[[0.0, 1.0]], &[chosen("combDisplay", "Outline")]);
    assert_eq!(model.shown().lines.len(), 1);
    let straight = json!({ "shape": "line", "points": [[0, 0, 0], [5, 0, 0]] });
    let mut model = Model::with("keypointCurve", &straight);
    model.measure(COMB, &[[2.0, 0.0]], &[chosen("plotValue", "Unit Normal")]);
    let shown = model.shown();
    assert!(shown.problem.is_none() && shown.lines.is_empty() && shown.labels.is_empty());
}

#[test]
fn the_scale_waits_until_it_is_not_automatic() {
    let model = Model::with("cvCurve", &arch(3.0));
    let is_enabled = |options: &[(String, PanelValue)]| {
        let panel = model.doc.locator_panel(COMB, options, 0).unwrap().unwrap();
        !panel.disabled_fields.contains("combScale")
    };
    assert!(!is_enabled(&[]));
    assert!(is_enabled(&[off("Auto Scale")]));
    let panel = model.doc.locator_panel(COMB, &[off("Modify Range")], 0);
    let has_start = |it: &PanelControlSpec| matches!(it, PanelControlSpec::QuantityInput { id, .. } if id == "start");
    let sections = panel.unwrap().unwrap().sections;
    assert!(!sections.iter().flat_map(|it| &it.controls).any(has_start));
}
