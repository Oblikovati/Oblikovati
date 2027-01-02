// SPDX-License-Identifier: GPL-2.0-only
//! The requests for the folders and for the selection sets.
use crate::{codec::PartCodec, locators::tests::Model};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

/// A part with two curves and the layers A, B and C.
fn part() -> (Model, [String; 2]) {
    let line = |y: f64| json!({"shape": "line", "points": [[0.0, y, 0.0], [2.0, y, 0.0]]});
    let mut model = Model::with("keypointCurve", &line(0.0));
    model.add("keypointCurve", &line(1.0));
    for name in ["A", "B", "C"] {
        model.call(METHOD_COLLECTIONS_CREATE, &json!({ "name": name }));
    }
    let keys = [0, 1].map(|at| model.body_key(at));
    (model, keys)
}

fn refusal(model: &mut Model, method: &str, request: Value, words: &[&str]) {
    let before = model.doc.generation();
    let cause = model.ask(method, &request).unwrap_err();
    assert!(words.iter().all(|word| cause.contains(word)), "{cause}");
    assert_eq!(model.doc.generation(), before, "{cause}");
}

fn members(model: &mut Model) -> Vec<(String, Value)> {
    let list = model
        .ask(METHOD_COLLECTION_FOLDERS_LIST, &json!({}))
        .unwrap();
    let folders = list["folders"].as_array().unwrap().iter();
    let row = |it: &Value| (it["id"].as_str().unwrap().to_owned(), it["members"].clone());
    folders.map(row).collect()
}

fn folder(id: &str, members: Value) -> (String, Value) {
    (id.into(), members)
}

#[test]
fn folders_take_layers_and_folders_and_stay_in_the_file() {
    let (mut model, _) = part();
    assert!(members(&mut model).is_empty());
    let request = json!({"name": "Roof", "members": ["c2", "c1"]});
    let made = model
        .ask(METHOD_COLLECTION_FOLDERS_CREATE, &request)
        .unwrap();
    assert_eq!(
        made,
        json!({"folder": {"id": "f1", "name": "Roof", "members": ["c2", "c1"]}})
    );
    model.call(METHOD_COLLECTION_FOLDERS_CREATE, &json!({"name": "All"}));
    model.call(
        METHOD_COLLECTION_FOLDERS_MOVE,
        &json!({"ids": ["f1", "c3"], "folder": "f2"}),
    );
    let inside = [
        folder("f1", json!(["c2", "c1"])),
        folder("f2", json!(["f1", "c3"])),
    ];
    assert_eq!(members(&mut model), inside);
    let saved = PartCodec::save_opd(&model.doc).unwrap();
    let opened = PartCodec::load_opd(&saved).unwrap();
    assert_eq!(opened.layer_folders(), model.doc.layer_folders());
    model.call(METHOD_COLLECTION_FOLDERS_MOVE, &json!({"ids": ["f1"]}));
    model.call(METHOD_COLLECTIONS_DELETE, &json!({"id": "c2"}));
    assert_eq!(
        members(&mut model),
        [folder("f1", json!(["c1"])), folder("f2", json!(["c3"]))]
    );
    let reply = model
        .ask(METHOD_COLLECTION_FOLDERS_DELETE, &json!({"id": "f1"}))
        .unwrap();
    assert_eq!(reply, json!({"ok": true}));
    assert_eq!(members(&mut model), [folder("f2", json!(["c3"]))]);
}

#[test]
fn a_folder_request_with_a_bad_value_changes_nothing() {
    let (mut model, _) = part();
    model.call(
        METHOD_COLLECTION_FOLDERS_CREATE,
        &json!({"name": "Roof", "members": ["c1"]}),
    );
    model.call(
        METHOD_COLLECTION_FOLDERS_CREATE,
        &json!({"name": "In", "members": ["c1"]}),
    );
    let m = &mut model;
    let create = METHOD_COLLECTION_FOLDERS_CREATE;
    refusal(
        m,
        create,
        json!({"name": "Roof"}),
        &["\"Roof\"", "a new name"],
    );
    refusal(
        m,
        create,
        json!({"name": "N", "members": ["c9"]}),
        &["members \"c9\""],
    );
    refusal(
        m,
        create,
        json!({"name": "N", "members": ["c1", "c1"]}),
        &["one time"],
    );
    let step = METHOD_COLLECTION_FOLDERS_MOVE;
    refusal(m, step, json!({"ids": []}), &["ids []"]);
    refusal(
        m,
        step,
        json!({"ids": ["c1"], "folder": "f9"}),
        &["folder \"f9\"", "2 folders"],
    );
    refusal(
        m,
        step,
        json!({"ids": ["f1"], "folder": "f1"}),
        &["folder \"f1\""],
    );
    refusal(
        m,
        step,
        json!({"ids": ["f1"], "folder": "f2"}),
        &["not in it"],
    );
    refusal(
        m,
        METHOD_COLLECTION_FOLDERS_DELETE,
        json!({"id": "c1"}),
        &["id \"c1\""],
    );
}

