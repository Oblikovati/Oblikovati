// SPDX-License-Identifier: GPL-2.0-only
//! A click does not select a body on a reference layer, and `body.faceGeometry` finds a body by
//! its key (#4430).

use crate::{cut_split_4365::split_disc, host_caller::call, part_harness::TestPart};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_command_core::SelectorKind;
use serde_json::json;

const EVERYWHERE: [([f64; 2], bool); 1] = [([0.0, f64::INFINITY], false)];
/// From the right, through the ring first and then through the core.
const ACROSS: [[f64; 3]; 2] = [[10.0, 0.0, 0.5], [-1.0, 0.0, 0.0]];
const ONTO_RING: [[f64; 3]; 2] = [[1.5, 0.0, 10.0], [0.0, 0.0, -1.0]];

fn body_keys(part: &mut TestPart) -> Vec<String> {
    let listed = call(&part.host(), METHOD_BODY_LIST, json!({}));
    let bodies = listed["bodies"].as_array().expect("bodies");
    let key = |body: &serde_json::Value| body["key"].as_str().expect("key").to_owned();
    bodies.iter().map(key).collect()
}

fn seen_body(part: &mut TestPart, line: [[f64; 3]; 2]) -> Option<String> {
    let picked = part.workspace.pick_active_surface(line, &EVERYWHERE);
    picked.expect("surface pick").map(|pick| pick.body_key)
}

fn item(part: &mut TestPart, kind: SelectorKind, line: [[f64; 3]; 2]) -> Option<String> {
    let picked = part
        .workspace
        .pick_active_item(kind, line, &EVERYWHERE, [0.01, 0.0]);
    picked.expect("item pick")
}

/// The bodies on the layer, which is a reference layer when `locked` is true.
fn put_on_layer(part: &mut TestPart, key: &str, locked: bool) -> String {
    let layer =
        json!({ "name": "Layer", "visible": true, "referenceLock": locked, "bodyKeys": [key] });
    let made = call(&part.host(), METHOD_COLLECTIONS_CREATE, layer);
    made["collection"]["id"].as_str().expect("id").to_owned()
}

