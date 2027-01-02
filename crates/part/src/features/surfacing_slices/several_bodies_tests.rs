// SPDX-License-Identifier: GPL-2.0-only
//! A feature that replaces two curves and makes a third one (#4405).
use super::{curve_edit::KIND_EDIT_CURVE, curve_fillet::KIND_CURVE_FILLET};
use crate::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingFeatureDefinition, SurfacingFeatureRecipe,
            SurfacingGeometryRef, resolve_curve_ref_before,
        },
    },
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, fixture, selected},
    },
    identity::SemanticReferenceName,
    kernel::body_queries::hex_key,
    surfacing::NurbsCurve3D,
    vec3,
};
use serde_json::{Value, json};

const RADIUS: f64 = 0.5;

/// Two lines from the origin along X and Y, and a fillet between them.
fn with_fillet(trim: bool) -> (Fixture, FeatureId) {
    let mut part = fixture();
    let first = add_line(&mut part, ["0,0,0", "1,0,0", "3,0,0", "4,0,0"]);
    let second = add_line(&mut part, ["0,0,0", "0,1,0", "0,2,0", "0,3,0"]);
    let args = json!({
        "section": "circular", "radius": "5 mm",
        "curve": { "featureId": first }, "second": { "featureId": second },
    });
    part.add(KIND_CURVE_FILLET, args);
    let id = newest(&part);
    set_fillet(&mut part, id, (RADIUS, trim));
    (part, id)
}

fn add_line(part: &mut Fixture, points: [&str; 4]) -> u64 {
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    newest(part).0
}

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

fn surfacing(part: &Fixture, id: FeatureId) -> SurfacingFeatureDefinition {
    match part.doc.features().get(id).unwrap().definition() {
        PartFeatureDefinition::Surfacing(made) => (**made).clone(),
        other => panic!("{other:?}"),
    }
}

fn fillet_recipe(radius: f64, trim: bool) -> CurveEditRecipe {
    CurveEditRecipe::Fillet {
        radius,
        trim,
        form_factor: None,
        plane_normal: None,
    }
}

fn set_fillet(part: &mut Fixture, id: FeatureId, (radius, trim): (f64, bool)) {
    let recipe = fillet_recipe(radius, trim);
    let made = surfacing(part, id).with_curve_edit_recipe(recipe);
    let made = PartFeatureDefinition::Surfacing(Box::new(made));
    part.doc.replace_feature(id, made).unwrap();
}

/// The feature, the body key, and the length of each curve in the part.
fn curves(part: &mut Fixture) -> Vec<(FeatureId, String, f64)> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let slots = evaluated.evaluation().ordered_body_slots();
    let read = |((feature, _), solid): ((FeatureId, u32), &crate::kernel::NamedSolid)| {
        let key = hex_key(solid.body_reference_key(scope, guid).unwrap());
        let edges = solid.edge_reference_keys(scope, guid).unwrap();
        let edge = hex_key(edges.first().unwrap());
        let edge = solid.body_edge_geometry(scope, guid, &edge, true).unwrap();
        let points = edge.curve.bspline.unwrap().poles;
        let ends = [&points[0], &points[points.len() - 1]].map(|p| [p.x, p.y, p.z]);
        (feature, key, vec3::dist(ends[0], ends[1]))
    };
    slots.map(read).collect()
}

fn keys(part: &mut Fixture) -> Vec<String> {
    curves(part).into_iter().map(|(_, key, _)| key).collect()
}

fn assert_lengths(part: &mut Fixture, expected: &[f64]) {
    let found: Vec<_> = curves(part)
        .into_iter()
        .map(|(_, _, length)| length)
        .collect();
    let is_same = found.len() == expected.len()
        && found
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 1e-6);
    assert!(is_same, "{found:?} != {expected:?}");
}

fn failures(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let health = evaluated.evaluation().health().iter();
    let failed = health.filter(|record| !format!("{:?}", record.status).contains("Healthy"));
    failed.map(|record| format!("{record:?}")).collect()
}

/// The arc has the chord of a quarter circle.
fn chord(radius: f64) -> f64 {
    radius * 2.0_f64.sqrt()
}

#[test]
fn a_trim_replaces_both_sources_and_keeps_the_arc() {
    let (mut part, id) = with_fillet(true);
    assert_lengths(&mut part, &[chord(RADIUS), 3.5, 2.5]);
    let made = curves(&mut part);
    assert!(made.iter().all(|(feature, ..)| *feature == id), "{made:?}");
    set_fillet(&mut part, id, (RADIUS, false));
    assert_lengths(&mut part, &[4.0, 3.0, chord(RADIUS)]);
}

