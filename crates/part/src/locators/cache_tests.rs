// SPDX-License-Identifier: GPL-2.0-only
use super::tests::{DOWN, Model, flat_surface, line};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const CURVES: &str = "Inspect.CurveDeviation";

fn row(y: f64, end: f64) -> Value {
    json!({ "shape": "line", "points": [[0.0, y, 0.0], [10.0, end, 0.0]] })
}

impl Model {
    /// The first label of each locator, and the number of new measurements for them.
    fn read_all(&mut self) -> (Vec<String>, usize) {
        let before = self.measurements();
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        let shown = evaluated.shown_locators(&self.doc);
        let label = |it: super::pick::ShownLocator| it.labels.last().unwrap().1.clone();
        let labels = shown.into_iter().map(label).collect();
        (labels, self.measurements() - before)
    }

    fn measurements(&mut self) -> usize {
        let evaluated = self.eval.evaluate(&mut self.doc).unwrap();
        evaluated.locator_cache().measurements()
    }

    fn edit_feature(&mut self, index: usize, args: &Value) {
        let id = self.doc.features().features()[index].id().0;
        self.call(METHOD_FEATURES_EDIT, &json!({ "id": id, "args": args }));
    }
}

/// Two pairs of curves with a locator on each pair, and a curve that no locator measures.
fn two_pairs() -> Model {
    let mut model = Model::with("keypointCurve", &line([10.0, 0.0, 0.0]));
    for (y, end) in [(0.2, 0.2), (4.0, 4.0), (4.3, 4.3), (8.0, 8.0)] {
        model.add("keypointCurve", &row(y, end));
    }
    for [from, to] in [[0.0, 0.2], [4.0, 4.3]] {
        model.measure(CURVES, &[[5.0, from], [5.0, to]], &[]);
    }
    let first = model.read_all();
    assert_eq!(first, (vec!["Max: 2 mm".into(), "Max: 3 mm".into()], 2));
    model
}

#[test]
fn an_unrelated_edit_measures_nothing() {
    let mut model = two_pairs();
    model.edit_feature(4, &row(8.0, 9.0));
    assert_eq!(model.read_all().1, 0, "an edit of a different curve");
    model.add("keypointCurve", &row(9.0, 9.5));
    assert_eq!(model.read_all().1, 0, "a new curve");
    model.doc.rename_locator(1, "gap").unwrap();
    model.doc.move_locator_label(2, "Max", DOWN).unwrap();
    assert_eq!(model.read_all().1, 0, "a name and a moved label");
}

/// The edit of an early feature builds each later feature again.
#[test]
fn an_edit_of_an_earlier_feature_measures_nothing_later() {
    let mut model = Model::with("keypointCurve", &row(8.0, 8.0));
    model.add("networkSurface", &flat_surface());
    model.add("keypointCurve", &row(3.0, 3.0));
    let places = [[5.0, 3.0], [5.0, 5.0]];
    model.measure("Inspect.CurveSurfaceDeviation", &places, &[]);
    assert_eq!(model.read_all().1, 1);
    model.edit_feature(0, &row(8.0, 9.0));
    assert_eq!(model.read_all(), (vec!["Max: 0 mm".into()], 0));
    let higher = json!({ "points": [[0.0, 3.0, 0.2], [10.0, 3.0, 0.2]] });
    model.edit_feature(2, &higher);
    assert_eq!(model.read_all(), (vec!["Max: 2 mm".into()], 1));
}

#[test]
fn a_related_edit_measures_only_its_locator() {
    let mut model = two_pairs();
    model.edit_feature(3, &row(4.5, 4.5));
    let read = model.read_all();
    assert_eq!(read, (vec!["Max: 2 mm".into(), "Max: 5 mm".into()], 1));
}

/// The locator of the open tool gets the same ID in the document, thus OK measures nothing.
#[test]
fn only_an_option_of_the_measurement_measures_again() {
    let mut model = two_pairs();
    let anchors = model.clicks(CURVES, &[[5.0, 0.0], [5.0, 4.0]]).unwrap();
    let range = [("end".to_owned(), PanelValue::Expression("0.5".into()))];
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    for (options, expected) in [(&[][..], 3), (&range, 4), (&range, 4)] {
        let shown = evaluated.preview_locator(&model.doc, CURVES, &anchors, options, DOWN);
        assert_eq!(shown.unwrap().problem, None);
        assert_eq!(evaluated.locator_cache().measurements(), expected);
    }
    model
        .doc
        .add_locator(CURVES, &anchors, &range, DOWN)
        .unwrap();
    assert_eq!(model.read_all().1, 0);
}

#[test]
fn a_deleted_curve_removes_the_old_value() {
    let mut model = two_pairs();
    let id = model.doc.features().features()[1].id().0;
    model.call("features.delete", &json!({ "id": id }));
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let shown = evaluated.shown_locators(&model.doc);
    assert!(shown[0].problem.is_some() && shown[0].labels.is_empty());
    assert_eq!(model.measurements(), 3);
}
