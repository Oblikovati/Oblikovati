// SPDX-License-Identifier: GPL-2.0-only
//! The exact geometry of the faces, edges, and vertices of a block and a cylinder.
use super::EvaluatedPart;
use super::surface_pick_tests::part_with;
use crate::kernel::{BlendNamedTopology, NamedSolid, ReferenceShape};
use martensite_tkmath::gp::{Axis2, Direction3, Point3};
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis};
use serde_json::json;

fn shapes(part: &EvaluatedPart) -> Vec<ReferenceShape> {
    let (feature, _) = part.live_body_slots()[0];
    let mut keys = part.face_reference_keys(feature).unwrap();
    keys.extend(part.subentity_reference_keys(feature).unwrap());
    let text = |key: &Vec<u8>| crate::kernel::body_queries::hex_key(key);
    keys.iter()
        .map(|key| part.reference_shape(&text(key)).unwrap())
        .collect()
}

#[test]
fn a_block_has_outward_planes_at_the_centre_of_each_face() {
    let (_, part) = part_with(&json!({"kind": "block", "min": [0, 0, 0], "max": [2, 4, 6]}));
    let all = shapes(&part);
    let planes: Vec<_> = all
        .iter()
        .filter_map(|shape| match shape {
            ReferenceShape::Plane { at, normal, .. } => Some((*at, *normal)),
            _ => None,
        })
        .collect();
    assert_eq!(planes.len(), 6);
    for (at, normal) in planes {
        // From the centre of the block to the centre of a face is the outward direction.
        let out = [at[0] - 1.0, at[1] - 2.0, at[2] - 3.0];
        let reach: f64 = out.iter().zip(normal).map(|(a, b)| a * b).sum();
        let length = out[0].hypot(out[1]).hypot(out[2]);
        assert!(
            length > 0.9 && (reach - length).abs() < 1e-9,
            "{at:?} {normal:?}"
        );
    }
    let count = |wanted: fn(&ReferenceShape) -> bool| all.iter().filter(|s| wanted(s)).count();
    assert_eq!(count(|s| matches!(s, ReferenceShape::Line { .. })), 12);
    assert_eq!(count(|s| matches!(s, ReferenceShape::Point { .. })), 8);
}

#[test]
fn a_cylinder_has_its_axis_and_circles_that_look_out_of_the_solid() {
    let axes = Axis2::new(
        Point3::new(1.0, 0.0, 0.0),
        Direction3::new(0.0, 0.0, 1.0).unwrap(),
    );
    let solid = BRepPrimAPIMakeCylinder::with_axes(axes.unwrap(), 2.0, 6.0).solid();
    let (_, part) = part_with(&json!({"kind": "block", "min": [0, 0, 0], "max": [1, 1, 1]}));
    let (scope, document) = (part.scope(), part.document_guid());
    let feature = part.health()[0].feature;
    let shape = solid.unwrap().into();
    let topology = BlendNamedTopology::from_derived(scope, document, feature, shape, None).unwrap();
    let body = NamedSolid::Derived(Box::new(topology));
    let mut keys = body.face_reference_keys(scope, document).unwrap();
    keys.extend(body.subentity_reference_keys(scope, document).unwrap());
    let mut circles = 0;
    let mut cylinders = 0;
    for key in keys {
        match body.reference_shape(scope, document, &key).unwrap() {
            ReferenceShape::Cylinder { at, axis, radius } => {
                cylinders += 1;
                assert!(
                    (at[0] - 1.0).abs() < 1e-9 && (at[2] - 3.0).abs() < 1e-9,
                    "{at:?}"
                );
                assert!((axis[2].abs() - 1.0).abs() < 1e-12 && (radius - 2.0).abs() < 1e-12);
            }
            ReferenceShape::Circle { center, normal, .. } => {
                circles += 1;
                let out = if center[2] > 3.0 { 1.0 } else { -1.0 };
                assert!((normal[2] - out).abs() < 1e-9, "{center:?} {normal:?}");
            }
            _ => {}
        }
    }
    assert_eq!((cylinders, circles), (1, 2));
}

#[test]
fn an_unknown_key_and_a_wrong_work_feature_are_refused_by_name() {
    let (_, part) = part_with(&json!({"kind": "block", "min": [0, 0, 0], "max": [1, 1, 1]}));
    for wrong in [
        "",
        "+z",
        "00ff",
        "plane/99",
        "plane/x",
        "tree/1",
        "ucs/1",
        "ucs/99/xy",
        "ucs/1/nope",
    ] {
        let refused = part.reference_shape(wrong).unwrap_err().to_string();
        assert!(refused.contains(&format!("{wrong:?}")), "{refused}");
    }
}

#[test]
fn a_ucs_resolves_its_planes_axes_and_origin_point() {
    let mut doc = crate::PartDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "U");
    let mut eval = crate::PartEvaluationService::new();
    let req = json!({
        "kind": "ucs",
        "args": {
            "origin": [1.0, 2.0, 3.0],
            "xDirection": [0.0, 1.0, 0.0],
            "yDirection": [0.0, 0.0, 1.0]
        }
    });
    crate::PartFeatureSlice::dispatch_wire(
        &mut doc,
        &mut eval,
        oblikovati_api::wire::METHOD_FEATURES_ADD,
        &req.to_string(),
    )
    .unwrap();
    let part = eval.evaluate(&mut doc).unwrap();
    let id = part.health()[0].feature.0;
    let resolved = part.datum_ucs(part.health()[0].feature).unwrap();
    assert_eq!(resolved.origin, [1.0, 2.0, 3.0]);
    assert_eq!(resolved.z_dir, [1.0, 0.0, 0.0]);

    for (suffix, expected_normal, expected_across) in [
        ("xy", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ("plane/xy", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ("yz", [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ("plane/yz", [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ("xz", [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        ("plane/xz", [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
    ] {
        let entity = format!("ucs/{id}/{suffix}");
        assert_eq!(
            part.reference_shape(&entity).unwrap(),
            ReferenceShape::Plane {
                at: [1.0, 2.0, 3.0],
                normal: expected_normal,
                across: expected_across,
            },
            "{entity}"
        );
    }
    assert_eq!(
        part.reference_shape(&format!("ucs/{id}/axis/x")).unwrap(),
        ReferenceShape::Line {
            at: [1.0, 2.0, 3.0],
            along: [0.0, 1.0, 0.0],
        }
    );
    assert_eq!(
        part.reference_shape(&format!("ucs/{id}/axis/y")).unwrap(),
        ReferenceShape::Line {
            at: [1.0, 2.0, 3.0],
            along: [0.0, 0.0, 1.0],
        }
    );
    assert_eq!(
        part.reference_shape(&format!("ucs/{id}/axis/z")).unwrap(),
        ReferenceShape::Line {
            at: [1.0, 2.0, 3.0],
            along: [1.0, 0.0, 0.0],
        }
    );
    assert_eq!(
        part.reference_shape(&format!("ucs/{id}/point/center"))
            .unwrap(),
        ReferenceShape::Point {
            at: [1.0, 2.0, 3.0],
        }
    );
    assert!(part.reference_shape(&format!("ucs/{id}/unknown")).is_err());
}
