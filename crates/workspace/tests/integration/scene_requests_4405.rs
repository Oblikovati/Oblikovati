// SPDX-License-Identifier: GPL-2.0-only
//! The construction plane, the folders and the selection sets, as an add-in uses them (#4405).

use crate::{
    host_caller::{call, call_err},
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::{types::POINT_LIGHT, wire::*};
use serde_json::{Value, json};

fn plane(part: &mut TestPart) -> Value {
    call(&part.host(), METHOD_CONSTRUCTION_PLANE_GET, json!({}))
}

fn undo(part: &mut TestPart) {
    let id = part.document();
    part.workspace.undo(id).expect("undo");
}

fn world() -> Value {
    json!({
        "workPlaneRef": "", "name": "", "origin": [0.0, 0.0, 0.0],
        "xAxis": [1.0, 0.0, 0.0], "yAxis": [0.0, 1.0, 0.0],
    })
}

#[test]
fn a_request_uses_a_work_plane_and_the_world_axes_again() {
    let mut part = part_mm();
    assert_eq!(plane(&mut part), world());
    let frame = json!({
        "kind": "fixed-frame", "origin": [2.0, 0.0, 0.0],
        "xaxis": [0.0, 1.0, 0.0], "yaxis": [0.0, 0.0, 1.0],
    });
    let made = call(&part.host(), METHOD_WORK_PLANES_CREATE, frame);
    let reference = made["ref"].clone();
    let set = json!({ "workPlaneRef": reference });
    let state = call(&part.host(), METHOD_CONSTRUCTION_PLANE_SET, set);
    assert_eq!(state["workPlaneRef"], reference, "{made}");
    assert_eq!(state["name"], made["name"]);
    assert_eq!(state["origin"], json!([2.0, 0.0, 0.0]));
    assert_eq!(state["yAxis"], json!([0.0, 0.0, 1.0]));
    let id = part.document();
    part.workspace.set_world_axes(id, true);
    assert_eq!(
        plane(&mut part),
        world(),
        "the window went to the world axes"
    );
    let set = json!({ "workPlaneRef": reference });
    assert_eq!(
        call(&part.host(), METHOD_CONSTRUCTION_PLANE_SET, set),
        state
    );
    let empty = json!({"workPlaneRef": ""});
    assert_eq!(
        call(&part.host(), METHOD_CONSTRUCTION_PLANE_SET, empty),
        world()
    );
    undo(&mut part);
    assert_eq!(plane(&mut part), state);
    undo(&mut part);
    assert_eq!(plane(&mut part), world());
}

#[test]
fn an_item_that_is_no_work_plane_is_refused() {
    let mut part = part_mm();
    for item in ["sketch:1", "plane/99", "origin/axis/x"] {
        let request = json!({ "workPlaneRef": item });
        let cause = call_err(&part.host(), METHOD_CONSTRUCTION_PLANE_SET, request);
        assert!(cause.contains("99") || cause.contains(item), "{cause}");
    }
    assert_eq!(plane(&mut part), world());
}

fn curve(part: &mut TestPart, y: f64) {
    let args = json!({"shape": "line", "points": [[0.0, y, 0.0], [2.0, y, 0.0]]});
    let request = json!({"kind": "keypointCurve", "args": args});
    call(&part.host(), METHOD_FEATURES_ADD, request);
}

fn body_keys(part: &mut TestPart) -> Vec<Value> {
    let bodies = call(&part.host(), METHOD_BODY_LIST, json!({}));
    let bodies = bodies["bodies"].as_array().expect("bodies").iter();
    bodies.map(|body| body["key"].clone()).collect()
}

fn select(part: &mut TestPart) -> (Value, Value) {
    let reply = call(
        &part.host(),
        METHOD_SELECTION_SETS_SELECT,
        json!({"name": "all"}),
    );
    let selection = call(&part.host(), METHOD_MODEL_SELECTION, json!({}));
    (reply["count"].clone(), selection["refs"].clone())
}

#[test]
fn a_set_picks_its_visible_bodies_that_a_click_can_select() {
    let mut part = part_mm();
    for y in [0.0, 1.0, 2.0, 3.0] {
        curve(&mut part, y);
    }
    let keys = body_keys(&mut part);
    let create = json!({"name": "all", "members": keys[..3]});
    call(&part.host(), METHOD_SELECTION_SETS_CREATE, create);
    assert_eq!(
        select(&mut part),
        (json!(3), json!(["body/0", "body/1", "body/2"]))
    );
    let layer = json!({"name": "Hidden", "visible": false, "bodyKeys": [keys[0]]});
    call(&part.host(), METHOD_COLLECTIONS_CREATE, layer);
    let layer = json!({"name": "Locked", "referenceLock": true, "bodyKeys": [keys[1]]});
    call(&part.host(), METHOD_COLLECTIONS_CREATE, layer);
    assert_eq!(select(&mut part), (json!(1), json!(["body/2"])));
    let status = part.workspace.status_text();
    for expected in [
        "\"all\"",
        "1 picked, 2 not",
        "(hidden)",
        "(reference layer)",
    ] {
        assert!(status.contains(expected), "{status}");
    }
    let unknown = json!({"name": "roof"});
    let cause = call_err(&part.host(), METHOD_SELECTION_SETS_SELECT, unknown);
    assert!(
        cause.contains("\"roof\"") && cause.contains("1 sets"),
        "{cause}"
    );
}

#[test]
fn a_folder_and_a_set_are_one_undo_step_each() {
    let mut part = part_mm();
    curve(&mut part, 0.0);
    let keys = body_keys(&mut part);
    call(
        &part.host(),
        METHOD_COLLECTIONS_CREATE,
        json!({"name": "A"}),
    );
    let folder = json!({"name": "Roof", "members": ["c1"]});
    call(&part.host(), METHOD_COLLECTION_FOLDERS_CREATE, folder);
    call(
        &part.host(),
        METHOD_SELECTION_SETS_CREATE,
        json!({ "members": keys }),
    );
    undo(&mut part);
    let sets = call(&part.host(), METHOD_SELECTION_SETS_LIST, json!({}));
    assert_eq!(sets, json!({"sets": []}));
    let folders = call(&part.host(), METHOD_COLLECTION_FOLDERS_LIST, json!({}));
    assert_eq!(folders["folders"][0]["members"], json!(["c1"]));
    undo(&mut part);
    let folders = call(&part.host(), METHOD_COLLECTION_FOLDERS_LIST, json!({}));
    assert_eq!(folders, json!({"folders": []}));
}

/// The lights belong to the session, thus an option for one document has no effect.
#[test]
fn a_light_tells_its_source_and_refuses_what_it_cannot_keep() {
    let mut part = part_mm();
    let light = json!({ "definitionType": POINT_LIGHT });
    let added = call(&part.host(), METHOD_LIGHTING_ADD_LIGHT, light);
    let listed = call(&part.host(), METHOD_LIGHTING_LIST_LIGHTS, json!({}));
    assert_eq!(listed["lights"][0]["fromStyle"], true);
    assert!(listed["lights"][1].get("fromStyle").is_none());
    let mut named = added;
    named["name"] = json!("Sun");
    for (method, args, wanted) in [
        (
            METHOD_LIGHTING_LIST_LIGHTS,
            json!({ "document": 7 }),
            "document 7",
        ),
        (
            METHOD_LIGHTING_ADD_LIGHT,
            json!({ "definitionType": POINT_LIGHT, "document": 7 }),
            "document 7",
        ),
        (
            METHOD_LIGHTING_SET_LIGHT,
            json!({ "index": 1, "light": named, "document": 7 }),
            "document 7",
        ),
        (
            METHOD_LIGHTING_SET_LIGHT,
            json!({ "index": 1, "light": named }),
            "Sun",
        ),
    ] {
        let refused = call_err(&part.host(), method, args);
        assert!(refused.contains(wanted), "{refused}: expected {wanted}");
    }
    let after = call(&part.host(), METHOD_LIGHTING_LIST_LIGHTS, json!({}));
    assert_eq!(after, listed);
}
