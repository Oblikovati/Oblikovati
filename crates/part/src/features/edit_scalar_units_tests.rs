// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for scalar unit conversion in `features.edit` (#4445).

use super::{
    CircularPatternDefinition, CircularPatternRecipe, CircularPatternSpacing, DatumAngle,
    EditFeatureArgs, FeatureDetailResult, METHOD_FEATURES_EDIT, PartDocument,
    PartEvaluationService, PartFeatureDefinition, PartFeatureSlice, ScalarEdit, doc_with_box,
};
use std::collections::BTreeSet;

#[test]
fn features_edit_converts_scalar_units_and_rejects_mismatched_dimensions() {
    let (mut doc, mut eval, ext_id, _, _) = doc_with_box();
    let cp = CircularPatternDefinition::new(CircularPatternRecipe::v1(
        vec![ext_id],
        4,
        DatumAngle::constant(std::f64::consts::TAU).unwrap(),
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        false,
        CircularPatternSpacing::Sweep,
        BTreeSet::new(),
    ))
    .unwrap();
    let cp_id = doc
        .append_feature("CP1", PartFeatureDefinition::CircularPattern(Box::new(cp)))
        .unwrap();
    let edit_scalar = |doc: &mut PartDocument,
                       eval: &mut PartEvaluationService,
                       id: crate::feature::FeatureId,
                       index: i64,
                       value: &str| {
        let req = serde_json::to_string(&EditFeatureArgs {
            id: id.0,
            scalars: Some(vec![ScalarEdit {
                index,
                value: value.into(),
            }]),
            ..EditFeatureArgs::default()
        })
        .unwrap();
        PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &req)
    };
    let detail_scalar = |reply: &str, idx: usize| -> f64 {
        let parsed: FeatureDetailResult = serde_json::from_str(reply).unwrap();
        parsed.feature.scalars.unwrap()[idx].value
    };

    // Length slot: "40 mm" and "25mm" convert to cm; bare "5" stays 5.0 cm; "5 deg" refused.
    let r = edit_scalar(&mut doc, &mut eval, ext_id, 0, "40 mm").unwrap();
    assert!((detail_scalar(&r, 0) - 4.0).abs() < 1.0e-6);
    let r = edit_scalar(&mut doc, &mut eval, ext_id, 0, "25mm").unwrap();
    assert!((detail_scalar(&r, 0) - 2.5).abs() < 1.0e-6);
    let r = edit_scalar(&mut doc, &mut eval, ext_id, 0, "5").unwrap();
    assert!((detail_scalar(&r, 0) - 5.0).abs() < 1.0e-6);
    let err = edit_scalar(&mut doc, &mut eval, ext_id, 0, "5 deg").unwrap_err();
    assert!(err.to_string().contains("5 deg"), "{err}");

    // Angle slot: "60 deg" and "1.5707963 rad" convert to degrees; "5 mm" refused.
    let r = edit_scalar(&mut doc, &mut eval, cp_id, 0, "60 deg").unwrap();
    assert!((detail_scalar(&r, 0) - 60.0).abs() < 1.0e-6);
    let r = edit_scalar(&mut doc, &mut eval, cp_id, 0, "1.5707963267948966 rad").unwrap();
    assert!((detail_scalar(&r, 0) - 90.0).abs() < 1.0e-4);
    let err = edit_scalar(&mut doc, &mut eval, cp_id, 0, "5 mm").unwrap_err();
    assert!(err.to_string().contains("5 mm"), "{err}");

    // Unitless slot: plain "6" accepted; "5 mm" refused.
    let r = edit_scalar(&mut doc, &mut eval, cp_id, 1, "6").unwrap();
    assert!((detail_scalar(&r, 1) - 6.0).abs() < 1.0e-6);
    let err = edit_scalar(&mut doc, &mut eval, cp_id, 1, "5 mm").unwrap_err();
    assert!(err.to_string().contains("5 mm"), "{err}");
}
