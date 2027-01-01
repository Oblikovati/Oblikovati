// SPDX-License-Identifier: GPL-2.0-only
use super::{
    angular::CHAIN_SELECT, curve_deviation::CONNECT, gap::MODIFY_RANGE, pick::ShownLocator,
    tests::Model,
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use serde_json::json;

const CURVES: &str = "Inspect.CurveDeviation";
type Field = (String, PanelValue);

fn on(item: &str) -> Field {
    (item.into(), PanelValue::Toggle(true))
}

fn level(name: &str) -> Field {
    ("connected".into(), PanelValue::Choice(name.into()))
}

fn part(field: &str, at: &str) -> Field {
    (field.into(), PanelValue::Expression(at.into()))
}

fn add_line(model: &mut Model, from: [f64; 2], to: [f64; 2]) {
    let points = [from, to].map(|[x, y]| [x, y, 0.0]);
    let line = json!({ "shape": "line", "points": points });
    model.add("keypointCurve", &line);
}

/// A straight chain of 100 mm below a chain that is 1 mm higher and has a corner at X 50 mm. The
/// second curve of the lower chain goes in the other direction.
fn two_chains() -> Model {
    let first = json!({ "shape": "line", "points": [[0, 0, 0], [5, 0, 0]] });
    let mut model = Model::with("keypointCurve", &first);
    add_line(&mut model, [10.0, 0.0], [5.0, 0.0]);
    add_line(&mut model, [0.0, 0.1], [5.0, 0.1]);
    add_line(&mut model, [5.0, 0.1], [10.0, 0.3]);
    model
}

fn measure(model: &mut Model, options: &[Field]) -> ShownLocator {
    model.measure(CURVES, &[[2.0, 0.0], [2.0, 0.1]], options);
    let shown = model.shown();
    assert_eq!(shown.problem, None);
    shown
}

fn has_row(shown: &ShownLocator, text: &str) -> bool {
    shown.details.iter().any(|row| row.contains(text))
}

#[track_caller]
fn assert_rows(shown: &ShownLocator, texts: &[&str]) {
    for text in texts {
        assert!(has_row(shown, text), "{text:?} in {:?}", shown.details);
    }
}

#[test]
fn one_curve_is_measured_until_the_chain_is_on() {
    let shown = measure(&mut two_chains(), &[]);
    assert_rows(&shown, &["Min: 1 mm", "Max: 1 mm"]);
    assert!(!has_row(&shown, "Chain"));
}

#[test]
fn a_chain_has_the_curves_that_touch() {
    let mut model = two_chains();
    let shown = measure(&mut model, &[on(CHAIN_SELECT)]);
    // The nearest place of a sloped curve is not directly above the end at 3 mm.
    assert_rows(&shown, &["Chain Select: 2 to 2 curves", "Min: 1 mm"]);
    assert_rows(&shown, &["Max from 100 mm, 0 mm, 0 mm to "]);
    model.reopen();
    assert_eq!(model.shown(), shown);
}

/// The corner ends the second chain, thus the far end is 50.01 mm from it.
#[test]
fn a_smooth_chain_stops_at_a_corner() {
    let shown = measure(&mut two_chains(), &[on(CHAIN_SELECT), level("G1")]);
    assert_rows(&shown, &["Chain Select: 2 to 1 curves", "Max: 50.01 mm"]);
}

#[test]
fn a_chain_stops_where_more_than_two_curves_meet() {
    let mut model = two_chains();
    add_line(&mut model, [5.0, 0.0], [5.0, -4.0]);
    let shown = measure(&mut model, &[on(CHAIN_SELECT)]);
    assert_rows(&shown, &["Chain Select: 1 to 2 curves"]);
}

#[test]
fn a_chain_does_not_take_the_other_selected_curve() {
    let first = json!({ "shape": "line", "points": [[0, 0, 0], [10, 0, 0]] });
    let mut model = Model::with("keypointCurve", &first);
    add_line(&mut model, [0.0, 0.0], [10.0, 0.5]);
    let shown = measure(&mut model, &[on(CHAIN_SELECT)]);
    assert_rows(&shown, &["Chain Select: 1 to 1 curves"]);
}

/// The range is a part of the length of the chain, also in the curve that goes the other way.
#[test]
fn a_range_goes_over_the_joints_of_the_chain() {
    let options = [on(CHAIN_SELECT), part("start", "0.1"), part("end", "0.8")];
    let shown = measure(&mut two_chains(), &options);
    assert_rows(&shown, &["Range: 0.1 to 0.8", "Max from 80 mm, 0 mm, 0 mm"]);
}

#[test]
fn a_range_that_is_off_has_no_effect() {
    let mut model = two_chains();
    let limited = [part("start", "0.5"), part("end", "0.6")];
    let shown = measure(&mut model, &limited);
    assert_rows(&shown, &["Range: 0.5 to 0.6"]);
    let mut options = limited.to_vec();
    options.push((MODIFY_RANGE.into(), PanelValue::Toggle(false)));
    let id = model.doc.locator_names()[0].0;
    model
        .doc
        .change_locator((id, &options, super::tests::DOWN))
        .unwrap();
    assert!(!has_row(&model.shown(), "Range"));
}

#[test]
fn connect_checks_the_nearest_ends() {
    for (name, text, passes) in [
        ("G0", "Connect G0: fail with 1.000 mm", false),
        ("G1", "Connect G1: fail with 1.000 mm", false),
    ] {
        let options = [on(CHAIN_SELECT), on(CONNECT), level(name)];
        let shown = measure(&mut two_chains(), &options);
        assert_rows(&shown, &[text]);
        let (_, label, passed) = &shown.edges[0];
        assert_eq!((label.as_str(), *passed), (text, passes));
    }
}

#[test]
fn curves_that_continue_each_other_connect() {
    let first = json!({ "shape": "line", "points": [[0, 0, 0], [5, 0, 0]] });
    let mut model = Model::with("keypointCurve", &first);
    add_line(&mut model, [9.0, 0.0], [5.0, 0.0]);
    let options = [on(CHAIN_SELECT), on(CONNECT), level("G2")];
    model.measure(CURVES, &[[2.0, 0.0], [8.0, 0.0]], &options);
    let shown = model.shown();
    assert_rows(&shown, &["Connect G2: pass"]);
    assert_eq!(shown.stations, [([5.0, 0.0, 0.0], None)]);
}

fn panel(options: &[Field], picked: usize) -> PropertyPanelSpec {
    let doc = &two_chains().doc;
    doc.locator_panel(CURVES, options, picked).unwrap().unwrap()
}

#[test]
fn the_fields_wait_until_they_have_an_effect() {
    let waits = |panel: &PropertyPanelSpec, field: &str| panel.disabled_fields.contains(field);
    let new = panel(&[], 0);
    assert!(["start", "end", CONNECT, "connected"].map(|it| waits(&new, it)) == [true; 4]);
    let picked = panel(&[on(CHAIN_SELECT)], 1);
    assert!(["start", "end", CONNECT, "connected"].map(|it| waits(&picked, it)) == [false; 4]);
    let off = (MODIFY_RANGE.into(), PanelValue::Toggle(false));
    assert!(waits(&panel(&[off], 2), "end"));
}
