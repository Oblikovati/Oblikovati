// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn multiple_candidate_owners_are_rejected_without_selecting_a_match() {
    let source = FeatureId(1);
    let mut lineage = BodyLineageIndex::default();
    lineage.insert_test_owners(source, &[FeatureId(2), FeatureId(3)]);
    let bodies = BTreeMap::from([(FeatureId(2).into(), true), (FeatureId(3).into(), false)]);
    let result = resolve_reference(&bodies, &lineage, source, b"key", |body| {
        if *body {
            Ok(())
        } else {
            Err("invalid face".into())
        }
    });
    assert!(
        result
            .unwrap_err()
            .contains("expected one available unconsumed body")
    );
}

#[test]
fn failed_body_lookup_retains_the_backend_error_and_reference() {
    let source = FeatureId(1);
    let mut lineage = BodyLineageIndex::default();
    lineage.register(source).unwrap();
    let bodies = BTreeMap::from([(source.into(), ())]);
    let result: Result<(BodySlot, ()), _> =
        resolve_reference(&bodies, &lineage, source, b"key", |_| {
            Err("face is not planar".into())
        });
    let error = result.unwrap_err();
    assert!(error.contains("face is not planar"));
    assert!(error.contains("reference [107, 101, 121]"));
}

#[test]
fn grouped_body_names_follow_one_replacement_and_preserve_its_sibling() {
    use crate::feature::{
        FeatureEvaluationStatus, FeatureHealthRecord, part::PartFeatureEvaluation,
    };
    use std::collections::BTreeSet;

    let source = FeatureId(1);
    let primary = BodySlot::from(source);
    let sibling = BodySlot {
        feature: source,
        output: 7,
    };
    let replacement = FeatureId(3);
    let mut result = PartFeatureEvaluation::<&str, ()>::empty();
    result
        .body_lineage
        .register_outputs(source, BTreeSet::from([sibling, primary]))
        .unwrap();
    result
        .bodies
        .extend([(primary, "left"), (sibling, "right")]);
    result.health.push(FeatureHealthRecord {
        feature: source,
        status: FeatureEvaluationStatus::Healthy,
    });
    assert_eq!(
        result.ordered_bodies().copied().collect::<Vec<_>>(),
        ["left", "right"]
    );
    assert!(result.body_from_source(source).is_err());
    assert!(
        resolve_reference(
            &result.bodies,
            &result.body_lineage,
            source,
            b"shared",
            |_| Ok(())
        )
        .unwrap_err()
        .contains("only one current output")
    );

    result.body_lineage.replace(primary, replacement).unwrap();
    result.bodies.remove(&primary);
    result.bodies.insert(replacement.into(), "left");
    result.health.push(FeatureHealthRecord {
        feature: replacement,
        status: FeatureEvaluationStatus::Healthy,
    });
    let captured = result
        .try_map_bodies(|owner, body| Ok::<_, ()>((owner, *body)))
        .unwrap();
    assert_eq!(
        captured.ordered_bodies().copied().collect::<Vec<_>>(),
        [(source, "right"), (replacement, "left")]
    );
    let resolve = |name: &'static str| {
        resolve_reference(
            &captured.bodies,
            &captured.body_lineage,
            source,
            name.as_bytes(),
            |(_, body)| {
                (*body == name)
                    .then_some(*body)
                    .ok_or_else(|| "unknown name".into())
            },
        )
        .unwrap()
        .0
    };
    assert_eq!(resolve("left"), replacement.into());
    assert_eq!(resolve("right"), sibling);
    let mut restored = captured
        .try_map_owned_bodies(|_, (_, body)| Ok::<_, ()>(body))
        .unwrap();

    restored.body_lineage.retire(sibling);
    restored.bodies.remove(&sibling);
    assert_eq!(
        restored.ordered_bodies().copied().collect::<Vec<_>>(),
        ["left"]
    );
    assert_eq!(restored.body_from_source(source), Ok(&"left"));
}
