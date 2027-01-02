// SPDX-License-Identifier: GPL-2.0-only
//! Duplicate Object, Duplicate Mirror, and copies of the clipboard (#4405).
use crate::{
    document::PartDocument,
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
    },
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_foundation::DocumentId;
use serde_json::json;

const NEAR: f64 = 1e-9; // tol:display

fn names(part: &Fixture) -> Vec<String> {
    let features = part.doc.features().features().iter();
    features.map(|it| it.name().to_owned()).collect()
}

fn kinds(part: &Fixture) -> Vec<&'static str> {
    let features = part.doc.features().features().iter();
    features.map(|it| it.definition().kind()).collect()
}

/// The least corner of each body, in the sequence of the features.
fn corners(part: &mut Fixture) -> Vec<[f64; 3]> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let bodies = evaluated.evaluation().ordered_body_slots();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let corner = bodies.map(|(_, body)| {
        let [x, y, z, ..] = body.bounding_box(scope, guid).unwrap();
        [x, y, z]
    });
    corner.collect()
}

fn assert_corners(part: &mut Fixture, expected: &[[f64; 3]]) {
    let found = corners(part);
    let gaps = found.iter().zip(expected);
    let gap = gaps
        .map(|(a, b)| crate::vec3::dist(*a, *b))
        .fold(0.0, f64::max);
    assert!(
        found.len() == expected.len() && gap < 1e-6, // tol:display bounding boxes have a margin
        "{found:?} != {expected:?}"
    );
}

/// The key of the body number `place`.
fn key(part: &mut Fixture, place: usize) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let mut bodies = evaluated.evaluation().ordered_bodies();
    let body = bodies.nth(place).unwrap();
    crate::kernel::body_queries::hex_key(body.body_reference_key(scope, guid).unwrap())
}

#[test]
fn three_copies_are_three_features_in_a_row() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    let values = [
        ("objects", selected([patch.as_str()])),
        ("number", typed("3")),
        ("translationX", typed("10 mm")),
    ];
    part.try_panel(Kind::ObjectCopy, &values).unwrap();
    assert_corners(&mut part, &[0.0, 1.0, 2.0, 3.0].map(|x| [x, 0.0, 0.0]));
    let made = names(&part);
    let source = made[made.len() - 4].clone();
    let expected = [2, 3, 4].map(|number| format!("{source}#{number}"));
    assert_eq!(made[made.len() - 3..], expected);
}

/// A new cube is a base feature, and its copy had only the first of the six sides.
#[test]
fn a_copy_of_a_base_feature_has_all_its_faces() {
    let mut part = fixture();
    let size = json!({ "shape": "cube", "width": "1 cm", "depth": "1 cm", "height": "1 cm" });
    let made = part.add("surfacePrimitive", size);
    let object = format!("body:{}", made["id"]);
    let values = [("objects", selected([object.as_str()]))];
    part.try_panel(Kind::ObjectCopy, &values).unwrap();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let bodies = evaluated.evaluation().ordered_bodies();
    let boxes: Vec<_> = bodies
        .map(|body| body.bounding_box(scope, guid).unwrap())
        .collect();
    assert_eq!(boxes.len(), 2);
    let gaps = boxes[0].iter().zip(boxes[1]).map(|(a, b)| (a - b).abs());
    assert!(gaps.fold(0.0, f64::max) < NEAR, "{boxes:?}");
}

#[test]
fn a_copy_stays_and_an_instance_follows_its_source() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    for geometry in ["Copy", "Instance"] {
        let values = [
            ("objects", selected([patch.as_str()])),
            ("translationZ", typed("50 mm")),
            ("geometry", chosen(geometry)),
        ];
        part.try_panel(Kind::ObjectCopy, &values).unwrap();
    }
    assert_eq!(kinds(&part), ["surfacing", "surfacing", "instance"]);
    let source = part.doc.features().features()[0].id();
    let mut other = fixture();
    other.add_surface(8.0, 0.0);
    let other = other.last().clone();
    part.doc.replace_feature(source, other).unwrap();
    assert_corners(
        &mut part,
        &[[8.0, 0.0, 0.0], [0.0, 0.0, 5.0], [8.0, 0.0, 5.0]],
    );
}

