// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    features::test_args_fixture::{Fixture, fixture},
    tolerances::CONFUSION_TOL,
    vec3::dist,
};

const PARENT: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [2.0, 1.0, 0.0],
    [4.0, 1.0, 0.0],
    [6.0, 0.0, 0.0],
];

fn add(part: &mut Fixture, kind: &str, args: Value) -> u64 {
    part.add(kind, args)["id"].as_u64().unwrap()
}

/// A curve through points whose start holds the end of a bent curve.
fn snapped() -> (Fixture, [u64; 2]) {
    let mut part = fixture();
    let parent = add(
        &mut part,
        "cvCurve",
        json!({ "points": PARENT, "degree": 3 }),
    );
    let snap = json!({ "target": { "featureId": parent }, "at": "end", "continuity": "g2" });
    let points = json!([[7.0, 0.0, 0.0], [9.0, 2.0, 0.0], [12.0, 3.0, 0.0]]);
    let args = json!({ "points": points, "degree": 3, "startSnap": snap });
    let curve = add(&mut part, "editPointCurve", args);
    (part, [parent, curve])
}

fn only(part: &Fixture, curve: u64) -> BlendAttachment {
    let mut found = part.doc.blend_attachments(&[curve].into()).unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}

fn edit(part: &mut Fixture, feature: u64, args: &Value) {
    let edit = json!({ "id": feature, "args": args });
    part.request("features.edit", &edit).unwrap();
}

fn start(part: &Fixture, curve: u64) -> [f64; 3] {
    part.doc.blend_points(curve).unwrap().unwrap().points()[0]
}

#[test]
fn a_detached_point_keeps_its_place_when_the_parent_moves() {
    let (mut part, [parent, curve]) = snapped();
    let attached = only(&part, curve);
    assert!(dist(attached.at(), PARENT[3]) <= CONFUSION_TOL);
    edit(&mut part, curve, &attached.detached().unwrap());
    assert!(
        part.doc
            .blend_attachments(&[curve].into())
            .unwrap()
            .is_empty()
    );
    let moved = json!({ "points": PARENT.map(|[x, y, z]| [x, y + 5.0, z]) });
    edit(&mut part, parent, &moved);
    assert!(dist(start(&part, curve), PARENT[3]) <= CONFUSION_TOL);
}

#[test]
fn a_new_continuity_keeps_the_attachment() {
    let (mut part, [parent, curve]) = snapped();
    let args = only(&part, curve).with_continuity("g1").unwrap();
    assert_eq!(args["startSnap"]["continuity"], "g1");
    assert_eq!(args["startSnap"]["at"], "end");
    edit(&mut part, curve, &args);
    let moved = json!({ "points": PARENT.map(|[x, y, z]| [x, y + 5.0, z]) });
    edit(&mut part, parent, &moved);
    assert!(dist(start(&part, curve), [6.0, 5.0, 0.0]) <= CONFUSION_TOL);
}

#[test]
fn a_blend_between_two_curves_has_a_continuity_but_no_free_end() {
    let mut part = fixture();
    let a = add(
        &mut part,
        "cvCurve",
        json!({ "points": PARENT, "degree": 3 }),
    );
    let far = PARENT.map(|[x, y, z]| [x + 12.0, y, z]);
    let b = add(&mut part, "cvCurve", json!({ "points": far, "degree": 3 }));
    let args = json!({
        "curveA": { "featureId": a }, "curveB": { "featureId": b },
        "continuityA": "g1", "continuityB": "g1"
    });
    let blend = add(&mut part, "blendCurve", args);
    let ends = part.doc.blend_attachments(&[a, b, blend].into()).unwrap();
    let args: Vec<_> = ends
        .iter()
        .map(|end| end.with_continuity("g3").unwrap())
        .collect();
    assert_eq!(
        args,
        [
            json!({ "continuityA": "g3" }),
            json!({ "continuityB": "g3" })
        ]
    );
    let refusal = ends[0].detached().unwrap_err().to_string();
    assert!(refusal.contains("no free end"), "{refusal}");
}
