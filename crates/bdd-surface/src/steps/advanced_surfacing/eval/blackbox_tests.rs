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

type BoxSideFn = fn(i32, i32) -> (i32, i32, i32);

const BOX_SIDES: [BoxSideFn; 6] = [
    |u, v| (u, v, 0),
    |u, v| (u, v, 2),
    |u, v| (u, 0, v),
    |u, v| (u, 2, v),
    |u, v| (0, u, v),
    |u, v| (2, u, v),
];

fn push_box_quads(
    faces: &mut Vec<FreeformCageFace>,
    id: &mut impl FnMut(i32, i32, i32) -> i64,
    a: i32,
    b: i32,
) {
    let cs = [(a, b), (a + 1, b), (a + 1, b + 1), (a, b + 1)];
    for map in BOX_SIDES {
        let q: Vec<i64> = cs
            .iter()
            .map(|&(u, v)| map(u, v))
            .map(|(x, y, z)| id(x, y, z))
            .collect();
        faces.push(face(&q));
    }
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

fn open_cylinder_cage() -> (Vec<[f64; 3]>, Vec<FreeformCageFace>) {
    let mut verts = Vec::new();
    for z in [0.0, 4.0] {
        for k in 0..4 {
            let a = (k as f64) * std::f64::consts::FRAC_PI_2;
            verts.push([2.0 * a.cos(), 2.0 * a.sin(), z]);
        }
    }
    let faces = (0..4_i64)
        .map(|k| face(&[k, (k + 1) % 4, 4 + (k + 1) % 4, 4 + k]))
        .collect();
    (verts, faces)
}

fn closed_torus_cage() -> (Vec<[f64; 3]>, Vec<FreeformCageFace>) {
    let (mut verts, mut faces) = (Vec::new(), Vec::new());
    for i in 0..4 {
        let u = (i as f64) * std::f64::consts::FRAC_PI_2;
        for j in 0..4 {
            let v = (j as f64) * std::f64::consts::FRAC_PI_2;
            let r = 3.0 + v.cos();
            verts.push([r * u.cos(), r * u.sin(), v.sin()]);
            let (i2, j2) = ((i + 1) % 4, (j + 1) % 4);
            faces.push(face(&[
                (i * 4 + j) as i64,
                (i2 * 4 + j) as i64,
                (i2 * 4 + j2) as i64,
                (i * 4 + j2) as i64,
            ]));
        }
    }
    (verts, faces)
}

#[test]
fn classify_cage_kind_handles_cylinder_torus_and_sculpted_quadball() {
    let (cv, cf) = open_cylinder_cage();
    assert_eq!(classify_cage_kind(&cv, &cf), Some("freeformCylinder"));
    let (tv, tf) = closed_torus_cage();
    assert_eq!(classify_cage_kind(&tv, &tf), None);
    let (mut qv, qf) = closed_quadball_cage();
    qv[0] = [12.0, 0.0, 0.0];
    assert_eq!(classify_cage_kind(&qv, &qf), None);
}

#[test]
fn classify_cage_kind_handles_sculpted_plane_and_tilted_box() {
    let (mut pv, pf) = open_plane_cage();
    pv[4][2] = 3.5;
    assert_eq!(
        classify_cage_kind(&pv, &pf),
        Some(featureargs::KIND_FREEFORM_PLANE)
    );
    let (mut bv, bf) = closed_box_cage();
    let (c, s) = (0.6_f64, 0.8_f64);
    for v in &mut bv {
        let [x, y, z] = *v;
        let (x1, z1) = (c * x + s * z, -s * x + c * z);
        *v = [x1 + 2.0, c * y - s * z1 - 1.0, s * y + c * z1 + 4.0];
    }
    assert_eq!(
        classify_cage_kind(&bv, &bf),
        Some(featureargs::KIND_FREEFORM_BOX)
    );
}

fn freeform_info(id: u64, name: &str) -> FeatureInfo {
    FeatureInfo {
        id,
        name: name.into(),
        kind: "freeform".into(),
        ..Default::default()
    }
}

#[test]
fn repeated_idempotent_freeform_lookup_uses_recorded_kind() {
    let mut world = BddWorld::default();
    let cases = [
        ("Patch1", featureargs::KIND_FREEFORM_PLANE),
        ("Box1", featureargs::KIND_FREEFORM_BOX),
        ("Ball1", featureargs::KIND_FREEFORM_QUAD_BALL),
    ];
    for (i, &(name, kind)) in cases.iter().enumerate() {
        world
            .part
            .named_feature_kinds
            .insert(name.into(), kind.into());
        let resolved = resolve_existing_kind(&world, &freeform_info((i + 1) as u64, name));
        assert_eq!(resolved.as_deref(), Some(kind));
        assert!(
            validate_existing_feature_kind(name, kind, "freeform", resolved.as_deref()).is_ok()
        );
    }
}
