// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the freeform tools use each of their fields (#4308).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{OFF, chosen, fixture, selected, typed},
};
use crate::feature::{
    freeform::{FreeformCylinderDirection, FreeformCylinderSpec, FreeformPrimitive},
    part::PartFeatureDefinition as Definition,
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};

fn primitive(definition: &Definition) -> &FreeformPrimitive {
    let Definition::Freeform(body) = definition else {
        panic!("{definition:?}");
    };
    &body.primitives()[0]
}

#[test]
fn a_freeform_box_has_three_sizes_and_a_level() {
    let mut part = fixture();
    let values = [
        ("plane", selected(["origin/plane/xy"])),
        ("sizeX", typed("10 mm")),
        ("sizeY", typed("20 mm")),
        ("sizeZ", typed("30 mm")),
        ("faces", typed("4")),
    ];
    part.panel(Kind::FreeformBox, &values);
    let FreeformPrimitive::Box(made) = primitive(part.last()) else {
        panic!("{:?}", part.last());
    };
    assert_eq!(
        [made.length_cm, made.width_cm, made.height_cm],
        [1.0, 2.0, 3.0]
    );
    assert_eq!(
        [made.length_faces, made.width_faces, made.height_faces],
        [4; 3]
    );
}

#[test]
fn a_freeform_plane_and_a_ball_use_their_fields() {
    let mut part = fixture();
    let plane = [
        ("plane", selected(["origin/plane/xy"])),
        ("sizeY", typed("20 mm")),
        ("faces", typed("1")),
    ];
    part.panel(Kind::FreeformPlane, &plane);
    let FreeformPrimitive::Plane(made) = primitive(part.last()) else {
        panic!("{:?}", part.last());
    };
    assert_eq!(
        (made.length_cm, made.width_cm, made.length_faces),
        (7.5, 2.0, 1)
    );
    let ball = [
        ("plane", selected(["origin/plane/xy"])),
        ("radius", typed("15 mm")),
        ("faces", chosen("3 Span")),
    ];
    part.panel(Kind::FreeformQuadBall, &ball);
    let FreeformPrimitive::Quadball(made) = primitive(part.last()) else {
        panic!("{:?}", part.last());
    };
    assert_eq!((made.radius_cm, made.faces), (1.5, 3));
}

#[test]
fn a_freeform_cylinder_uses_all_fields() {
    let mut part = fixture();
    let values = [
        ("plane", selected(["origin/plane/xz"])),
        ("radius", typed("10 mm")),
        ("height", typed("30 mm")),
        ("direction", chosen("One Side")),
        ("around", typed("6")),
        ("along", typed("3")),
        ("capped", OFF),
    ];
    part.panel(Kind::FreeformCylinder, &values);
    let FreeformPrimitive::Cylinder(made) = primitive(part.last()) else {
        panic!("{:?}", part.last());
    };
    let expected = FreeformCylinderSpec {
        plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XZ),
        radius_cm: 1.0,
        height_cm: 3.0,
        diameter_faces: 6,
        height_faces: 3,
        direction: FreeformCylinderDirection::OneSide,
        capped: false,
        ..FreeformCylinderSpec::default()
    };
    assert_eq!(made, &expected);
}

#[test]
fn a_freeform_sphere_and_a_torus_use_their_fields() {
    let mut part = fixture();
    let sphere = [
        ("plane", selected(["origin/plane/xy"])),
        ("radius", typed("20 mm")),
        ("around", typed("5")),
    ];
    part.panel(Kind::FreeformSphere, &sphere);
    let FreeformPrimitive::Sphere(made) = primitive(part.last()) else {
        panic!("{:?}", part.last());
    };
    assert_eq!((made.radius_cm, made.longitude, made.latitude), (2.0, 5, 4));
    let torus = [
        ("plane", selected(["origin/plane/xy"])),
        ("radius", typed("30 mm")),
        ("ring", typed("5 mm")),
    ];
    part.panel(Kind::FreeformTorus, &torus);
    let FreeformPrimitive::Torus(made) = primitive(part.last()) else {
        panic!("{:?}", part.last());
    };
    assert_eq!((made.radius_cm, made.ring_cm), (3.0, 0.5));
    let thick = [
        ("plane", selected(["origin/plane/xy"])),
        ("radius", typed("10 mm")),
        ("ring", typed("20 mm")),
    ];
    part.assert_panel_refused(Kind::FreeformTorus, &thick, "strictly greater");
}

#[test]
fn a_freeform_panel_refuses_values_that_it_cannot_use() {
    let mut part = fixture();
    let level = [
        ("plane", selected(["origin/plane/xy"])),
        ("faces", chosen("9 Span")),
    ];
    part.assert_panel_refused(Kind::FreeformQuadBall, &level, "4 Span");
    let flat = [
        ("plane", selected(["origin/plane/xy"])),
        ("sizeZ", typed("0 mm")),
    ];
    assert!(part.try_panel(Kind::FreeformBox, &flat).is_err());
    assert!(part.doc.features().features().is_empty());
}