#[test]
fn a_color_comes_and_goes() {
    let (mut model, _) = part();
    model.call(METHOD_COLLECTION_FOLDERS_CREATE, &json!({"name": "Roof"}));
    let color = json!({"r": 200, "g": 40, "b": 10, "opacity": 1.0});
    for (method, id, field) in [
        (METHOD_COLLECTION_FOLDERS_SET_PROPERTIES, "f1", "folder"),
        (METHOD_COLLECTIONS_SET_PROPERTIES, "c1", "collection"),
    ] {
        let set = model
            .ask(method, &json!({"id": id, "color": color}))
            .unwrap();
        assert_eq!(set[field]["color"]["g"], 40, "{set}");
        let both = json!({"id": id, "color": color, "clearColor": true});
        refusal(&mut model, method, both, &["clearColor true"]);
        let clear = model
            .ask(method, &json!({"id": id, "clearColor": true}))
            .unwrap();
        assert!(clear[field].get("color").is_none(), "{clear}");
    }
    let set = METHOD_COLLECTION_FOLDERS_SET_PROPERTIES;
    let named = model
        .ask(set, &json!({"id": "f1", "name": "Hood"}))
        .unwrap();
    assert_eq!(named["folder"]["name"], "Hood");
    let thin = json!({"id": "f1", "color": {"r": 1, "g": 1, "b": 1, "opacity": 0.5}});
    refusal(&mut model, set, thin, &["opacity 0.5"]);
    refusal(&mut model, set, json!({"id": "f9"}), &["\"f9\""]);
}

fn sets(model: &mut Model) -> Value {
    model.ask(METHOD_SELECTION_SETS_LIST, &json!({})).unwrap()["sets"].clone()
}

#[test]
fn a_request_makes_and_changes_a_selection_set() {
    let (mut model, [a, b]) = part();
    assert_eq!(sets(&mut model), json!([]));
    let create = json!({"members": [b.to_uppercase(), a], "exclusive": true});
    let made = model.ask(METHOD_SELECTION_SETS_CREATE, &create).unwrap();
    assert_eq!(
        made["set"],
        json!({"name": "set#1", "exclusive": true, "members": [b, a]})
    );
    let name = json!({"name": "set#1"});
    let copy = model.ask(METHOD_SELECTION_SETS_DUPLICATE, &name).unwrap();
    assert_eq!(
        copy["set"],
        json!({"name": "set#1#2", "exclusive": false, "members": [b, a]})
    );
    let one = json!({"name": "set#1#2", "members": [a]});
    model.call(METHOD_SELECTION_SETS_SET_MEMBERS, &one);
    let exclusive = json!({"name": "set#1#2", "exclusive": true});
    model.call(METHOD_SELECTION_SETS_SET_EXCLUSIVE, &exclusive);
    assert_eq!(sets(&mut model)[0]["members"], json!([b]));
    let saved = PartCodec::save_opd(&model.doc).unwrap();
    let opened = PartCodec::load_opd(&saved).unwrap();
    assert_eq!(opened.selection_sets(), model.doc.selection_sets());
    model.call(METHOD_SELECTION_SETS_DELETE, &name);
    assert_eq!(sets(&mut model).as_array().unwrap().len(), 1);
}

#[test]
fn a_set_request_with_a_bad_value_changes_nothing() {
    let (mut model, [a, _]) = part();
    let create = METHOD_SELECTION_SETS_CREATE;
    model.call(create, &json!({"name": "hood", "members": [a]}));
    let m = &mut model;
    refusal(
        m,
        create,
        json!({"name": "hood", "members": [a]}),
        &["\"hood\" already exists"],
    );
    refusal(
        m,
        create,
        json!({"name": "roof", "members": []}),
        &["members []"],
    );
    refusal(
        m,
        create,
        json!({"name": "roof", "members": ["0a"]}),
        &["\"0a\"", "2 bodies"],
    );
    refusal(
        m,
        create,
        json!({"name": "roof", "members": [a, a]}),
        &["one time"],
    );
    for (method, request) in [
        (
            METHOD_SELECTION_SETS_SET_MEMBERS,
            json!({"name": "roof", "members": [a]}),
        ),
        (
            METHOD_SELECTION_SETS_SET_EXCLUSIVE,
            json!({"name": "roof", "exclusive": true}),
        ),
        (METHOD_SELECTION_SETS_DUPLICATE, json!({"name": "roof"})),
        (METHOD_SELECTION_SETS_DELETE, json!({"name": "roof"})),
    ] {
        refusal(m, method, request, &["\"roof\"", "1 sets"]);
    }
}
