// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::primary_surfaces::primitive_plane;

fn plane(at: [f64; 3], size: f64) -> NurbsSurfacePatch {
    primitive_plane(at, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], size, size).unwrap()
}

#[test]
fn a_part_of_a_surface_is_on_it_and_a_parallel_surface_is_not() {
    let used = plane([0.0; 3], 4.0);
    assert!(is_on(&used, &plane([0.5, 0.0, 0.0], 1.0)));
    assert!(!is_on(&used, &plane([0.0, 0.0, 0.1], 1.0)));
}

#[test]
fn a_reference_without_its_key_keeps_its_number() {
    let face = |reference_key| SurfacingGeometryRef::SurfaceBody {
        feature: "Revolve1".into(),
        feature_id: Some(FeatureId(2)),
        face_index: 3,
        reference_key,
    };
    assert_eq!(face(Some("0a".into())).with_number_only(), face(None));
}

#[test]
fn a_wrong_number_is_found_only_in_another_order() {
    use crate::{
        identity::SemanticReferenceName,
        kernel::{body_queries::hex_key, transient_brep::FaceOrder},
    };
    let document = "33330000-0000-4000-8000-000000000001".parse().unwrap();
    let name = SemanticReferenceName::new(document, 2, 1, "base-surface", "face", &[1]);
    let key = hex_key(&name.unwrap().encode().unwrap());
    let mut live = LiveInputs::default();
    assert!(!has_other_number(&live, &key, 0));
    live.set_face_order(FeatureId(2), FaceOrder::of(vec![1, 0, 2]));
    assert!(has_other_number(&live, &key, 0));
    assert!(!has_other_number(&live, &key, 2));
}
