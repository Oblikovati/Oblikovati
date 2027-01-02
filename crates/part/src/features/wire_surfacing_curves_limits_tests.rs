// SPDX-License-Identifier: GPL-2.0-only
use crate::features::test_args_fixture::{Fixture, fixture};
use serde_json::{Value, json};

fn curve(part: &mut Fixture, points: Value) -> Value {
    let made = part.add("cvCurve", json!({ "points": points, "degree": 2 }));
    json!({ "featureId": made["id"] })
}

fn curves() -> (Fixture, [Value; 2]) {
    let mut part = fixture();
    let straight = curve(&mut part, json!([[0, 0, 0], [2, 0, 0], [4, 0, 0]]));
    let bent = curve(&mut part, json!([[8, 0, 0], [10, 1, 0], [12, 0, 0]]));
    (part, [straight, bent])
}

#[test]
fn a_straight_curve_takes_no_more_than_g1() {
    let (mut part, [straight, bent]) = curves();
    let base = json!({ "curveA": straight, "curveB": bent,
        "continuityA": "g1", "continuityB": "g2" });
    for order in ["g2", "g3"] {
        part.assert_refused("blendCurve", &base, "continuityA", json!(order));
    }
    part.add("blendCurve", base);
    let base = json!({ "points": [[4, 0, 0], [6, 2, 0]] });
    let snap = json!({ "target": straight, "at": "end", "continuity": "g2" });
    part.assert_refused("editPointCurve", &base, "startSnap", snap);
}

#[test]
fn a_straight_edge_of_a_surface_takes_g3() {
    let (mut part, [_, bent]) = curves();
    part.add_surface(20.0, 0.0);
    let edge = json!({ "referenceKey": part.edge([20.0, 3.0, 0.0]) });
    part.add(
        "blendCurve",
        json!({ "curveA": edge, "curveB": bent,
        "continuityA": "g3", "continuityB": "g1" }),
    );
}

#[test]
fn a_degree_has_room_for_both_ends() {
    let (mut part, [_, bent]) = curves();
    let mut other = curve(&mut part, json!([[20, 0, 0], [22, 1, 0], [24, 0, 0]]));
    let snap = |target: &Value, at| json!({ "target": target, "at": at, "continuity": "g3" });
    let args = json!({ "points": [[12, 0, 0], [20, 0, 0]], "degree": 7,
        "startSnap": snap(&bent, "end"), "endSnap": snap(&other, "start") });
    part.assert_refused("editPointCurve", &args, "degree", json!(6));
    other = part.add("editPointCurve", args);
    let lower = json!({ "id": other["id"], "args": { "degree": 3 } });
    let refused = part.request("features.edit", &lower).unwrap_err();
    assert!(
        refused.contains("at least 7 for G3 at the start and G3"),
        "{refused}"
    );
}