#[test]
fn the_bodies_have_different_keys_that_stay() {
    let (mut part, id) = with_fillet(true);
    let before = keys(&mut part);
    let distinct: std::collections::BTreeSet<_> = before.iter().collect();
    assert_eq!(distinct.len(), 3);
    part.eval = crate::eval::PartEvaluationService::new();
    assert_eq!(keys(&mut part), before, "after a complete recompute");
    set_fillet(&mut part, id, (1.0, true));
    assert_lengths(&mut part, &[chord(1.0), 3.0, 2.0]);
    assert_eq!(keys(&mut part), before, "after a changed value");
    let saved = serde_json::to_string(&surfacing(&part, id).recipe()).unwrap();
    let opened: SurfacingFeatureRecipe = serde_json::from_str(&saved).unwrap();
    let opened = SurfacingFeatureDefinition::from_recipe(&opened).unwrap();
    let opened = PartFeatureDefinition::Surfacing(Box::new(opened));
    part.doc.replace_feature(id, opened).unwrap();
    assert_eq!(keys(&mut part), before, "after save and open");
}

#[test]
fn the_first_body_keeps_the_key_of_a_feature_with_one_body() {
    for trim in [false, true] {
        let (mut part, id) = with_fillet(trim);
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        let document = evaluated.document_guid();
        let expected = SemanticReferenceName::new(document, id.0, 4, "base-wire", "body", &[1]);
        let expected = hex_key(&expected.unwrap().encode().unwrap());
        let made = curves(&mut part);
        let arc = made.iter().find(|(feature, ..)| *feature == id).unwrap();
        assert_eq!(arc.1, expected, "trim {trim}");
    }
}

#[test]
fn a_file_without_a_trim_is_the_same_as_before() {
    let (part, id) = with_fillet(false);
    let saved = serde_json::to_value(surfacing(&part, id).recipe()).unwrap();
    let edit = json!({ "op": "fillet", "params": { "radius": RADIUS } });
    assert_eq!(saved["curveEditRecipe"], edit);
    let read = |edit: &Value| serde_json::from_value::<CurveEditRecipe>(edit.clone()).unwrap();
    assert_eq!(read(&edit), fillet_recipe(RADIUS, false));
    let (trimmed, trimmed_id) = with_fillet(true);
    let saved = serde_json::to_value(surfacing(&trimmed, trimmed_id).recipe()).unwrap();
    assert_eq!(saved["curveEditRecipe"]["params"]["trim"], true);
}

#[test]
fn a_fillet_that_does_not_fit_keeps_the_sources() {
    let (mut part, id) = with_fillet(true);
    set_fillet(&mut part, id, (50.0, true));
    assert_lengths(&mut part, &[4.0, 3.0]);
    assert!(
        failures(&mut part).contains("50"),
        "{}",
        failures(&mut part)
    );
}

/// Read the newest curve again as a copy of the curve that `source` names.
fn reversed(part: &mut Fixture, source: &Value) -> Result<Value, String> {
    part.try_add(
        KIND_EDIT_CURVE,
        json!({ "operation": "reverse", "curve": source }),
    )
}

#[test]
fn a_later_feature_reads_and_replaces_the_body_that_its_key_names() {
    let (mut part, id) = with_fillet(true);
    let second = keys(&mut part)[2].clone();
    let source = json!({ "featureId": id.0, "referenceKey": second });
    reversed(&mut part, &source).unwrap();
    assert_eq!(failures(&mut part), "");
    assert_lengths(&mut part, &[chord(RADIUS), 3.5, 2.5]);
    let reversed_id = newest(&part);
    assert_eq!(curves(&mut part)[2].0, reversed_id);
    set_fillet(&mut part, id, (1.0, true));
    assert_lengths(&mut part, &[chord(1.0), 3.0, 2.0]);
    assert_eq!(curves(&mut part)[2].0, reversed_id);
}

#[test]
fn a_reference_to_a_replaced_curve_gives_its_trimmed_part() {
    let (part, id) = with_fillet(true);
    let first = surfacing(&part, id).input_refs().sketch_curve_refs[0].bound_feature_id();
    let source = SurfacingGeometryRef::ModelEdge {
        feature: "a feature of an old file".into(),
        feature_id: first,
        edge_index: 0,
        reference_key: None,
    };
    let snapshot = part.doc.to_eval_snapshot();
    let whole = resolve_curve_ref_before(&snapshot, &source, Some(id)).unwrap();
    let trimmed = resolve_curve_ref_before(&snapshot, &source, None).unwrap();
    let length = |curve: &NurbsCurve3D| {
        let (start, end) = curve.domain();
        vec3::dist(curve.eval(start), curve.eval(end))
    };
    assert!((length(&whole) - 4.0).abs() < 1e-9);
    assert!((length(&trimmed) - 3.5).abs() < 1e-6);
}

#[test]
fn a_reader_of_a_body_that_goes_away_fails_and_the_others_stay() {
    let (mut part, id) = with_fillet(true);
    let made = keys(&mut part);
    let source = json!({ "featureId": id.0, "referenceKey": made[2] });
    reversed(&mut part, &source).unwrap();
    set_fillet(&mut part, id, (RADIUS, false));
    let failed = failures(&mut part);
    assert!(failed.contains("TrimmedSecond"), "{failed}");
    assert!(keys(&mut part).contains(&made[0]), "the arc keeps its key");
    set_fillet(&mut part, id, (RADIUS, true));
    assert_eq!(failures(&mut part), "");
    assert_eq!(keys(&mut part)[..2], made[..2]);
}
