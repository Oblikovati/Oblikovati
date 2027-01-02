// SPDX-License-Identifier: GPL-2.0-only
//! The user knows a feature by its name and not by its number (#4432).
use super::FeatureNames;
use crate::{
    PartDocument, PartEvaluationService, PartFeatureSlice, feature::FeatureId,
    features::PartFeatureKind,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;

#[test]
fn a_text_gets_the_names_and_keeps_an_unknown_number() {
    let names = [(7, "Fixture".to_owned())].into();
    let names = FeatureNames(std::sync::Arc::new(names));
    let text = names.put_in("datum FeatureId(7): needs FeatureId(8) and FeatureId(");
    assert_eq!(text, "datum Fixture: needs FeatureId(8) and FeatureId(");
    assert_eq!(names.put_in("no feature"), "no feature");
}

#[test]
fn a_failure_without_a_text_does_not_look_healthy() {
    let names = FeatureNames::default();
    assert_eq!(names.of_cause("  "), super::NO_CAUSE);
    assert_eq!(names.of_cause("no body"), "no body");
}

#[test]
fn a_blocked_plane_names_the_plane_that_it_needs_also_after_a_rename() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    let mut eval = PartEvaluationService::new();
    let offset = |doc: &mut PartDocument, eval: &mut _, base: &str| {
        let base = PanelValue::Selection(vec![base.into()]);
        let distance = PanelValue::Expression("2 cm".into());
        let values = [
            ("base_plane".to_owned(), base),
            ("distance".to_owned(), distance),
        ]
        .into();
        let slice = PartFeatureSlice::new(PartFeatureKind::WorkPlaneOffset);
        slice.create_from_panel(doc, eval, &values).unwrap();
        doc.features().features().last().unwrap().id()
    };
    let first: FeatureId = offset(&mut doc, &mut eval, "origin/plane/xy");
    let second = offset(&mut doc, &mut eval, &format!("plane/{}", first.0));
    let third = offset(&mut doc, &mut eval, &format!("plane/{}", second.0));
    doc.rename_feature(second, "Middle").unwrap();
    doc.set_suppressed(first, true).unwrap();
    for name in ["Base", "Table"] {
        doc.rename_feature(first, name).unwrap();
        let evaluated = eval.evaluate(&mut doc).unwrap();
        let reason = |plane| evaluated.feature_health_summary(plane);
        let expected = "expected an available current plane";
        assert_eq!(reason(second), format!("datum {name}: {expected}"));
        assert_eq!(reason(third), "blocked by Middle");
    }
}
