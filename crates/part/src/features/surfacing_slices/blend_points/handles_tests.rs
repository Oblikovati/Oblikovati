// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::{Fixture, fixture};

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

/// A blend from curve A to the start of curve B.
fn blend(at_a: &str) -> (Fixture, u64) {
    let mut part = fixture();
    let mut ids = [0; 2];
    let curves = [
        [
            [0.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
            [4.0, 1.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
        [
            [12.0, 0.0, 0.0],
            [14.0, 1.0, 0.0],
            [16.0, 1.0, 0.0],
            [18.0, 3.0, 0.0],
        ],
    ];
    for (id, points) in ids.iter_mut().zip(curves) {
        let made = part.add("cvCurve", json!({ "points": points, "degree": 3 }));
        *id = made["id"].as_u64().unwrap();
    }
    let made = part.add(
        "blendCurve",
        json!({
            "curveA": { "featureId": ids[0] }, "curveB": { "featureId": ids[1] },
            "continuityA": "g1", "continuityB": "g1", "atA": at_a
        }),
    );
    (part, made["id"].as_u64().unwrap())
}

fn first(part: &Fixture, blend: u64) -> BlendHandle {
    part.doc.blend_handles(&[blend].into()).unwrap().remove(0)
}

fn edit(part: &mut Fixture, blend: u64, args: &Value) {
    part.request("features.edit", &json!({ "id": blend, "args": args }))
        .unwrap();
}

#[test]
fn a_slid_end_stays_on_its_curve_and_keeps_its_way() {
    for end in ["start", "end"] {
        let (mut part, blend) = blend(end);
        let before = first(&part, blend);
        let slid = before.slid([[3.0, 9.0, 5.0], DOWN]);
        // The middle of the cubic curve is at (3, 0.75).
        assert!(dist(slid.at, [3.0, 0.75, 0.0]) < 1e-6, "{slid:?}");
        edit(&mut part, blend, &slid.args);
        let after = first(&part, blend);
        assert!(dist(after.at(), slid.at) < 1e-9);
        let ways = [&before, &after].map(|it| it.tangent().unwrap().0[0] > 0.0);
        assert_eq!(ways[0], ways[1], "{end}");
    }
}

#[test]
fn a_tangent_cannot_be_shorter_than_a_hundredth_of_a_millimetre() {
    let (mut part, blend) = blend("end");
    let before = first(&part, blend);
    let (direction, _) = before.tangent().unwrap();
    for (asked, given) in [(3.0, 3.0), (-2.0, LEAST_TANGENT_CM)] {
        let (length, args) = first(&part, blend).lengthened(asked);
        assert_eq!(length, given);
        edit(&mut part, blend, &args);
        let (now, length) = first(&part, blend).tangent().unwrap();
        assert!((length - given).abs() < 1e-9, "{length} cm");
        assert!(dist(now, direction) < 1e-9, "{now:?}");
    }
}

#[test]
fn the_place_along_a_tangent_follows_the_view_line() {
    let (part, blend) = blend("end");
    let end = first(&part, blend);
    let tip = end.tip(2.0);
    let along = end.along([[tip[0], tip[1], 9.0], DOWN]).unwrap();
    assert!((along - 2.0).abs() < 1e-9, "{along}");
    let (direction, _) = end.tangent().unwrap();
    assert_eq!(end.along([tip, direction]), None);
}
