// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::part::PartFeatureDefinition;
use crate::feature::work_plane::{WorkPlaneDefinition, WorkPlaneRecipe};
use crate::identity::{DocumentGuid, SemanticReferenceName};
use std::f64::consts::FRAC_PI_2;

fn body_key(doc: DocumentGuid) -> Vec<u8> {
    SemanticReferenceName::new(doc, 1, 4, "extrude", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn bend_part_validates_all_methods_and_roundtrips_v75_v85() {
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let base = BendPartRecipe {
        version: 1,
        body: body_key(doc),
        sketch: DocumentSketchId(2),
        line_entity: SketchEntityId(3),
        method: BendMethod::RadiusAndAngle,
        radius_cm: 1.0,
        angle_rad: FRAC_PI_2,
        arc_length_cm: FRAC_PI_2,
        side: BendSide::First,
        direction: BendDirection::Up,
        bend_minimum: true,
    };
    let def = BendPartDefinition::from_recipe(base.clone()).unwrap();
    assert!((def.radius_cm() - 1.0).abs() < 1e-12);
    assert!((def.angle_rad() - FRAC_PI_2).abs() < 1e-12);
    assert!((def.arc_length_cm() - FRAC_PI_2).abs() < 1e-12);
    assert!(
        def.reads()
            .keys()
            .contains(&FeatureReadKey::Feature(FeatureId(1)))
    );
    assert!(def.reads().keys().contains(&FeatureReadKey::Sketch(2)));

    let from_arc = BendPartDefinition::from_recipe(BendPartRecipe {
        method: BendMethod::RadiusAndArcLength,
        angle_rad: 0.0,
        ..base.clone()
    })
    .unwrap();
    assert!((from_arc.angle_rad() - FRAC_PI_2).abs() < 1e-12);

    let from_arc_angle = BendPartDefinition::from_recipe(BendPartRecipe {
        method: BendMethod::ArcLengthAndAngle,
        radius_cm: 0.0,
        ..base.clone()
    })
    .unwrap();
    assert!((from_arc_angle.radius_cm() - 1.0).abs() < 1e-12);

    for bad in [
        BendPartRecipe {
            version: 2,
            ..base.clone()
        },
        BendPartRecipe {
            sketch: DocumentSketchId(0),
            ..base.clone()
        },
        BendPartRecipe {
            line_entity: SketchEntityId(0),
            ..base.clone()
        },
        BendPartRecipe {
            radius_cm: 0.0,
            ..base.clone()
        },
        BendPartRecipe {
            angle_rad: 0.0,
            ..base.clone()
        },
        BendPartRecipe {
            angle_rad: 2.0 * PI,
            ..base.clone()
        },
    ] {
        assert!(BendPartDefinition::from_recipe(bad).is_err());
    }

    let wrapped = PartFeatureDefinition::BendPart(Box::new(def));
    assert_eq!(wrapped.kind(), "bend-part");
    let recipe: WorkPlaneRecipe = wrapped.recipe();
    assert_eq!(recipe.version, 75);
    let restored = WorkPlaneDefinition::from_recipe(recipe).unwrap();
    assert_eq!(restored, wrapped);
}
