// SPDX-License-Identifier: GPL-2.0-only
//! The cages of the freeform primitives (#4405).
use super::*;
use crate::feature::freeform::{
    FreeformCylinderSpec, FreeformDefinition, FreeformPlaneSpec, FreeformThickenOp,
    FreeformTorusSpec,
};

fn cage_of(form: &FreeformDefinition) -> SubdCage {
    let plane = crate::feature::work_plane::WorkPlaneOrigin::XZ;
    let form = form.resolve(
        |_| Ok(SketchPlane::from_origin(plane)),
        |_| Ok([0.0, 0.0, 1.0]),
    );
    form_cage(&form.unwrap()).unwrap()
}

#[test]
fn a_capped_cylinder_has_caps_and_all_faces_along_its_axis() {
    let spec = FreeformCylinderSpec {
        diameter_faces: 8,
        height_faces: 3,
        ..FreeformCylinderSpec::default()
    };
    let open = FreeformCylinderSpec {
        capped: false,
        ..spec.clone()
    };
    let faces = |spec| {
        let form = FreeformDefinition::from_cylinder(spec, true).unwrap();
        cage_of(&form).faces.len()
    };
    assert_eq!((faces(spec), faces(open)), (26, 24));
}

/// A cage with more faces than the recipe would be a wrong result without a message.
#[test]
fn a_form_has_the_least_numbers_of_faces_that_its_recipe_can_have() {
    let sheet = FreeformPlaneSpec {
        length_faces: 1,
        width_faces: 1,
        ..FreeformPlaneSpec::default()
    };
    let can = FreeformCylinderSpec {
        diameter_faces: 3,
        height_faces: 1,
        capped: false,
        ..FreeformCylinderSpec::default()
    };
    let ring = FreeformTorusSpec {
        radius_faces: 3,
        ring_faces: 3,
        ..FreeformTorusSpec::default()
    };
    let forms = [
        FreeformDefinition::from_plane(sheet, true),
        FreeformDefinition::from_cylinder(can, true),
        FreeformDefinition::from_torus(ring, true),
    ];
    let faces = forms.map(|form| cage_of(&form.unwrap()).faces.len());
    assert_eq!(faces, [1, 3, 9]);
}

/// The plane XZ has its normal along y, thus the thickness goes along y.
#[test]
fn a_thickened_plane_is_a_closed_cage_on_its_plane() {
    let plane = FreeformDefinition::from_plane(FreeformPlaneSpec::default(), true).unwrap();
    let plate = plane.with_appended_thicken(FreeformThickenOp::default());
    let plate = cage_of(&plate.unwrap());
    let sheet = cage_of(&plane);
    assert_eq!((sheet.faces.len(), plate.faces.len()), (4, 16));
    assert!(sheet.vertices.iter().all(|at| at[1].abs() < 1e-12));
    let far = plate.vertices.iter().filter(|at| at[1].abs() > 0.2);
    assert_eq!(far.count(), 9);
}
