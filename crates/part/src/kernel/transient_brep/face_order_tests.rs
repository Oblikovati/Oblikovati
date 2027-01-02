// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    kernel::transient_brep::build_model_definition_shape,
    surfacing::subd::{SubdCage, subd_to_nurbs_patches},
};

#[test]
fn an_order_gives_the_number_and_the_place_of_a_face() {
    let order = FaceOrder::of(vec![2, 0, 1]);
    assert_eq!(
        [0, 1, 2, 3].map(|place| order.number_at(place)),
        [Some(2), Some(0), Some(1), None]
    );
    assert_eq!(
        [0, 1, 2, 3].map(|number| order.place_of(number)),
        [Some(1), Some(2), Some(0), None]
    );
}

#[test]
fn the_same_order_needs_no_list() {
    let order = FaceOrder::of(vec![0, 1, 2]);
    assert_eq!(order, FaceOrder::default());
    assert_eq!((order.number_at(2), order.place_of(2)), (Some(2), Some(2)));
}

/// The sewing moves the faces of a closed form, and each one still gives its surface (#4405).
#[test]
fn a_face_of_a_sewn_form_has_the_number_of_its_surface() {
    let cage = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    let form = subd_to_nurbs_patches(&cage, 2).unwrap().brep_body;
    let built = build_model_definition_shape(&form).unwrap();
    assert_ne!(built.face_order, FaceOrder::default());
    let read = crate::kernel::body_queries::shape_to_brep_model(&built.shape, false, true).unwrap();
    assert_eq!(read.faces.len(), form.faces.len());
    for (place, face) in read.faces.iter().enumerate() {
        let number = built.face_order.number_at(place).unwrap();
        let poles = |face: &crate::feature::non_parametric_base::BrepFaceModel| {
            face.surface.bspline.as_ref().unwrap().poles.clone()
        };
        assert_eq!(poles(face), poles(&form.faces[number]), "face {place}");
    }
}

#[test]
fn a_shape_with_an_unknown_surface_is_refused() {
    let plane = |at| {
        let corners = (at, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let plane = crate::surfacing::primary_surfaces::primitive_plane(
            corners.0, corners.1, corners.2, 1.0, 1.0,
        );
        build_model_definition_shape(&plane.unwrap().to_brep_body_model())
            .unwrap()
            .shape
    };
    let surfaces = |shape: &Shape| {
        let faces = collect_unique_shapes(shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
        vec![(0, surface_of(&faces[0]).unwrap())]
    };
    let [one, other] = [[0.0; 3], [5.0; 3]].map(plane);
    assert_eq!(
        FaceOrder::read(&one, &surfaces(&one)),
        Ok(FaceOrder::default())
    );
    let refused = FaceOrder::read(&one, &surfaces(&other)).unwrap_err();
    assert!(refused.contains("face 0 of the shape"), "{refused}");
}
