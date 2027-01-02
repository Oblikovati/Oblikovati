// SPDX-License-Identifier: GPL-2.0-only
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, fixture, selected},
};
use serde_json::{Value, json};

const GET: &str = "objectTransforms.get";
const SET: &str = "objectTransforms.set";

/// A curve whose centroid, at X = 3.25 cm, is not the middle of its box, at X = 5 cm.
fn drawn() -> (Fixture, Value) {
    let mut part = fixture();
    let points = selected(["0,0,0", "1,0,0", "2,0,0", "10,0,0"]);
    part.panel(Kind::CvCurve, &[("points", points)]);
    let reply = part.request(GET, &json!({})).unwrap();
    let key = reply["transforms"][0]["bodyKey"].clone();
    (part, key)
}

fn set(part: &mut Fixture, key: &Value, options: Value) -> Result<Value, String> {
    let mut args = options;
    args["bodyKeys"] = json!([key]);
    let reply = part.request(SET, &args);
    let reply = reply.map_err(|cause| cause.to_string())?;
    Ok(reply["transforms"][0].clone())
}

#[test]
fn a_request_puts_the_pivots_at_a_typed_point() {
    let (mut part, key) = drawn();
    let point = json!(["10 mm", "1 cm + 1 cm", "0 mm"]);
    let all = json!({ "operation": "setPivot", "point": point });
    let info = set(&mut part, &key, all).unwrap();
    assert_eq!(info["rotatePivot"], json!([1.0, 2.0, 0.0]));
    assert_eq!(info["scalePivot"], json!([1.0, 2.0, 0.0]));
    assert!(info.get("handle").is_none(), "the handle is at the pivots");

    let one = json!({
        "operation": "setPivot", "point": ["0 mm", "0 mm", "50 mm"],
        "rotatePivot": false, "moveHandle": false,
    });
    let info = set(&mut part, &key, one).unwrap();
    assert_eq!(info["rotatePivot"], json!([1.0, 2.0, 0.0]));
    assert_eq!(info["scalePivot"], json!([0.0, 0.0, 5.0]));
    assert_eq!(
        part.request(GET, &json!({})).unwrap()["transforms"][0],
        info
    );
}

#[test]
fn a_reply_tells_a_handle_that_is_at_no_pivot() {
    let (mut part, key) = drawn();
    let stays = json!({
        "operation": "setPivot", "point": ["0 mm", "0 mm", "50 mm"], "moveHandle": false,
    });
    let info = set(&mut part, &key, stays).unwrap();
    assert_eq!(info["handle"], json!([0.0, 0.0, 0.0]));
}

#[test]
fn a_request_centers_the_pivots_by_each_method() {
    let (mut part, key) = drawn();
    for (method, x) in [
        ("", 3.25),
        ("cvBoundingBox", 5.0),
        ("geometryBoundingBox", 5.0),
    ] {
        let center = json!({ "operation": "centerPivot", "method": method });
        let info = set(&mut part, &key, center).unwrap();
        let found = info["rotatePivot"][0].as_f64().unwrap();
        assert!((found - x).abs() < 1e-6, "{method}: {info}"); // tol:test
    }
}

#[test]
fn a_request_with_an_unusable_option_is_refused_by_its_name() {
    let (mut part, key) = drawn();
    let before = part.request(GET, &json!({})).unwrap();
    for (options, wanted) in [
        (json!({ "operation": "setLocalAxes" }), "setLocalAxes"),
        (json!({ "operation": "setPivot" }), "point []"),
        (
            json!({ "operation": "setPivot", "point": ["1 mm", "", "1 mm"] }),
            "point",
        ),
        (
            json!({ "operation": "setPivot", "point": ["1 deg", "0", "0"] }),
            "point",
        ),
        (
            json!({ "operation": "centerPivot", "point": ["1", "1", "1"] }),
            "point",
        ),
        (
            json!({ "operation": "centerPivot", "method": "middle" }),
            "middle",
        ),
        (
            json!({ "operation": "centerPivot", "axes": "reset" }),
            "axes \"reset\"",
        ),
        (
            json!({ "operation": "centerPivot", "sourceUv": [0.5, 0.5] }),
            "sourceUv",
        ),
        (
            json!({ "operation": "centerPivot", "rotatePivot": false, "scalePivot": false }),
            "rotatePivot false",
        ),
    ] {
        let refused = set(&mut part, &key, options).unwrap_err();
        assert!(refused.contains(wanted), "{refused}: expected {wanted}");
    }
    for keys in [json!([]), json!(["00"])] {
        let args = json!({ "operation": "centerPivot", "bodyKeys": keys });
        assert!(part.request(SET, &args).is_err());
    }
    assert_eq!(part.request(GET, &json!({})).unwrap(), before);
}
