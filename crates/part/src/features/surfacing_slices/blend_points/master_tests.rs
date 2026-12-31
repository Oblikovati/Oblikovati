// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    features::test_args_fixture::{Fixture, fixture},
    tolerances::CONFUSION_TOL,
    vec3::dist,
};

const SHARED: [f64; 3] = [10.0, 0.0, 0.0];

fn last_id(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

/// Curve B starts at the shared point, and the end of curve A follows it with `continuity`.
fn shared_point(continuity: &str) -> (Fixture, [u64; 2]) {
    let mut part = fixture();
    let own = json!({ "points": [SHARED, [13.0, 2.0, 0.0], [16.0, 0.0, 1.0]], "degree": 3 });
    part.add("editPointCurve", own);
    let b = last_id(&part);
    let follows = json!({
        "points": [[0.0, 0.0, 0.0], [5.0, 3.0, 0.0], [9.0, 1.0, 0.0]],
        "degree": 3,
        "endSnap": { "target": { "featureId": b }, "at": "start", "continuity": continuity }
    });
    part.add("editPointCurve", follows);
    let a = last_id(&part);
    (part, [a, b])
}

fn apply(part: &mut Fixture, change: &MasterChange) {
    let edit = |(id, args): &(u64, Value)| json!({ "id": id, "args": args });
    part.request("features.edit", &edit(&change.freed)).unwrap();
    let (id, index) = change.moved;
    part.request("features.reorder", &json!({ "id": id, "newIndex": index }))
        .unwrap();
    part.request("features.edit", &edit(&change.attached))
        .unwrap();
}

fn points(part: &Fixture, id: u64) -> BlendPoints {
    part.doc.blend_points(id).unwrap().unwrap()
}

#[test]
fn the_follower_becomes_the_master_and_both_shapes_stay() {
    let (mut part, [a, b]) = shared_point("g0");
    let before = [a, b].map(|id| points(&part, id).curve);
    let shown = [a, b].into();
    let change = part.doc.master_change(&shown, (b, 0)).unwrap();
    assert_eq!(change, part.doc.master_change(&shown, (a, 2)).unwrap());
    apply(&mut part, &change);
    for (id, before) in [a, b].into_iter().zip(before) {
        let after = points(&part, id).curve;
        assert_eq!(after.knots.len(), before.knots.len());
        for (new, old) in after.control_points.iter().zip(&before.control_points) {
            assert!(dist(*new, *old) <= CONFUSION_TOL, "{new:?} {old:?}");
        }
    }
    let moved = json!({ "points": [[0.0, 0.0, 0.0], [5.0, 3.0, 0.0], [10.0, 2.0, 1.0]] });
    part.request("features.edit", &json!({ "id": a, "args": moved }))
        .unwrap();
    assert_eq!(points(&part, b).points()[0], [10.0, 2.0, 1.0]);
    let back = part.doc.master_change(&shown, (a, 2)).unwrap();
    assert_eq!(back.freed.0, b);
}

#[test]
fn the_follower_goes_before_a_reader_of_the_master() {
    let (part, [a, b]) = shared_point("g0");
    let mut part = part;
    let shared = part.doc.features().features().len() - 1;
    let reader =
        json!({ "curve": { "featureId": b }, "projection": "axis", "principalPlane": "xy" });
    part.add("planarizeCurve", reader);
    let reader = last_id(&part);
    part.request(
        "features.reorder",
        &json!({ "id": reader, "newIndex": shared }),
    )
    .unwrap();
    let change = part.doc.master_change(&[a, b].into(), (b, 0)).unwrap();
    assert_eq!(change.moved.0, a);
    apply(&mut part, &change);
}

#[test]
fn a_reversal_that_would_change_a_shape_or_an_attachment_is_refused() {
    let (part, [a, b]) = shared_point("g1");
    let refusal = |part: &Fixture, point| {
        let refused = part.doc.master_change(&[a, b].into(), point);
        refused.unwrap_err().to_string()
    };
    assert!(refusal(&part, (b, 0)).contains("only with G0"));
    let (mut part, _) = shared_point("g0");
    assert!(refusal(&part, (b, 1)).contains("got 0"));
    part.add(
        "cvCurve",
        json!({ "points": [[9, 9, 0], [8, 9, 0]], "degree": 1 }),
    );
    let line = last_id(&part);
    let first = part.doc.features().features().len() - 3;
    part.request(
        "features.reorder",
        &json!({ "id": line, "newIndex": first }),
    )
    .unwrap();
    let attach = json!({ "startSnap": { "target": { "featureId": line }, "at": "start" } });
    part.request("features.edit", &json!({ "id": b, "args": attach }))
        .unwrap();
    assert!(refusal(&part, (a, 2)).contains("detach it there first"));
}
