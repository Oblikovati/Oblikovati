// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the freeform tools use each of their fields (#4308).
use super::{
    PartFeatureKind as Kind,
    args_fixture::{chosen, fixture, typed},
};
use crate::feature::{freeform::FreeformPrimitive, part::PartFeatureDefinition as Definition};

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
        ("sizeX", typed("10 mm")),
        ("sizeY", typed("20 mm")),
        ("sizeZ", typed("30 mm")),
        ("level", chosen("Level4")),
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
    let plane = [("sizeY", typed("20 mm")), ("level", chosen("Level1"))];
    part.panel(Kind::FreeformPlane, &plane);
    let FreeformPrimitive::Plane(made) = primitive(part.last()) else {
        panic!("{:?}", part.last());
    };
    assert_eq!(
        (made.length_cm, made.width_cm, made.length_faces),
        (7.5, 2.0, 1)
    );
    let ball = [("radius", typed("15 mm")), ("level", chosen("Level3"))];
    part.panel(Kind::FreeformQuadBall, &ball);
    let FreeformPrimitive::Quadball(made) = primitive(part.last()) else {
        panic!("{:?}", part.last());
    };
    assert_eq!((made.radius_cm, made.faces), (1.5, 3));
}

#[test]
fn a_freeform_panel_refuses_values_that_it_cannot_use() {
    let mut part = fixture();
    let level = [("level", chosen("Level9"))];
    part.assert_panel_refused(Kind::FreeformBox, &level, "Level4");
    let flat = [("sizeZ", typed("0 mm"))];
    assert!(part.try_panel(Kind::FreeformBox, &flat).is_err());
    assert!(part.doc.features().features().is_empty());
}