#[test]
fn a_click_goes_through_a_body_on_a_reference_layer() {
    let mut part = split_disc();
    let ring = seen_body(&mut part, ACROSS).expect("the ring is in front");
    put_on_layer(&mut part, &ring, true);
    let behind = seen_body(&mut part, ACROSS).expect("the core is behind");
    assert_ne!(behind, ring);
    assert_eq!(seen_body(&mut part, ONTO_RING), None);
    for kind in [SelectorKind::Face, SelectorKind::Body] {
        assert_eq!(item(&mut part, kind, ONTO_RING), None, "{kind:?}");
    }
    let edge = [[2.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    assert_eq!(item(&mut part, SelectorKind::Edge, edge), None);
}

#[test]
fn a_click_selects_a_body_on_a_layer_that_is_not_a_reference() {
    let mut part = split_disc();
    let ring = seen_body(&mut part, ONTO_RING).expect("the ring");
    put_on_layer(&mut part, &ring, false);
    assert_eq!(seen_body(&mut part, ONTO_RING), Some(ring));
}

#[test]
fn a_pick_does_not_hide_the_body_of_a_reference_layer() {
    let mut part = split_disc();
    let ring = seen_body(&mut part, ONTO_RING).expect("the ring");
    put_on_layer(&mut part, &ring, true);
    seen_body(&mut part, ONTO_RING);
    let listed = call(&part.host(), METHOD_BODY_LIST, json!({}));
    let bodies = listed["bodies"].as_array().expect("bodies");
    assert!(
        bodies.iter().all(|body| body["visible"] == json!(true)),
        "{listed}"
    );
}

#[test]
fn a_pick_sees_a_layer_change_in_an_open_transaction_and_after_undo() {
    let mut part = split_disc();
    let ring = seen_body(&mut part, ONTO_RING).expect("the ring");
    call(
        &part.host(),
        METHOD_TRANSACTION_BEGIN,
        json!({ "name": "Layers" }),
    );
    let layer = put_on_layer(&mut part, &ring, true);
    assert_eq!(seen_body(&mut part, ONTO_RING), None);
    let unlock = json!({ "id": layer, "referenceLock": false });
    call(&part.host(), METHOD_COLLECTIONS_SET_PROPERTIES, unlock);
    assert_eq!(seen_body(&mut part, ONTO_RING), Some(ring.clone()));
    call(&part.host(), METHOD_TRANSACTION_ABORT, json!({}));
    assert_eq!(seen_body(&mut part, ONTO_RING), Some(ring.clone()));
    put_on_layer(&mut part, &ring, true);
    assert_eq!(seen_body(&mut part, ONTO_RING), None);
    call(&part.host(), METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(seen_body(&mut part, ONTO_RING), Some(ring));
}

#[test]
fn picks_of_one_content_read_one_result() {
    let mut part = split_disc();
    let id = part.document();
    let ring = seen_body(&mut part, ONTO_RING).expect("the ring");
    let before = part.workspace.evaluate_part(id).expect("result");
    seen_body(&mut part, ONTO_RING);
    let after = part.workspace.evaluate_part(id).expect("result");
    assert!(std::sync::Arc::ptr_eq(&before, &after), "no second copy");
    put_on_layer(&mut part, &ring, true);
    let changed = part.workspace.evaluate_part(id).expect("result");
    assert!(!std::sync::Arc::ptr_eq(&before, &changed));
}

fn select(part: &mut TestPart, text: &str) {
    call(&part.host(), METHOD_MODEL_SELECT, json!({ "refs": [text] }));
}

fn selected(part: &mut TestPart) -> serde_json::Value {
    call(&part.host(), METHOD_MODEL_SELECTION, json!({}))["refs"].clone()
}

#[test]
fn a_body_that_goes_onto_a_reference_layer_is_deselected() {
    let mut part = split_disc();
    let ring = seen_body(&mut part, ONTO_RING).expect("the ring");
    let face = item(&mut part, SelectorKind::Face, ONTO_RING).expect("a face of the ring");
    let layer = put_on_layer(&mut part, &ring, false);
    let core = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    let core = item(&mut part, SelectorKind::Face, core).expect("a face of the core");
    let lock = |locked: bool| json!({ "id": layer, "referenceLock": locked });
    for text in [ring.as_str(), face.as_str()] {
        select(&mut part, text);
        call(&part.host(), METHOD_COLLECTIONS_SET_PROPERTIES, lock(true));
        assert_eq!(selected(&mut part), json!([]), "{text}");
        call(&part.host(), METHOD_COLLECTIONS_SET_PROPERTIES, lock(false));
    }
    select(&mut part, &core);
    call(&part.host(), METHOD_COLLECTIONS_SET_PROPERTIES, lock(true));
    assert_eq!(
        selected(&mut part),
        json!([core]),
        "the core is not on the layer"
    );
}

#[test]
fn a_face_is_found_in_the_body_that_the_key_names() {
    let mut part = split_disc();
    let keys = body_keys(&mut part);
    let topology = call(&part.host(), METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let face = |body: usize| topology["bodies"][body]["faces"][0]["key"].clone();
    for (index, key) in keys.iter().enumerate() {
        let by_index = json!({ "bodyIndex": index, "faceKey": face(index) });
        let by_index = call(&part.host(), METHOD_BODY_FACE_GEOMETRY, by_index);
        // The key is more exact than the index, which is that of the other body here.
        let by_key = json!({ "bodyIndex": 1 - index, "bodyKey": key, "faceKey": face(index) });
        let by_key = call(&part.host(), METHOD_BODY_FACE_GEOMETRY, by_key);
        assert_eq!(by_key, by_index);
    }
    let unknown = json!({ "bodyKey": "00ff", "faceKey": face(0) }).to_string();
    let refused = part
        .host()
        .call(METHOD_BODY_FACE_GEOMETRY, unknown.as_bytes());
    let cause = refused.expect_err("no such body").to_string();
    assert!(
        cause.contains("00ff") && cause.contains("one of 2 bodies"),
        "{cause}"
    );
}
