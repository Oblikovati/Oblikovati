// SPDX-License-Identifier: GPL-2.0-only
//! Symmetric Fillet through its panel and its `features.add` arguments (#4405).
use super::{super::curve_line::CONTACT_CURVES, COMMAND, disabled, is_shown};
use crate::features::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::featureargs::KIND_SYMMETRIC_FILLET;
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

type Field = (&'static str, PanelValue);

fn newest(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

/// The floor z = 0 and the wall x = 0, both 6 x 6 cm. Gives the selector of the wall.
fn room() -> (Fixture, String, String) {
    let mut part = fixture();
    let floor = part.add_surface(0.0, 0.0);
    let wall = part.add_wall();
    (part, floor, wall)
}

/// Project a line on the floor; gives the selector of the curve.
fn curve_on(part: &mut Fixture, floor: &str, [start, end]: [[f64; 2]; 2]) -> String {
    let point = |[x, y]: [f64; 2]| format!("{x},{y},1");
    let middle = |t: f64| [0, 1].map(|i| start[i] + t * (end[i] - start[i]));
    let points = [start, middle(1.0 / 3.0), middle(2.0 / 3.0), end].map(point);
    let points = points.each_ref().map(String::as_str);
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    let source = newest(part);
    let project = [
        ("curve", selected([&format!("feature:{source}")])),
        ("operation", chosen("Project")),
        ("surfaces", selected([floor])),
    ];
    part.panel(Kind::EditCurve, &project);
    format!("feature:{}", newest(part))
}

fn picks(line: &str, wall: &str) -> [Field; 2] {
    [
        (CONTACT_CURVES, selected([line])),
        ("setB", selected([wall])),
    ]
}

fn lines(part: &mut Fixture) -> Vec<String> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    PartFeatureSlice::result_lines(&part.doc, &evaluated, None)
}

#[test]
fn a_curve_on_the_floor_and_the_wall_make_a_fillet() {
    let (mut part, floor, wall) = room();
    let line = curve_on(&mut part, &floor, [[2.0, 0.0], [2.0, 6.0]]);
    let bodies = part.body_count();
    part.panel(Kind::SymmetricFillet, &picks(&line, &wall));
    assert_eq!(part.shown("sectionMode"), chosen("G2 Curvature"));
    assert_eq!(part.shown("trimType"), chosen("Automatic"));
    assert_eq!(lines(&mut part), ["Side 1: G2", "Side 2: G2"]);
    assert!(
        part.body_count() >= bodies,
        "{} < {bodies}",
        part.body_count()
    );
}

#[test]
fn the_panel_shows_all_options_again() {
    let (mut part, floor, wall) = room();
    let line = curve_on(&mut part, &floor, [[2.0, 0.0], [2.0, 6.0]]);
    let options: [Field; 7] = [
        ("sectionMode", chosen("G3 Curvature")),
        ("curvatureSide", chosen("Side 1")),
        ("flowInterior", chosen("Default")),
        ("modifyRange", ON),
        ("rangeStart", typed("0.2")),
        ("rangeEnd", typed("0.8")),
        ("chainSelect", ON),
    ];
    part.panel(
        Kind::SymmetricFillet,
        &[&picks(&line, &wall)[..], &options].concat(),
    );
    for (field, value) in &options[..4] {
        assert_eq!(part.shown(field), *value, "{field}");
    }
    let trim = "Not trimmed: the fillet does not divide both surfaces";
    assert_eq!(lines(&mut part)[2..], [trim]);
}

#[test]
fn only_a_curve_inside_a_surface_is_a_contact_line() {
    let (mut part, _, wall) = room();
    let edge = format!("edge:{}", part.edge([3.0, 0.0, 0.0]));
    let expected = "must lie inside the first surface set";
    part.assert_panel_refused(Kind::SymmetricFillet, &picks(&edge, &wall), expected);
    part.panel(
        Kind::CvCurve,
        &[("points", selected(["0,0,3", "1,0,3", "2,0,3", "3,0,3"]))],
    );
    let free = format!("feature:{}", newest(&part));
    part.assert_panel_refused(Kind::SymmetricFillet, &picks(&free, &wall), "free curve");
    let slice = PartFeatureSlice::new(Kind::SymmetricFillet);
    let mut refused =
        |field, item: &str| slice.pick_refusal(&mut part.doc, &mut part.eval, field, item);
    assert!(
        refused(CONTACT_CURVES, &free)
            .unwrap()
            .contains("free curve")
    );
    assert!(refused(CONTACT_CURVES, &edge).is_none());
    assert!(refused("setB", &free).is_none());
}

#[test]
fn a_chain_adds_the_curves_that_continue_the_line() {
    let (mut part, floor, wall) = room();
    let first = curve_on(&mut part, &floor, [[2.0, 0.0], [2.0, 3.0]]);
    curve_on(&mut part, &floor, [[2.0, 3.0], [2.0, 6.0]]);
    curve_on(&mut part, &floor, [[4.0, 0.0], [4.0, 6.0]]);
    let mut fields = picks(&first, &wall).to_vec();
    fields.push(("chainSelect", ON));
    part.panel(Kind::SymmetricFillet, &fields);
    let PanelValue::Selection(curves) = part.shown(CONTACT_CURVES) else {
        panic!("{:?}", part.shown(CONTACT_CURVES));
    };
    assert_eq!(curves.len(), 2, "{curves:?}");
}

/// The fillet follows its contact line in a recompute.
#[test]
fn an_edit_and_a_wrong_argument() {
    let (mut part, floor, wall) = room();
    let line = curve_on(&mut part, &floor, [[2.0, 0.0], [2.0, 6.0]]);
    let id = |text: &str| -> u64 { text.rsplit(':').next().unwrap().parse().unwrap() };
    let base = json!({
        CONTACT_CURVES: [{ "featureId": id(&line) }],
        "setB": [{ "featureId": id(&wall) }],
    });
    let mut refuse =
        |key, value: Value| part.assert_refused(KIND_SYMMETRIC_FILLET, &base, key, value);
    refuse("sectionMode", json!("chordal"));
    refuse("curvatureSide", json!("side1"));
    refuse("flowControl", json!({ "start": "edgeAlign" }));
    refuse("rangeStart", json!(1.5));
    refuse(CONTACT_CURVES, json!([]));
    let made = part.add(KIND_SYMMETRIC_FILLET, base.clone());
    assert_eq!(lines(&mut part), ["Side 1: G1", "Side 2: G1"], "{made}");
}

#[test]
fn a_field_without_an_effect_is_not_available() {
    let of = |shape| disabled(&[("sectionMode".into(), chosen(shape))].into());
    assert_eq!(of("G1 Circular"), ["curvatureSide", "formFactor"]);
    assert_eq!(of("G1 Tangent"), ["curvatureSide"]);
    assert!(of("G3 Curvature").is_empty());
    let mut values = [("modifyRange".into(), PanelValue::Toggle(false))].into();
    assert!(!is_shown("rangeStart", &values) && is_shown("setB", &values));
    values.insert("modifyRange".into(), ON);
    assert!(is_shown("rangeEnd", &values));
    assert_eq!(COMMAND, super::SYMMETRIC_FILLET_SPEC.meta.command_id);
}