#[test]
fn an_edit_of_a_copy_keeps_its_geometry_after_its_source_is_gone() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    let values = [("objects", selected([patch.as_str()]))];
    part.try_panel(Kind::ObjectCopy, &values).unwrap();
    let [source, copy] = [0, 1].map(|at| part.doc.features().features()[at].id());
    part.doc.delete_feature(source).unwrap();
    let moved = json!({ "translation": ["2 cm", "0 cm", "-1 cm"], "scale": ["2", "1", "1"] });
    let request = json!({ "id": copy.0, "args": moved });
    part.request(METHOD_FEATURES_EDIT, &request).unwrap();
    assert_corners(&mut part, &[[2.0, 0.0, -1.0]]);
    assert_eq!(part.shown("translationX"), typed("20 mm"));
    assert_eq!(part.shown("scaleX"), typed("2"));
}

#[test]
fn a_mirror_makes_the_image_at_the_selected_plane() {
    for (plane, corner) in [
        ("XZ", [1.0, -6.0, 2.0]),
        ("YZ", [-7.0, 0.0, 2.0]),
        ("XY", [1.0, 0.0, -2.0]),
    ] {
        let mut part = fixture();
        let patch = part.add_surface(1.0, 2.0);
        let values = [
            ("objects", selected([patch.as_str()])),
            ("mirrorPlane", chosen(plane)),
            ("keepNormals", ON),
        ];
        part.try_panel(Kind::ObjectMirror, &values).unwrap();
        assert_corners(&mut part, &[[1.0, 0.0, 2.0], corner]);
        assert_eq!(part.shown("mirrorPlane"), chosen(plane));
        assert_eq!(part.shown("normals"), chosen("Swap U And V Directions"));
    }
}

#[test]
fn the_panel_refuses_a_number_and_a_scale_without_a_result() {
    let mut part = fixture();
    let patch = part.add_surface(0.0, 0.0);
    for (field, value) in [("number", "0"), ("number", "1001"), ("scaleY", "0")] {
        let values = [
            ("objects", selected([patch.as_str()])),
            (field, typed(value)),
        ];
        let cause = part.try_panel(Kind::ObjectCopy, &values).unwrap_err();
        assert!(cause.contains(field), "{field} {value}: {cause}");
    }
    assert_eq!(part.doc.features().features().len(), 1);
}

#[test]
fn a_solid_is_not_a_source() {
    let mut part = fixture();
    part.add_box();
    let solid = key(&mut part, 0);
    let source = json!({ "source": { "referenceKey": solid } });
    let cause = part.try_add("duplicateObject", source).unwrap_err();
    assert!(cause.contains("a surface or a curve"), "{cause}");
}

#[test]
fn a_paste_needs_no_source_and_works_in_another_part() {
    let mut part = fixture();
    part.add_surface(1.0, 0.0);
    let wanted = key(&mut part, 0);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let copied = part.doc.copied_objects(&evaluated, &[wanted]).unwrap();
    let source = part.doc.features().features()[0].id();
    let name = names(&part)[0].clone();
    part.doc.delete_feature(source).unwrap();
    for _ in 0..2 {
        part.doc.paste_objects(&copied).unwrap();
    }
    assert_eq!(names(&part), [2, 3].map(|it| format!("{name}#{it}")));
    assert_corners(&mut part, &[[1.0, 0.0, 0.0]; 2]);
    let mut other = fixture();
    other.doc = PartDocument::new(DocumentId::new(2).unwrap(), "Other");
    other.doc.paste_objects(&copied).unwrap();
    assert_corners(&mut other, &[[1.0, 0.0, 0.0]]);
}

#[test]
fn a_copied_curve_is_a_curve_with_control_vertices() {
    let mut part = fixture();
    let points = json!([[0, 0, 0], [1, 2, 0], [3, 2, 0], [4, 0, 1]]);
    part.add(
        "cvCurve",
        json!({ "degree": 3, "points": points, "name": "c1" }),
    );
    let values = [
        (
            "objects",
            selected([format!("body:{}", part.doc.features().features()[0].id().0).as_str()]),
        ),
        ("translationY", typed("1 cm")),
    ];
    part.try_panel(Kind::ObjectCopy, &values).unwrap();
    assert_eq!(names(&part), ["c1", "c1#2"]);
    let kind = Kind::from_definition(part.last());
    assert_eq!(kind, Some(Kind::CvCurve));
    let [first, second] = corners(&mut part)[..] else {
        panic!("expected two curves");
    };
    assert!(
        (second[1] - first[1] - 1.0).abs() < NEAR,
        "{first:?} {second:?}"
    );
}
