// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::{Fixture, fixture};
use oblikovati_api::wire::METHOD_BODY_LIST as LIST;
use serde_json::{Value, json};

fn two_bodies() -> (Fixture, Value) {
    let mut part = fixture();
    part.add_box();
    part.add_surface(40.0, 0.0);
    let list = part.request(LIST, &json!({})).unwrap();
    (part, list["bodies"].clone())
}

fn refusal(part: &mut Fixture, method: &str, args: Value) -> String {
    part.request(method, &args).unwrap_err().to_string()
}

#[test]
fn a_request_reads_a_part_of_the_keys_in_their_sequence() {
    let (mut part, bodies) = two_bodies();
    for (kind, list) in [(FACE, "faceKeys"), (EDGE, "edgeKeys")] {
        let all = bodies[0][list].as_array().unwrap();
        for (first, count, wanted) in [(0, 0, &all[..]), (1, 2, &all[1..3]), (1, 0, &all[1..])] {
            let args = json!({
                "bodyKey": bodies[0]["key"], "kind": kind, "first": first, "count": count,
            });
            let reply = part.request(KEYS, &args).unwrap();
            assert_eq!(reply["keys"], json!(wanted), "{kind} {first} {count}");
            assert_eq!(reply["total"], json!(all.len()));
        }
    }
    let after = json!({ "bodyKey": bodies[0]["key"], "kind": FACE, "first": 99, "count": 0 });
    assert_eq!(part.request(KEYS, &after).unwrap()["keys"], json!([]));
}

#[test]
fn a_key_tells_its_body_its_kind_and_its_place() {
    let (mut part, bodies) = two_bodies();
    let keys = json!([
        bodies[1]["faceKeys"][0],
        bodies[0]["edgeKeys"][3],
        bodies[1]["key"],
    ]);
    let reply = part.request(OWNERS, &json!({ "keys": keys })).unwrap();
    for (owner, (body, kind, index)) in
        reply["owners"]
            .as_array()
            .unwrap()
            .iter()
            .zip([(1, FACE, 0), (0, EDGE, 3), (1, "body", 0)])
    {
        assert_eq!(owner["bodyKey"], bodies[body]["key"]);
        assert_eq!(owner["bodyIndex"], json!(body));
        assert_eq!(
            (&owner["kind"], &owner["index"]),
            (&json!(kind), &json!(index))
        );
    }
}

#[test]
fn a_wrong_request_names_the_value() {
    let (mut part, bodies) = two_bodies();
    let key = &bodies[0]["key"];
    let lost = json!({ "keys": [key, "00ff"] });
    assert!(refusal(&mut part, OWNERS, lost).contains("00ff"));
    let range = |kind: &str, first: i64, count: i64| json!({ "bodyKey": key, "kind": kind, "first": first, "count": count });
    for (args, wanted) in [
        (range("vertex", 0, 0), "vertex"),
        (range(FACE, -1, 0), "first -1"),
        (range(FACE, 0, -2), "count -2"),
        (
            json!({ "bodyKey": "00", "kind": FACE, "first": 0, "count": 0 }),
            "00",
        ),
    ] {
        let refused = refusal(&mut part, KEYS, args);
        assert!(refused.contains(wanted), "{refused}: expected {wanted}");
    }
}

/// A dense mesh has many keys, and a caller of the list can leave them out.
#[test]
fn a_body_list_without_keys_keeps_the_counts() {
    let (mut part, bodies) = two_bodies();
    let short = part.request(LIST, &json!({ "keys": "none" })).unwrap();
    assert!(short["bodies"][0].get("faceKeys").is_none());
    assert!(short["bodies"][0].get("edgeKeys").is_none());
    assert_eq!(short["bodies"][0]["faceCount"], bodies[0]["faceCount"]);
    let all = part.request(LIST, &json!({ "keys": "all" })).unwrap();
    assert_eq!(all["bodies"], bodies);
    let refused = refusal(&mut part, LIST, json!({ "keys": "faces" }));
    assert!(refused.contains("faces"), "{refused}");
}
