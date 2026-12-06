// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{part::PartFeatureDefinition, work_axis::WorkAxisReference};

#[test]
fn freeform_box_validates_and_roundtrips_v77_v87() {
    let spec = FreeformBoxSpec::default();
    let def = FreeformDefinition::from_box(spec.clone(), true).unwrap();
    let wrapped = PartFeatureDefinition::Freeform(Box::new(def));
    let recipe = wrapped.recipe();
    assert_eq!(recipe.version, 77);
    assert_eq!(PartFeatureDefinition::from_recipe(recipe).unwrap(), wrapped);
    let mut bad = spec;
    bad.length_cm = 0.0;
    assert!(FreeformDefinition::from_box(bad, false).is_err());
}

#[test]
fn freeform_sphere_and_cylinder_roundtrip() {
    let sphere = FreeformDefinition::from_sphere(FreeformSphereSpec::default(), true).unwrap();
    let recipe = PartFeatureDefinition::Freeform(Box::new(sphere.clone())).recipe();
    assert_eq!(recipe.version, 80);
    assert_eq!(
        PartFeatureDefinition::from_recipe(recipe).unwrap(),
        PartFeatureDefinition::Freeform(Box::new(sphere))
    );
    let cyl = FreeformDefinition::from_cylinder(
        FreeformCylinderSpec {
            capped: false,
            diameter_faces: 5,
            symmetry_x: true,
            ..FreeformCylinderSpec::default()
        },
        true,
    )
    .unwrap();
    let recipe = PartFeatureDefinition::Freeform(Box::new(cyl.clone())).recipe();
    assert_eq!(recipe.version, 82);
    assert_eq!(
        PartFeatureDefinition::from_recipe(recipe).unwrap(),
        PartFeatureDefinition::Freeform(Box::new(cyl))
    );
}

#[test]
fn freeform_torus_validates_and_roundtrips_v83_v93() {
    let spec = FreeformTorusSpec::default();
    let def = FreeformDefinition::from_torus(spec.clone(), true).unwrap();
    assert!(def.is_finished());
    assert_eq!(def.primitives().len(), 1);

    let wrapped = PartFeatureDefinition::Freeform(Box::new(def));
    let recipe = wrapped.recipe();
    assert_eq!(recipe.version, 83);
    let restored = PartFeatureDefinition::from_recipe(recipe).unwrap();
    assert_eq!(restored, wrapped);

    let mut self_intersecting = spec.clone();
    self_intersecting.ring_cm = self_intersecting.radius_cm;
    assert!(FreeformDefinition::from_torus(self_intersecting, false).is_err());

    let mut bad_faces = spec;
    bad_faces.ring_faces = 2;
    assert!(FreeformDefinition::from_torus(bad_faces, false).is_err());
}

#[test]
fn freeform_thicken_validates_and_roundtrips_v86_v96() {
    let plane = FreeformDefinition::from_plane(FreeformPlaneSpec::default(), true).unwrap();
    let op = FreeformThickenOp {
        body_index: 0,
        thicken_type: FreeformThickenType::Sharp,
        thickness_cm: DEFAULT_THICKEN_THICKNESS_CM,
        direction: FreeformThickenDirection::Axis(WorkAxisReference::OriginX),
        reverse: true,
    };
    let thickened = plane.with_appended_thicken(op.clone()).unwrap();
    let wrapped = PartFeatureDefinition::Freeform(Box::new(thickened));
    let recipe = wrapped.recipe();
    assert_eq!(recipe.version, 86);
    assert_eq!(PartFeatureDefinition::from_recipe(recipe).unwrap(), wrapped);

    let mut bad_body = op.clone();
    bad_body.body_index = 1;
    assert!(plane.with_appended_thicken(bad_body).is_err());

    let mut bad_thickness = op;
    bad_thickness.thickness_cm = 0.0;
    assert!(plane.with_appended_thicken(bad_thickness).is_err());
}
