// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::freeform::{FreeformCylinderSpec, FreeformPlaneSpec};

#[test]
fn an_old_form_gets_the_number_of_faces_that_its_body_had() {
    let around = |count: u32| {
        let mut can = FreeformPrimitive::Cylinder(FreeformCylinderSpec {
            diameter_faces: count,
            ..Default::default()
        });
        raise_face_counts(&mut can);
        let FreeformPrimitive::Cylinder(can) = can else {
            panic!("expected a cylinder, got {can:?}");
        };
        can.diameter_faces
    };
    assert_eq!([4, 6, 9].map(around), [6, 6, 9]);
}

#[test]
fn a_sheet_had_two_faces_in_each_direction_or_more() {
    let mut sheet = FreeformPrimitive::Plane(FreeformPlaneSpec {
        length_faces: 1,
        width_faces: 5,
        ..Default::default()
    });
    raise_face_counts(&mut sheet);
    let FreeformPrimitive::Plane(sheet) = sheet else {
        panic!("expected a plane, got {sheet:?}");
    };
    assert_eq!([sheet.length_faces, sheet.width_faces], [2, 5]);
}
