// SPDX-License-Identifier: GPL-2.0-only
use super::tests::Model;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use serde_json::json;

const CURVES: &str = "Inspect.CurveDeviation";
const PANEL: &str = "Inspect.DeviationPanel";
type Field = (String, PanelValue);

fn limit(field: &str, text: &str) -> Field {
    (field.into(), PanelValue::Expression(text.into()))
}

fn switched(item: &str, on: bool) -> Field {
    (item.into(), PanelValue::Toggle(on))
}

/// Two lines of 100 mm that start at one place and end 2 mm apart, with a locator.
pub(super) fn measured() -> Model {
    let mut model = Model::with(
        "keypointCurve",
        &json!({ "shape": "line", "points": [[0, 0, 0], [10, 0, 0]] }),
    );
    let second = json!({ "shape": "line", "points": [[0, 0, 0], [10, 0.2, 0]] });
    model.add("keypointCurve", &second);
    model.measure(CURVES, &[[8.0, 0.0], [8.0, 0.16]], &[]);
    model
}

#[test]
fn a_document_without_a_deviation_has_no_display() {
    let line = json!({ "shape": "line", "points": [[0, 0, 0], [10, 0, 0]] });
    let mut model = Model::with("keypointCurve", &line);
    assert!(model.doc.set_deviation_display(&[], &[]).is_err());
}

#[test]
fn the_precision_and_the_density_change_the_texts_and_the_needles() {
    let mut model = measured();
    let all = model.shown();
    let text = |model: &mut Model, name: &str| {
        let shown = model.shown();
        let found = shown.labels.iter().find(|label| label.0 == name);
        found.expect("a label").1.clone()
    };
    let fields = [limit("precision", "0"), limit("combDensity", "0.1")];
    model.doc.set_deviation_display(&fields, &[]).unwrap();
    model.reopen();
    assert_eq!(text(&mut model, "Max"), "Max: 2 mm");
    // The first two lines are the places of the limits.
    let needles = |lines: usize| lines - 2;
    assert_eq!(
        needles(model.shown().lines.len()),
        needles(all.lines.len()) / 2
    );
    let fields = [limit("combDensity", "0.4")];
    model.doc.set_deviation_display(&fields, &[]).unwrap();
    assert_eq!(
        needles(model.shown().lines.len()),
        needles(all.lines.len()) * 2
    );
    let refused = model
        .doc
        .set_deviation_display(&[limit("precision", "7")], &[]);
    assert!(refused.unwrap_err().to_string().contains("0 to 6"));
}

/// The largest size of a needle in cm.
fn largest(lines: &[Vec<[f64; 3]>]) -> f64 {
    let size = |line: &Vec<[f64; 3]>| crate::vec3::dist(line[0], line[line.len() - 1]);
    lines.iter().map(size).fold(0.0, f64::max)
}

#[test]
fn the_needles_above_the_threshold_are_grey_and_the_file_keeps_it() {
    let mut model = measured();
    let all = model.shown();
    assert!(all.grey.is_empty());
    let fields = [limit("maxThreshold", "1")];
    assert_eq!(model.doc.set_deviation_display(&fields, &[]), Ok(1));
    model.reopen();
    let shown = model.shown();
    assert_eq!(shown.lines.len() + shown.grey.len(), all.lines.len());
    // The first two lines are the places of the limits, which stay.
    assert!(largest(&shown.lines[2..]) <= 0.1, "{:?}", shown.lines);
    assert!(largest(&shown.grey) > 0.19);
    assert_eq!(shown.labels, all.labels);
    let fields = [("resetToInfinity".to_owned(), PanelValue::Toggle(true))];
    model.doc.set_deviation_display(&fields, &[]).unwrap();
    assert_eq!(model.shown(), all);
}

#[test]
fn the_scale_changes_the_drawn_needles_and_not_the_limit() {
    let mut model = measured();
    let all = model.shown();
    let fields = [limit("deviationScale", "50"), limit("maxThreshold", "1")];
    model.doc.set_deviation_display(&fields, &[]).unwrap();
    let shown = model.shown();
    assert_eq!(shown.labels, all.labels, "the values stay");
    // The first two lines are the places of the limits, which have no scale.
    let needle = 50.0 * largest(&all.lines[2..]);
    assert!((largest(&shown.grey) - needle).abs() < 1e-9, "{needle}");
    let kept = largest(&shown.lines[2..]);
    assert!(kept > 4.0 && kept <= 5.0 + 1e-9, "{kept}");
}

#[test]
fn only_the_picked_locators_change() {
    let mut model = measured();
    let second = model.measure(CURVES, &[[8.0, 0.16], [8.0, 0.0]], &[]);
    let fields = [switched("Mean", true)];
    assert_eq!(model.doc.set_deviation_display(&fields, &[second]), Ok(1));
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let shown = evaluated.shown_locators(&model.doc);
    let has_mean = |index: usize| shown[index].labels.iter().any(|label| label.0 == "Mean");
    assert_eq!([has_mean(0), has_mean(1)], [false, true]);
    assert_eq!(model.doc.set_deviation_display(&fields, &[]), Ok(2));
}

#[test]
fn a_minimum_above_the_maximum_changes_nothing() {
    let mut model = measured();
    let before = model.shown();
    let fields = [limit("maxThreshold", "1"), limit("minThreshold", "2")];
    let refused = model.doc.set_deviation_display(&fields, &[]).unwrap_err();
    assert!(refused.to_string().contains("minimum"), "{refused}");
    assert_eq!(model.shown(), before);
}

#[test]
fn the_panel_shows_the_kept_limits() {
    let mut model = measured();
    let expression = |panel: &PropertyPanelSpec, field: &str| {
        let found = panel.sections[0]
            .controls
            .iter()
            .find(|it| it.id() == field);
        match found {
            Some(PanelControlSpec::QuantityInput { expression, .. }) => expression.clone(),
            other => panic!("{other:?}"),
        }
    };
    let new = model.doc.deviation_panel(PANEL, &[]);
    assert_eq!(expression(&new, "maxThreshold"), "infinity");
    let fields = [limit("maxThreshold", "1.5")];
    model.doc.set_deviation_display(&fields, &[]).unwrap();
    let kept = model.doc.deviation_panel(PANEL, &[]);
    assert_eq!(expression(&kept, "maxThreshold"), "1.5 mm");
}
