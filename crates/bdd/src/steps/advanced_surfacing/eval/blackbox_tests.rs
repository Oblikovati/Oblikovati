// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `blackbox` freeform kind classification and idempotency (#4304).

use super::blackbox::{classify_cage_kind, resolve_existing_kind, validate_existing_feature_kind};
use crate::world::BddWorld;
use oblikovati_api::wire::{FeatureInfo, FreeformCageFace, featureargs};

fn face(ids: &[i64]) -> FreeformCageFace {
    FreeformCageFace {
        vertices: Some(ids.to_vec()),
    }
}

fn open_plane_cage() -> (Vec<[f64; 3]>, Vec<FreeformCageFace>) {
    let mut verts = Vec::new();
    for iy in 0..=2 {
        for ix in 0..=2 {
            verts.push([ix as f64, iy as f64, 0.0]);
        }
    }
    let mut faces = Vec::new();
    for iy in 0..2 {
        for ix in 0..2 {
            let a = (iy * 3 + ix) as i64;
            faces.push(face(&[a, a + 1, a + 4, a + 3]));
        }
    }
    (verts, faces)
}

fn push_box_quads(
    faces: &mut Vec<FreeformCageFace>,
    id: &mut impl FnMut(i32, i32, i32) -> i64,
    a: i32,
    b: i32,
) {
    faces.push(face(&[
        id(a, b, 0),
        id(a, b + 1, 0),
        id(a + 1, b + 1, 0),
        id(a + 1, b, 0),
    ]));
    faces.push(face(&[
        id(a, b, 2),
        id(a + 1, b, 2),
        id(a + 1, b + 1, 2),
        id(a, b + 1, 2),
    ]));
    faces.push(face(&[
        id(a, 0, b),
        id(a + 1, 0, b),
        id(a + 1, 0, b + 1),
        id(a, 0, b + 1),
    ]));
    faces.push(face(&[
        id(a, 2, b),
        id(a, 2, b + 1),
        id(a + 1, 2, b + 1),
        id(a + 1, 2, b),
    ]));
    faces.push(face(&[
        id(0, a, b),
        id(0, a, b + 1),
        id(0, a + 1, b + 1),
        id(0, a + 1, b),
    ]));
    faces.push(face(&[
        id(2, a, b),
        id(2, a + 1, b),
        id(2, a + 1, b + 1),
        id(2, a, b + 1),
    ]));
}

fn closed_box_cage() -> (Vec<[f64; 3]>, Vec<FreeformCageFace>) {
    let mut idx = std::collections::BTreeMap::new();
    let mut verts = Vec::new();
    let mut id = |x: i32, y: i32, z: i32| -> i64 {
        *idx.entry((x, y, z)).or_insert_with(|| {
            let i = verts.len() as i64;
            verts.push([x as f64, y as f64, z as f64]);
            i
        })
    };
    let mut faces = Vec::new();
    for a in 0..2 {
        for b in 0..2 {
            push_box_quads(&mut faces, &mut id, a, b);
        }
    }
    (verts, faces)
}

fn closed_quadball_cage() -> (Vec<[f64; 3]>, Vec<FreeformCageFace>) {
    let (mut verts, faces) = closed_box_cage();
    for v in &mut verts {
        let [dx, dy, dz] = [v[0] - 1.0, v[1] - 1.0, v[2] - 1.0];
        let len = (dx * dx + dy * dy + dz * dz).sqrt();
        *v = [5.0 * dx / len, 5.0 * dy / len, 5.0 * dz / len];
    }
    (verts, faces)
}

#[test]
fn validate_existing_feature_kind_rejects_conflated_freeform_kinds() {
    let plane = featureargs::KIND_FREEFORM_PLANE;
    let bx = featureargs::KIND_FREEFORM_BOX;
    assert!(validate_existing_feature_kind("Patch1", plane, "freeform", Some(plane)).is_ok());
    let err = validate_existing_feature_kind("Patch1", plane, "freeform", Some(bx)).unwrap_err();
    assert!(err.contains(bx) && err.contains(plane), "{err}");
    let ambig = validate_existing_feature_kind("Patch1", plane, "freeform", None).unwrap_err();
    assert!(
        ambig.contains("freeform") && ambig.contains(plane),
        "{ambig}"
    );
}

#[test]
fn classify_cage_kind_distinguishes_plane_box_and_quadball() {
    let (pv, pf) = open_plane_cage();
    let (bv, bf) = closed_box_cage();
    let (qv, qf) = closed_quadball_cage();
    assert_eq!(
        classify_cage_kind(&pv, &pf),
        Some(featureargs::KIND_FREEFORM_PLANE)
    );
    assert_eq!(
        classify_cage_kind(&bv, &bf),
        Some(featureargs::KIND_FREEFORM_BOX)
    );
    assert_eq!(
        classify_cage_kind(&qv, &qf),
        Some(featureargs::KIND_FREEFORM_QUAD_BALL)
    );
    assert_eq!(classify_cage_kind(&[], &[]), None);
}

#[test]
fn repeated_idempotent_freeform_lookup_uses_recorded_kind() {
    let mut world = BddWorld::default();
    let cases = [
        ("Patch1", featureargs::KIND_FREEFORM_PLANE),
        ("Box1", featureargs::KIND_FREEFORM_BOX),
        ("Ball1", featureargs::KIND_FREEFORM_QUAD_BALL),
    ];
    for (i, (name, kind)) in cases.iter().enumerate() {
        world
            .part
            .named_feature_kinds
            .insert((*name).into(), (*kind).into());
        let info = FeatureInfo {
            id: (i + 1) as u64,
            name: (*name).into(),
            kind: "freeform".into(),
            ..Default::default()
        };
        let resolved = resolve_existing_kind(&world, &info);
        assert_eq!(resolved.as_deref(), Some(*kind));
        assert!(
            validate_existing_feature_kind(name, kind, "freeform", resolved.as_deref()).is_ok()
        );
    }
}
