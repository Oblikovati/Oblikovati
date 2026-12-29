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

#[test]
fn a_face_without_trim_stages_is_written_as_before() {
    let written = serde_json::to_string(&sample_patch()).expect("write the body");
    assert!(!written.contains("trimStages"), "{written}");
    let read: BrepBodyModel = serde_json::from_str(&written).expect("open the old body");
    assert_eq!(read, sample_patch());
}

#[test]
fn the_trim_stages_of_a_face_survive_a_save() {
    let mut body = sample_patch();
    body.faces[0].trim_stages = body.faces[0].stages_after_trim();
    body.faces[0].loops = vec![BrepLoopModel::default()];
    body.faces[0].trim_stages = body.faces[0].stages_after_trim();
    let written = serde_json::to_string(&body).expect("write the body");
    let read: BrepBodyModel = serde_json::from_str(&written).expect("open the body");
    let sizes: Vec<usize> = read.faces[0]
        .trim_stages
        .iter()
        .map(|s| s.loops.len())
        .collect();
    assert_eq!(
        sizes,
        [0, 1],
        "no loops before the first trim, one before the second"
    );
    assert_eq!(read, body);
}
