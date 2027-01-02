// SPDX-License-Identifier: GPL-2.0-only
use super::{
    pick::ShownLocator,
    tests::{DOWN, Model},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const CHECK: &str = super::continuity::CONTINUITY;
const ON_SIDES: [[f64; 2]; 2] = [[2.0, 4.0], [7.0, 4.0]];

/// A surface of 50 mm along X from `x0`. Z is `slope` times the distance from X 50 mm.
fn side(x0: f64, slope: f64) -> Value {
    let row = |y: f64| [x0, x0 + 2.5, x0 + 5.0].map(|x| [x, y, (x - 5.0) * slope]);
    json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] })
}

fn two_sides(x0: f64, degrees: f64) -> Model {
    let mut model = Model::with("networkSurface", &side(0.0, 0.0));
    model.add("networkSurface", &side(x0, degrees.to_radians().tan()));
    model
}

pub(super) fn chosen(list: &str, option: &str) -> (String, PanelValue) {
    (list.into(), PanelValue::Choice(option.into()))
}

pub(super) fn switched(item: &str) -> (String, PanelValue) {
    (item.into(), PanelValue::Toggle(true))
}

pub(super) fn assert_row(shown: &ShownLocator, row: &str) {
    assert!(
        shown.details.iter().any(|it| it == row),
        "{row:?} in {:?}",
        shown.details
    );
}

#[test]
fn a_tangent_break_is_told_at_each_station() {
    let mut model = two_sides(5.0, 12.0);
    model.measure(CHECK, &ON_SIDES, &[chosen("find", "G1 Tangent Continuity")]);
    model.reopen();
    let shown = model.shown();
    assert_eq!(shown.problem, None);
    assert_eq!(shown.stations.len(), 20);
    assert!(
        shown
            .stations
            .iter()
            .all(|(_, miss)| miss.as_deref() == Some("12.00 deg"))
    );
    assert!(shown.labels.is_empty() && shown.edges.is_empty());
    for row in [
        "G0: pass",
        "G1: fail at 20 of 20 stations",
        "Edge 1: misses G1: 12.00 deg",
    ] {
        assert_row(&shown, row);
    }
}

#[test]
fn an_edit_that_makes_the_sides_smooth_changes_the_result() {
    let mut model = two_sides(5.0, 12.0);
    model.measure(CHECK, &ON_SIDES, &[switched("Show Edge Labels")]);
    assert!(!model.shown().edges[0].2);
    model.edit(&side(5.0, 0.0));
    let shown = model.shown();
    assert_row(&shown, "G2: pass");
    assert_eq!(
        (shown.edges[0].1.as_str(), shown.edges[0].2),
        ("G2 met", true)
    );
}

#[test]
fn the_locator_keeps_its_spacing_and_its_tolerances() {
    let mut model = two_sides(5.0, 0.0);
    let count = ("perSpan".to_owned(), PanelValue::Expression("5".into()));
    model.measure(CHECK, &ON_SIDES, &[count]);
    model.reopen();
    let shown = model.shown();
    assert_eq!(shown.stations.len(), 5);
    for row in [
        "Find: G2 Curvature Continuity",
        "Number Per Span: 5",
        "Gap Tolerance: 0.01 mm",
        "Angle Tolerance: 0.1 deg",
        "Curvature Tolerance: 0.1",
    ] {
        assert_row(&shown, row);
    }
    assert_eq!(model.doc.extras.locators[0].options.numbers.len(), 4);
}

#[test]
fn a_spacing_by_length_divides_the_edge() {
    let mut model = two_sides(5.0, 0.0);
    let step = (
        "arcLength".to_owned(),
        PanelValue::Expression("20 mm".into()),
    );
    model.measure(CHECK, &ON_SIDES, &[chosen("spacing", "Arc Length"), step]);
    assert_eq!(model.shown().stations.len(), 6, "100 mm in steps of 20 mm");
}

#[test]
fn the_largest_values_have_labels_that_the_user_can_move() {
    let mut model = two_sides(5.0, 12.0);
    let id = model.measure(CHECK, &ON_SIDES, &[switched("Show Max Labels")]);
    let before = model.shown();
    let texts: Vec<_> = before.labels.iter().map(|label| label.1.as_str()).collect();
    assert_eq!(texts[..2], ["Largest Gap: 0 mm", "Largest Angle: 12 deg"]);
    model
        .doc
        .move_locator_label(id, "Largest Gap", [1.0, 0.0, 0.0])
        .unwrap();
    model.reopen();
    let label = &model.shown().labels[0];
    assert!((label.2[0] - label.3[0] - 1.0).abs() < 1e-9);
}

#[test]
fn surfaces_with_a_space_between_them_have_no_result() {
    let mut model = two_sides(10.0, 0.0);
    let far = [ON_SIDES[0], [12.0, 4.0]];
    let anchors = model.clicks(CHECK, &far).unwrap();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let shown = evaluated
        .preview_locator(&model.doc, CHECK, &anchors, &[], DOWN)
        .unwrap();
    assert_eq!(
        shown.problem.as_deref(),
        Some("No shared edges within tolerance")
    );
}

/// The align feature gives P2 a new body. The locator must find the surface in it.
#[test]
fn an_align_of_the_second_side_keeps_the_locator() {
    let mut model = two_sides(5.0, 12.0);
    model.measure(CHECK, &ON_SIDES, &[]);
    let ids: Vec<_> = model
        .doc
        .features()
        .features()
        .iter()
        .map(|it| it.id().0)
        .collect();
    model.add(
        "alignSurface",
        &json!({
            "masterFeatureId": ids[0], "slaveFeatureId": ids[1],
            "masterEdgeKey": "uMax", "slaveEdgeKey": "uMin", "continuity": "g2"
        }),
    );
    let shown = model.shown();
    assert_eq!(shown.problem, None);
    assert_row(&shown, "G2: pass");
}
