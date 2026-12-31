// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{Shell, Solid},
};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

fn cube() -> Shape {
    let mut maker = BRepPrimAPIMakeBox::from_sizes(2.0, 2.0, 2.0).expect("box");
    maker.shape().expect("box shape").clone()
}

/// A solid with one shell of `faces`.
fn solid_of(faces: &[Shape]) -> Shape {
    let builder = BRepBuilder::default();
    let (mut shell, mut solid) = (Shell::default(), Solid::default());
    builder.make_shell(&mut shell);
    for face in faces {
        builder.add(&mut shell, face).expect("add a face");
    }
    builder.make_solid(&mut solid);
    builder.add(&mut solid, &shell).expect("add the shell");
    solid.into()
}

/// The answer, after a comparison with the check of the complete topology.
fn is_accepted(body: &Shape) -> bool {
    let accepted = require_closed_solids(body, "test").is_ok();
    assert_eq!(accepted, require_valid_topology(body, "test").is_ok());
    accepted
}

#[test]
fn a_closed_solid_is_accepted() {
    assert!(is_accepted(&cube()));
    assert!(is_accepted(&solid_of(
        &entities(&cube(), ShapeEnum::Face).expect("faces")
    )));
}

#[test]
fn a_solid_without_one_face_is_refused() {
    let faces = entities(&cube(), ShapeEnum::Face).expect("faces");
    assert!(!is_accepted(&solid_of(&faces[1..])));
}

#[test]
fn a_solid_with_one_reversed_face_is_refused() {
    let mut faces = entities(&cube(), ShapeEnum::Face).expect("faces");
    faces[0] = faces[0].reversed();
    assert!(!is_accepted(&solid_of(&faces)));
}

#[test]
fn a_body_without_a_solid_is_refused() {
    let faces = entities(&cube(), ShapeEnum::Face).expect("faces");
    let refusal = require_closed_solids(&faces[0], "one face").expect_err("no solid");
    assert!(refusal.contains("one face: expected at least one solid"));
}
