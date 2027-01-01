// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    features::{
        PartFeatureKind as Kind,
        surfacing_slices::keypoint_curve::keypoint_shape,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    vec3::dist,
};

const CIRCLE: [(&str, &str); 2] = [("shape", "Circle"), ("representation", "Approximated")];

fn circle(more: &[(&'static str, PanelValue)]) -> Vec<(&'static str, PanelValue)> {
    let mut values = vec![
        ("shape", chosen("Circle")),
        ("points", selected(["1,0,0"])),
        ("radius", typed("2 cm")),
    ];
    values.extend(more.iter().cloned());
    values
}

fn form(part: &Fixture) -> Option<KeypointForm> {
    let PartFeatureDefinition::Surfacing(surface) = part.last() else {
        panic!("expected a curve");
    };
    match surface.curve_edit_recipe() {
        Some(CurveEditRecipe::Keypoint { form, .. }) => *form,
        other => panic!("expected a keypoint curve, got {other:?}"),
    }
}

#[test]
fn a_circle_is_exact_until_the_user_wants_an_approximation() {
    let mut part = fixture();
    part.panel(Kind::KeypointCurve, &circle(&[]));
    assert_eq!(form(&part), None);
    let approximated = (CIRCLE[1].0, chosen(CIRCLE[1].1));
    part.panel(Kind::KeypointCurve, &circle(&[approximated]));
    let first = KeypointForm {
        degree: 6,
        spans: 1,
    };
    assert_eq!(form(&part), Some(first));
}

#[test]
fn the_degree_and_the_spans_are_only_for_an_approximation() {
    let mut values = InitialPanelValues::new();
    assert_eq!(disabled(&values), [DEGREE, SPANS, USED_SPANS]);
    values.insert(FORM.into(), choice_value(FORMS[1].0));
    assert_eq!(disabled(&values), [USED_SPANS]);
}

#[test]
fn a_wrong_degree_or_number_of_spans_is_refused() {
    let mut part = fixture();
    let circle = json!({ "shape": "circle", "points": [[0, 0, 0]], "radius": "1 cm" });
    for (key, wrong) in [("degree", 8.0), ("degree", 2.5), ("spans", 33.0)] {
        part.assert_refused("keypointCurve", &circle, key, json!(wrong));
    }
}

#[test]
fn a_circle_of_segments_is_closed_arcs_on_the_same_circle() {
    let mut part = fixture();
    let before = part.doc.features().features().len();
    part.panel(
        Kind::KeypointCurve,
        &circle(&[(super::super::panel::SEGMENTS, typed("3"))]),
    );
    let features = part.doc.features().features();
    let arcs: Vec<_> = features[before..]
        .iter()
        .map(|feature| keypoint_shape(feature.definition()).unwrap())
        .collect();
    assert_eq!(arcs.len(), 3);
    for (index, arc) in arcs.iter().enumerate() {
        let next = arcs[(index + 1) % 3].curve().unwrap();
        let curve = arc.curve().unwrap();
        assert!(dist(curve.eval(1.0), next.eval(0.0)) < 1e-12);
        assert!((dist(curve.eval(0.3), [1.0, 0.0, 0.0]) - 2.0).abs() < 1e-12);
    }
}

#[test]
fn nine_segments_are_refused() {
    let refused = segments([0.0; 3], [0.0, 0.0, 1.0], 1.0, 9).unwrap_err();
    assert!(refused.contains("segments 9"), "{refused}");
}

#[test]
fn the_panel_shows_the_spans_that_the_approximation_needs() {
    let mut part = fixture();
    let approximated = (CIRCLE[1].0, chosen(CIRCLE[1].1));
    part.panel(Kind::KeypointCurve, &circle(&[approximated]));
    assert_eq!(part.shown(SPANS), typed("1"));
    let PanelValue::Text(used) = part.shown(USED_SPANS) else {
        panic!("expected a text");
    };
    assert!(used.parse::<usize>().unwrap() > 1, "{used}");
    part.assert_panel_shows_all_inputs();
}

#[test]
fn an_arc_can_have_100_spans_and_not_more() {
    let mut part = fixture();
    let arc = json!({ "shape": "arc", "points": [[0, 0, 0], [1, 1, 0], [2, 0, 0]] });
    part.assert_refused("keypointCurve", &arc, "spans", json!(101));
    let mut most = arc;
    most["spans"] = json!(100);
    part.add("keypointCurve", most);
    assert_eq!(part.shown(USED_SPANS), PanelValue::Text("100".into()));
}
