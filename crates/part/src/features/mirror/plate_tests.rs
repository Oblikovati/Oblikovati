// SPDX-License-Identifier: GPL-2.0-only
//! A mirror of a plate that Thicken made of a surface (#4405).

use crate::feature::FeatureId;
use crate::features::test_args_fixture::{Fixture, fixture};
use serde_json::{Value, json};

const PLATE: &str = "Thicken1";

/// A plate of 5 x 5 x 1 cm.
fn plate() -> Fixture {
    let mut part = fixture();
    let row = |y: f64| [0.0, 2.5, 5.0].map(|x| [x, y, 0.0]);
    let rows = json!({ "uCurves": [row(0.0), row(2.5), row(5.0)] });
    let surface = part.add("networkSurface", rows);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let keys = evaluated.face_reference_keys(FeatureId(surface["id"].as_u64().unwrap()));
    let face = crate::kernel::body_queries::hex_key(&keys.unwrap()[0]);
    let args = json!({ "thickness": "1 cm", "direction": "positive", "operation": "newSolid",
        "faceRefs": [face], "name": PLATE });
    part.add("thicken", args);
    part
}

fn mirror(part: &mut Fixture, mode: &str) -> Value {
    let args = json!({ "sourceFeatures": [PLATE], "mode": mode, "origin": [0, 0, 0],
        "normal": [1, 0, 0] });
    part.try_add("mirror", args).unwrap()
}

/// The feature has no tool that a mirror can use again. The reply and the browser tell it.
#[test]
fn a_mirror_of_the_feature_tells_why_it_has_no_result() {
    let mut part = plate();
    let reply = mirror(&mut part, "");
    assert_eq!(reply["healthy"], false, "{reply}");
    let reason = reply["reason"].as_str().expect("a reason");
    for part in [PLATE, "thicken-offset", "select Solid"] {
        assert!(reason.contains(part), "{part}: {reason}");
    }
    assert_eq!(reply["health"], reason);
}

#[test]
fn a_mirror_of_the_body_makes_a_second_plate() {
    let mut part = plate();
    let reply = mirror(&mut part, "body");
    assert_eq!(reply["healthy"], true, "{reply}");
    assert_eq!(reply["bodies"], 3, "{reply}");
}
