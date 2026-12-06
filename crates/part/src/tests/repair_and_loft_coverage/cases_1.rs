// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn repair_bodies_recipe_validation_accessors_and_refusals() {
    let doc: DocumentGuid = "00000000-0000-4000-8000-000000004901".parse().unwrap();
    let key = SemanticReferenceName::new(doc, 7, 4, "sketch-prism", "body", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let mk = |ver, name: &str, ops| RepairBodiesRecipe {
        version: ver,
        source_body: key.clone(),
        source_name: name.into(),
        operations: ops,
        status: RepairBodyStatus::Unchecked,
    };
    let base = RepairBodiesDefinition::from_recipe(mk(1, "Solid1:1", vec![])).unwrap();
    assert_eq!(base.source_body(), key.as_slice());
    assert_eq!(base.body_source(), FeatureId(7));
    assert_eq!(
        (base.source_name(), base.effective_body_name()),
        ("Solid1:1", "Solid1:1")
    );
    assert!(base.operations().is_empty() && base.status() == RepairBodyStatus::Unchecked);
    assert!(
        base.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(7)))
    );

    let warn = base.with_status(RepairBodyStatus::Warning {
        orientation_issues: 4,
    });
    assert_eq!(
        warn.status(),
        RepairBodyStatus::Warning {
            orientation_issues: 4
        }
    );
    let stitched = warn
        .with_operation(
            RepairBodyOperation::StitchBody {
                tolerance_cm: 0.01,
                result_name: "Base".into(),
            },
            RepairBodyStatus::Valid,
        )
        .unwrap();
    assert_eq!(
        (
            stitched.effective_body_name(),
            stitched.recipe().operations.len()
        ),
        ("Base", 1)
    );

    for recipe in [
        mk(2, "S", vec![]),
        mk(1, " ", vec![]),
        mk(1, "A\0B", vec![]),
        mk(
            1,
            "S",
            vec![RepairBodyOperation::UnstitchFaces {
                face_indices: vec![],
            }],
        ),
        mk(
            1,
            "S",
            vec![RepairBodyOperation::UnstitchFaces {
                face_indices: vec![1, 1],
            }],
        ),
        mk(
            1,
            "S",
            vec![RepairBodyOperation::StitchBody {
                tolerance_cm: -0.1,
                result_name: "B".into(),
            }],
        ),
        mk(
            1,
            "S",
            vec![RepairBodyOperation::StitchBody {
                tolerance_cm: 0.1,
                result_name: " ".into(),
            }],
        ),
        mk(
            1,
            "S",
            vec![RepairBodyOperation::HealErrors {
                allowable_change_cm: f64::NAN,
            }],
        ),
    ] {
        assert!(RepairBodiesDefinition::from_recipe(recipe).is_err());
    }
}
