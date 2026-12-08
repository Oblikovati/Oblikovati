// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::part::PartFeatureDefinition;

fn sample_patch() -> BrepBodyModel {
    BrepBodyModel {
        solid: false,
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(BsplineSurfaceModel {
                    degree_u: 1,
                    degree_v: 1,
                    poles_u: 2,
                    poles_v: 2,
                    poles: vec![
                        BsplinePoint3 {
                            x: 0.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        BsplinePoint3 {
                            x: 0.0,
                            y: 1.0,
                            z: 0.0,
                        },
                        BsplinePoint3 {
                            x: 1.0,
                            y: 0.0,
                            z: 0.0,
                        },
                        BsplinePoint3 {
                            x: 1.0,
                            y: 1.0,
                            z: 0.0,
                        },
                    ],
                    weights: None,
                    knots_u: vec![0.0, 0.0, 1.0, 1.0],
                    knots_v: vec![0.0, 0.0, 1.0, 1.0],
                    periodic_u: false,
                    periodic_v: false,
                }),
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn recipe_round_trips_with_expected_versions() {
    let def =
        NonParametricBaseDefinition::new(sample_patch(), NonParametricBaseOutputType::Surface)
            .expect("valid definition");
    let wrapped = PartFeatureDefinition::NonParametricBase(Box::new(def.clone()));
    let recipe = wrapped.recipe();
    assert_eq!(recipe.version, 87);
    let restored = PartFeatureDefinition::from_recipe(recipe).expect("restore");
    assert_eq!(restored, wrapped);
}

#[test]
fn empty_definition_is_rejected() {
    let err = NonParametricBaseDefinition::new(
        BrepBodyModel::default(),
        NonParametricBaseOutputType::Surface,
    )
    .unwrap_err();
    assert!(err.contains("at least one lump, face, or edge"));
}
