// SPDX-License-Identifier: GPL-2.0-only
//! Shared curves for the tests of the `features.add` arguments of Edit Curve.
use crate::{
    codec::PartCodec,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{CurveEditRecipe, SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::test_args_fixture::Fixture,
    surfacing::NurbsCurve3D,
    vec3,
};
use serde_json::{Value, json};

/// Add a curve of degree 3 or less with these control points, and give its reference.
pub(super) fn add_curve(part: &mut Fixture, points: &[[f64; 3]]) -> Value {
    let degree = (points.len() - 1).min(3);
    part.add("cvCurve", json!({ "degree": degree, "points": points }));
    newest(part)
}

pub(super) fn newest(part: &Fixture) -> Value {
    let features = part.doc.features().features();
    json!({ "featureId": features.last().expect("a feature").id().0 })
}

/// Add Edit Curve with its operation and the curve, and the other arguments in `more`.
pub(super) fn edit(part: &mut Fixture, curve: &Value, operation: &str, more: Value) {
    part.add("editCurve", with_curve(curve, operation, more));
}

pub(super) fn with_curve(curve: &Value, operation: &str, mut more: Value) -> Value {
    more["curve"] = curve.clone();
    more["operation"] = json!(operation);
    more
}

pub(super) fn refusal(part: &mut Fixture, args: Value) -> String {
    part.try_add("editCurve", args).expect_err("a refusal")
}

pub(super) fn made(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.last() {
        PartFeatureDefinition::Surfacing(made) => made,
        other => panic!("{other:?}"),
    }
}

/// The curves of the last feature.
pub(super) fn curves(part: &Fixture) -> Vec<NurbsCurve3D> {
    match made(part).operation() {
        SurfacingOperation::Curve3D { curve, .. } => vec![curve.clone()],
        SurfacingOperation::CurvePieces { curves, .. } => curves.clone(),
        _ => panic!("expected curves"),
    }
}

pub(super) fn recipe(part: &Fixture) -> CurveEditRecipe {
    let recipe = made(part).curve_edit_recipe();
    recipe.expect("a recipe").clone()
}

pub(super) fn ends(curve: &NurbsCurve3D) -> [[f64; 3]; 2] {
    let (start, end) = curve.domain();
    [curve.eval(start), curve.eval(end)]
}

pub(super) fn assert_near(read: [f64; 3], wanted: [f64; 3]) {
    let gap = vec3::dist(read, wanted);
    assert!(gap < 1e-6, "{read:?}, expected {wanted:?}");
}

/// A saved and opened file has the same feature.
pub(super) fn assert_saved(part: &Fixture) {
    let file = PartCodec::save_opd(&part.doc).expect("save");
    let opened = PartCodec::load_opd(&file).expect("open");
    let features = opened.features().features();
    assert_eq!(
        features.last().expect("a feature").definition(),
        part.last()
    );
}
