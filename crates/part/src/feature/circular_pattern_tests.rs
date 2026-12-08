// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn fitted_mid_plane_places_the_extra_element_on_the_positive_side() {
    let definition = CircularPatternDefinition::new(CircularPatternRecipe::v1(
        vec![FeatureId(2)],
        4,
        DatumAngle::constant(1.5).unwrap(),
        [1., 2., 3.],
        [0., 0., 1.],
        true,
        CircularPatternSpacing::Fitted,
        BTreeSet::from([2]),
    ))
    .unwrap();
    let parameters = ParameterCollection::new(crate::units::UnitsOfMeasure::default());
    let occurrences = definition.occurrences(&parameters).unwrap();
    assert_eq!(occurrences.len(), 2);
    assert_eq!(occurrences[0].offset, [-1, 0]);
    assert_eq!(occurrences[1].offset, [2, 0]);
    assert_eq!(
        occurrences[0].motion,
        ResolvedBodyMotion::Rotation {
            origin: [1., 2., 3.],
            direction: [0., 0., 1.],
            radians: -0.5,
        },
    );
    assert_eq!(
        occurrences[1].motion,
        ResolvedBodyMotion::Rotation {
            origin: [1., 2., 3.],
            direction: [0., 0., 1.],
            radians: 1.,
        },
    );
}

#[test]
fn v1_recipe_serialization_stays_backward_compatible() {
    let json = r#"{"sources":[2],"count":4,"angle":{"Constant":6.283185307179586},"origin":[0.0,0.0,0.0],"direction":[0.0,1.0,0.0],"mid_plane":false,"spacing":"sweep","suppressed":[]}"#;
    let recipe: CircularPatternRecipe = serde_json::from_str(json).unwrap();
    assert_eq!(recipe.version, 1);
    assert!(!recipe.uses_v2_fields());
    let def = CircularPatternDefinition::new(recipe).unwrap();
    assert_eq!(def.recipe().version, 1);
    let encoded = serde_json::to_string(def.recipe()).unwrap();
    assert!(!encoded.contains("\"version\""));
    assert!(!encoded.contains("\"irregular_members\""));
}

#[test]
fn v2_irregular_member_overrides_angle_across_distribution_change() {
    let mut recipe = CircularPatternRecipe::v1(
        vec![FeatureId(3)],
        4,
        DatumAngle::constant(45.0_f64.to_radians()).unwrap(),
        [0., 0., 0.],
        [0., 1., 0.],
        false,
        CircularPatternSpacing::Between,
        BTreeSet::new(),
    );
    recipe.irregular_members = vec![CircularPatternIrregularMember {
        member_index: 1,
        angle_radians: 60.0_f64.to_radians(),
    }];
    let def = CircularPatternDefinition::new(recipe).unwrap();
    assert_eq!(def.recipe().version, 2);
    let parameters = ParameterCollection::new(crate::units::UnitsOfMeasure::default());
    let angles = def.occurrence_angles(&parameters).unwrap();
    assert_eq!(angles.len(), 3);
    assert!((angles[0].2.to_degrees() - 60.0).abs() < 1e-9);
    assert!((angles[1].2.to_degrees() - 90.0).abs() < 1e-9);
    assert!((angles[2].2.to_degrees() - 135.0).abs() < 1e-9);
}
