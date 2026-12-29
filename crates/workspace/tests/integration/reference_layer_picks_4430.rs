// SPDX-License-Identifier: GPL-2.0-only
//! A click does not select a body on a reference layer (#4430).

use crate::{cut_split_4365::split_disc, host_caller::call, part_harness::TestPart};
use oblikovati_api::{wire::*};
use oblikovati_command_core::SelectorKind;
use serde_json::json;

const EVERYWHERE: [([f64; 2], bool); 1] = [([0.0, f64::INFINITY], false)];
/// From the right, through the ring first and then through the core.
const ACROSS: [[f64; 3]; 2] = [[10.0, 0.0, 0.5], [-1.0, 0.0, 0.0]];
const ONTO_RING: [[f64; 3]; 2] = [[1.5, 0.0, 10.0], [0.0, 0.0, -1.0]];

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
