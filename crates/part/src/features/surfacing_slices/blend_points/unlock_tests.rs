// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::{Fixture, fixture};

const BENT: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [3.0, 2.0, 1.0],
    [5.0, -1.0, 3.0],
    [9.0, 0.0, 2.0],
];

fn add(part: &mut Fixture, kind: &str, args: Value) -> u64 {
    part.add(kind, args)["id"].as_u64().unwrap()
}

fn flattened(part: &mut Fixture, source: u64) -> u64 {
    let axis = json!({ "curve": { "featureId": source }, "projection": "axis",
        "principalPlane": "xz" });
    add(part, "planarizeCurve", axis)
}

fn shape(part: &Fixture, id: u64) -> NurbsCurve3D {
    let curve = part.doc.surfacing(id).unwrap();
    part.doc.live_curve(id, curve).unwrap().1
}

fn unlock(part: &mut Fixture, flat: u64) {
    let change = part.doc.unlocked_curve(flat).unwrap().unwrap();
    if let Some((id, args)) = change.edit {
        part.request("features.edit", &json!({ "id": id, "args": args }))
            .unwrap();
    }
    part.request("features.delete", &json!({ "id": change.removed }))
        .unwrap();
}

#[test]
fn a_curve_without_its_lock_keeps_the_flat_shape() {
    for kind in ["editPointCurve", "cvCurve"] {
        let mut part = fixture();
        let source = add(&mut part, kind, json!({ "points": BENT, "degree": 3 }));
        assert_eq!(part.doc.unlocked_curve(source).unwrap(), None);
        let flat = flattened(&mut part, source);
        let before = shape(&part, flat);
        unlock(&mut part, flat);
        let after = shape(&part, source);
        assert!(
            is_same_shape(&before, &after),
            "{kind}: {before:?} {after:?}"
        );
        assert!(part.doc.features().get(FeatureId(flat)).is_err());
    }
}

#[test]
fn an_attached_end_out_of_the_plane_refuses_the_unlock() {
    let mut part = fixture();
    let line = add(
        &mut part,
        "cvCurve",
        json!({ "points": [[0, 4, 0], [2, 4, 0]], "degree": 1 }),
    );
    let snap = json!({ "target": { "featureId": line }, "at": "start", "continuity": "g0" });
    let bent = json!({ "points": BENT, "degree": 3, "startSnap": snap });
    let source = add(&mut part, "editPointCurve", bent);
    let flat = flattened(&mut part, source);
    let refused = part
        .doc
        .unlocked_curve(flat)
        .map(|_| ())
        .unwrap_err()
        .to_string();
    // The plane goes through the centroid of the curve, and the end at y = 4 is not there.
    assert!(refused.contains("detach it first"), "{refused}");
}
