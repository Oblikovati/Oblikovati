// SPDX-License-Identifier: GPL-2.0-only
//! Curve Fillet through its panel and its `features.add` arguments (#4405).
use super::{super::surfacing_kind_from_def, COMMAND, KIND_CURVE_FILLET, disabled};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
    surfacing::NurbsCurve3D,
    vec3,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

const TOL: f64 = 1e-9;
type Field = (&'static str, PanelValue);

/// Two lines from the origin along X and Y, and the selection of both.
fn corner() -> (Fixture, [Field; 2]) {
    let mut part = fixture();
    let along = ["0,0,0", "1,0,0", "3,0,0", "4,0,0"];
    let across = ["0,0,0", "0,1,0", "0,2,0", "0,3,0"];
    let picks = [("curve", along), ("second", across)].map(|(field, points)| {
        part.panel(Kind::CvCurve, &[("points", selected(points))]);
        (field, selected([&format!("feature:{}", newest(&part))]))
    });
    (part, picks)
}

fn newest(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

fn with(picks: &[Field], more: &[Field]) -> Vec<Field> {
    [picks, more].concat()
}

fn round(part: &Fixture) -> NurbsCurve3D {
    match part.last() {
        PartFeatureDefinition::Surfacing(made) => match made.operation() {
            SurfacingOperation::Curve3D { curve, .. } => curve.clone(),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn middle(curve: &NurbsCurve3D) -> [f64; 3] {
    let (start, end) = curve.domain();
    curve.eval(0.5 * (start + end))
}

#[test]
fn the_default_makes_a_round_of_5_mm_and_keeps_the_curves() {
    let (mut part, picks) = corner();
    part.panel(Kind::CurveFillet, &picks);
    let made = round(&part);
    for step in 0..=8 {
        let at = made.eval(f64::from(step) / 8.0);
        assert!(
            (vec3::dist(at, [0.5, 0.5, 0.0]) - 0.5).abs() < TOL,
            "{at:?}"
        );
    }
    assert_eq!(part.body_count(), 3);
    assert_eq!(part.shown("trim"), chosen("Off"));
    assert_eq!(part.shown("section"), chosen("G1 Tangent"));
}

/// The form factor moves the ends and keeps the middle, which the radius gives.
#[test]
fn the_form_factor_keeps_the_middle_of_the_round() {
    let (mut part, picks) = corner();
    let before = part.clone_of();
    let circular = ("section", chosen("G1 Circular"));
    part.panel(Kind::CurveFillet, &with(&picks, &[circular]));
    let arc = round(&part);
    part = before;
    part.panel(
        Kind::CurveFillet,
        &with(&picks, &[("formFactor", typed("2"))]),
    );
    let conic = round(&part);
    assert!(vec3::dist(middle(&arc), middle(&conic)) < TOL);
    assert!(conic.eval(0.0)[0] > arc.eval(0.0)[0] + 0.1);
    let tangent = conic.unit_tangent(0.0).unwrap();
    assert!((tangent[0].abs() - 1.0).abs() < TOL, "{tangent:?}");
}

#[test]
fn a_trim_ends_both_curves_at_the_round() {
    let (mut part, picks) = corner();
    part.panel(
        Kind::CurveFillet,
        &with(&picks, &[("trim", chosen("Both Curves"))]),
    );
    assert_eq!(part.body_count(), 3);
    assert_eq!(part.shown("trim"), chosen("Both Curves"));
}

#[test]
fn a_given_plane_must_contain_both_curves() {
    let (mut part, picks) = corner();
    let plane = |axis| ("filletPlane", chosen(axis));
    let wrong = with(&picks, &[plane("X")]);
    part.assert_panel_refused(Kind::CurveFillet, &wrong, "plane");
    part.panel(Kind::CurveFillet, &with(&picks, &[plane("Z")]));
    assert_eq!(part.shown("filletPlane"), chosen("Z"));
}

#[test]
fn a_file_writes_only_the_options_that_are_not_the_default() {
    let read = |text| serde_json::from_value::<CurveEditRecipe>(text).unwrap();
    let old = json!({ "op": "fillet", "params": { "radius": 0.5 } });
    let made = read(old.clone());
    assert_eq!(serde_json::to_value(&made).unwrap(), old);
    let new = json!({ "op": "fillet", "params": {
        "radius": 0.5, "trim": true, "formFactor": 2.0, "planeNormal": [0.0, 0.0, 1.0],
    } });
    assert_eq!(serde_json::to_value(read(new.clone())).unwrap(), new);
}

#[test]
fn a_wrong_argument_is_refused() {
    let (mut part, _) = corner();
    let id = newest(&part);
    let base = json!({
        "curve": { "featureId": id - 1 }, "second": { "featureId": id },
        "radius": "5 mm", "section": "circular",
    });
    part.assert_refused(KIND_CURVE_FILLET, &base, "formFactor", json!(2));
    part.assert_refused(KIND_CURVE_FILLET, &base, "trim", json!("first"));
    part.assert_refused(KIND_CURVE_FILLET, &base, "radius", json!("90 mm"));
}

#[test]
fn a_circular_round_has_no_form_factor() {
    let of = |shape| disabled(&[("section".into(), chosen(shape))].into());
    assert_eq!(of("G1 Circular"), ["formFactor"]);
    assert!(of("G1 Tangent").is_empty());
    assert_eq!(COMMAND, super::CURVE_FILLET_SPEC.meta.command_id);
}

/// Edit Curve made rounds before Curve Fillet had its own panel, thus its rounds open there.
#[test]
fn a_round_of_edit_curve_opens_in_this_panel() {
    let (mut part, picks) = corner();
    part.panel(
        Kind::CurveFillet,
        &with(&picks, &[("section", chosen("G1 Circular"))]),
    );
    let PartFeatureDefinition::Surfacing(made) = part.last() else {
        panic!("{:?}", part.last());
    };
    let mut saved = serde_json::to_value(made.recipe()).unwrap();
    saved["tool"] = json!("editCurve");
    let old = serde_json::from_value(saved).unwrap();
    let old = SurfacingFeatureDefinition::from_recipe(&old).unwrap();
    let old = PartFeatureDefinition::Surfacing(Box::new(old));
    assert_eq!(surfacing_kind_from_def(&old), Some(Kind::CurveFillet));
}
