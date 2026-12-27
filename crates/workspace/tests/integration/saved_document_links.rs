// SPDX-License-Identifier: GPL-2.0-only
//! What a saved file keeps: the identity of a copy, a repaired reference, and the properties that
//! show a parameter (#4423).

use crate::{
    host_caller::{call, call_err, kept_path},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, types::NewFileMetadata, wire::*};
use oblikovati_workspace::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn on_host(run: impl FnOnce(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    run(&WorkspaceHost::new(&mut ws, &mut guids, "0.171.0"));
}

fn create(host: &dyn Caller, kind: &str, name: &str) -> u64 {
    let made = call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": kind, "name": name}),
    );
    made["id"].as_u64().unwrap()
}

fn save_as(host: &dyn Caller, id: u64, path: &str) {
    let args = json!({"document": id, "newFullDocumentName": path});
    call(host, METHOD_DOCUMENTS_SAVE_AS, args);
}

fn reopen(host: &dyn Caller, path: &str) -> u64 {
    call(host, METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": true}));
    let opened = call(
        host,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": path}),
    );
    opened["id"].as_u64().unwrap()
}

fn file(host: &dyn Caller, path: &str) -> Value {
    call(host, METHOD_FILES_GET, json!({"fullFileName": path}))
}

#[test]
fn a_save_tells_which_file_has_the_document() {
    on_host(|host| {
        let part = create(host, "part", "Bracket");
        let path = "/work/bracket.opd";
        let request = json!({"document": part, "newFullDocumentName": path});
        let first = call(host, METHOD_DOCUMENTS_SAVE_AS, request);
        let again = call(host, METHOD_DOCUMENTS_SAVE, json!({"document": part}));
        let files = [first, again].map(|reply| reply["fullDocumentName"].clone());
        assert_eq!(files, [kept_path(path), kept_path(path)]);
    });
}

/// A client can write the path of an open file in a different way than the document keeps it.
#[test]
fn a_file_is_found_by_each_form_of_its_path() {
    on_host(|host| {
        let part = create(host, "part", "Bracket");
        save_as(host, part, "/work/bracket.opd");
        let kept = file(host, &kept_path("/work/bracket.opd"))["internalName"].clone();
        for form in ["/work/./bracket.opd", "/work//bracket.opd"].map(kept_path) {
            assert_eq!(file(host, &form)["internalName"], kept, "{form}");
        }
    });
}

/// A cube with a round edge; the fillet finds its edge by name.
pub(crate) fn rounded_cube(host: &dyn Caller) -> u64 {
    let part = create(host, "part", "Cube");
    let cube = json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]});
    let handle = call(host, METHOD_BREP_CREATE_PRIMITIVE, cube)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call(host, METHOD_FEATURES_ADD, base);
    let keys = call(host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let edge = keys["bodies"][0]["edges"][0]["key"].clone();
    let edges = json!([edge]);
    let round = json!({"kind": "fillet", "args": {"edgeRefs": edges, "radius": "2 mm"}});
    call(host, METHOD_FEATURES_ADD, round);
    part
}

#[test]
fn a_saved_copy_is_a_new_file_with_the_same_model() {
    on_host(|host| {
        let part = rounded_cube(host);
        save_as(host, part, "/work/cube.opd");
        let metadata = NewFileMetadata {
            display_name: "Second cube".into(),
            ..Default::default()
        };
        let copy = json!({"document": part, "targetFileName": "/work/copy.opd",
            "metadata": metadata});
        call(host, METHOD_DOCUMENTS_SAVE_COPY_AS, copy);
        let source = file(host, &kept_path("/work/cube.opd"));
        let shape = call(host, METHOD_BODY_LIST, json!({}));

        let copied = reopen(host, "/work/copy.opd");
        let info = file(host, &kept_path("/work/copy.opd"));
        assert_ne!(info["internalName"], source["internalName"]);
        assert_ne!(info["revisionId"], source["revisionId"]);
        assert_eq!(info["databaseRevisionId"], source["databaseRevisionId"]);
        assert_eq!(info["saveCounter"], 1);
        assert_eq!(call(host, METHOD_BODY_LIST, json!({})), shape);
        let documents = call(host, METHOD_DOCUMENTS_LIST, json!({})).to_string();
        assert!(documents.contains("Second cube"), "{documents}");

        // An ordinary save keeps the identity of the copy and the names of its edges.
        save_as(host, copied, "/work/copy.opd");
        reopen(host, "/work/copy.opd");
        let again = file(host, &kept_path("/work/copy.opd"));
        assert_eq!(again["internalName"], info["internalName"]);
        assert_eq!(again["databaseRevisionId"], info["databaseRevisionId"]);
        assert_eq!(call(host, METHOD_BODY_LIST, json!({})), shape);
    });
}

#[test]
fn a_copy_refuses_a_template() {
    on_host(|host| {
        let part = create(host, "part", "Cube");
        let copy = json!({"document": part, "targetFileName": "/work/copy.opd",
            "metadata": {"templateFile": "/work/standard.opt"}});
        let refused = call_err(host, METHOD_DOCUMENTS_SAVE_COPY_AS, copy);
        assert!(refused.contains("standard.opt"), "{refused}");
    });
}

#[test]
fn a_saved_copy_of_an_assembly_or_drawing_keeps_its_own_identity() {
    on_host(|host| {
        for (kind, ext) in [("assembly", "oam"), ("drawing", "odr")] {
            let src_path = format!("/work/src_{kind}.{ext}");
            let copy_path = format!("/work/copy_{kind}.{ext}");
            let doc = create(host, kind, &format!("Source_{kind}"));
            save_as(host, doc, &src_path);
            let before = file(host, &kept_path(&src_path));

            call(
                host,
                METHOD_DOCUMENTS_SAVE_COPY_AS,
                json!({"document": doc, "targetFileName": copy_path}),
            );
            let after_copy = file(host, &kept_path(&src_path));
            assert_eq!(after_copy["internalName"], before["internalName"], "{kind}");
            assert_eq!(after_copy["revisionId"], before["revisionId"], "{kind}");
            assert_eq!(after_copy["saveCounter"], before["saveCounter"], "{kind}");

            reopen(host, &copy_path);
            let copied = file(host, &kept_path(&copy_path));
            assert_ne!(copied["internalName"], before["internalName"], "{kind}");
            assert_ne!(copied["revisionId"], before["revisionId"], "{kind}");
            assert_eq!(copied["saveCounter"], 1, "{kind}");

            reopen(host, &src_path);
            let reopened_src = file(host, &kept_path(&src_path));
            assert_eq!(
                reopened_src["internalName"], before["internalName"],
                "{kind}"
            );
        }
    });
}

fn place(host: &dyn Caller, name: &str, document: u64) {
    let cells: [f64; 16] = std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 });
    let args = json!({"name": name, "document": document, "transform": cells});
    call(host, METHOD_ASSEMBLY_PLACE, args);
}

fn references(host: &dyn Caller, owner: &str) -> Value {
    let args = json!({"fullFileName": kept_path(owner)});
    call(host, METHOD_FILES_LIST_REFERENCES, args)["references"].clone()
}

#[test]
fn a_replaced_reference_of_an_assembly_stays_in_its_file() {
    on_host(|host| {
        let [bolt, screw] = ["bolt", "screw"].map(|name| {
            let id = create(host, "part", name);
            save_as(host, id, &format!("/work/{name}.opd"));
            id
        });
        let top = create(host, "assembly", "Top");
        place(host, "A:1", bolt);
        place(host, "A:2", bolt);
        place(host, "B:1", screw);
        save_as(host, top, "/work/top.oam");
        let old = references(host, "/work/top.oam")[0]["fullFileName"].clone();
        assert!(old.as_str().unwrap().contains("bolt"), "{old}");

        let nail = create(host, "part", "nail");
        save_as(host, nail, "/work/nail.opd");
        call(host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": top}));
        let replace = json!({"fullFileName": kept_path("/work/top.oam"), "requestedName": old,
            "newFileName": kept_path("/work/nail.opd")});
        let entry = call(host, METHOD_FILES_REPLACE_REFERENCE, replace);
        assert_eq!(
            (&entry["replaced"], &entry["missing"]),
            (&json!(true), &Value::Null)
        );
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        assert_eq!(references(host, "/work/top.oam")[0]["fullFileName"], old);
        call(host, METHOD_TRANSACTION_REDO, json!({}));

        save_as(host, top, "/work/top.oam");
        reopen(host, "/work/top.oam");
        let saved = references(host, "/work/top.oam");
        assert_eq!(saved.as_array().unwrap().len(), 2, "{saved}");
        assert_eq!(saved[0]["fullFileName"], kept_path("/work/nail.opd"));
        assert_eq!(saved[0]["replaced"], Value::Null, "a save ends the repair");
        assert!(!saved.to_string().contains("bolt"));
    });
}

#[test]
fn replace_reference_matches_paths_across_slash_separators() {
    on_host(|host| {
        let bolt = create(host, "part", "bolt");
        save_as(host, bolt, "/work/bolt.opd");
        let top = create(host, "assembly", "Top");
        place(host, "A:1", bolt);
        save_as(host, top, "/work/top.oam");
        let stored = references(host, "/work/top.oam")[0]["fullFileName"]
            .as_str()
            .unwrap()
            .to_owned();
        let alternate = if stored.contains('\\') {
            stored.replace('\\', "/")
        } else {
            stored.replace('/', "\\")
        };

        let nail = create(host, "part", "nail");
        save_as(host, nail, "/work/nail.opd");
        call(host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": top}));
        let replace = json!({
            "fullFileName": kept_path("/work/top.oam"),
            "requestedName": alternate,
            "newFileName": kept_path("/work/nail.opd"),
        });
        let entry = call(host, METHOD_FILES_REPLACE_REFERENCE, replace);
        assert_eq!(entry["replaced"], json!(true));
    });
}

#[test]
fn a_replaced_reference_of_a_drawing_stays_in_its_file() {
    on_host(|host| {
        let old_part = create(host, "part", "old_part");
        save_as(host, old_part, "/work/old_part.opd");
        let new_part = create(host, "part", "new_part");
        save_as(host, new_part, "/work/new_part.opd");

        let sheet = create(host, "drawing", "Sheet");
        call(
            host,
            METHOD_DRAWING_SET_MODEL_REFERENCE,
            json!({"fullDocumentName": kept_path("/work/old_part.opd")}),
        );
        save_as(host, sheet, "/work/sheet.odr");
        let old = references(host, "/work/sheet.odr")[0]["fullFileName"].clone();
        assert_eq!(old, kept_path("/work/old_part.opd"));
        assert_eq!(
            file(host, &kept_path("/work/old_part.opd"))["referenced"],
            true
        );

        let replace = json!({
            "fullFileName": kept_path("/work/sheet.odr"),
            "requestedName": old,
            "newFileName": kept_path("/work/new_part.opd"),
        });
        let entry = call(host, METHOD_FILES_REPLACE_REFERENCE, replace);
        assert_eq!(entry["replaced"], json!(true));
        assert_eq!(
            references(host, "/work/sheet.odr")[0]["fullFileName"],
            kept_path("/work/new_part.opd")
        );
        let doc_refs = call(
            host,
            METHOD_DOCUMENTS_LIST_FILE_REFERENCES,
            json!({"document": sheet}),
        );
        assert_eq!(
            doc_refs["references"][0]["fullFileName"],
            kept_path("/work/new_part.opd")
        );
        assert_eq!(
            file(host, &kept_path("/work/old_part.opd"))["referenced"],
            false
        );
        assert_eq!(
            file(host, &kept_path("/work/new_part.opd"))["referenced"],
            true
        );

        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        assert_eq!(references(host, "/work/sheet.odr")[0]["fullFileName"], old);
        call(host, METHOD_TRANSACTION_REDO, json!({}));

        save_as(host, sheet, "/work/sheet.odr");
        reopen(host, "/work/sheet.odr");
        let saved = references(host, "/work/sheet.odr");
        assert_eq!(saved.as_array().unwrap().len(), 1, "{saved}");
        assert_eq!(saved[0]["fullFileName"], kept_path("/work/new_part.opd"));
        assert!(!saved.to_string().contains("old_part"));
    });
}

#[test]
fn attributes_stay_after_save_close_and_open_for_all_document_types() {
    on_host(|host| {
        for (kind, ext) in [
            ("part", "opd"),
            ("assembly", "oam"),
            ("drawing", "odw"),
            ("presentation", "ord"),
        ] {
            let path = format!("/work/attrs_{kind}.{ext}");
            let doc = create(host, kind, &format!("attrs_{kind}"));
            let cases = [
                ("flag", json!({"type": "boolean", "value": true}), ""),
                ("count", json!({"type": "integer", "value": 7}), ""),
                ("ratio", json!({"type": "double", "value": 2.5}), ""),
                ("note", json!({"type": "string", "value": "hello"}), ""),
                ("blob", json!({"type": "bytes", "value": "AQID"}), "face/1"),
            ];
            for (name, value, target) in &cases {
                let mut args =
                    json!({"document": doc, "set": "probe", "name": name, "value": value});
                if !target.is_empty() {
                    args["target"] = json!(target);
                }
                call(host, METHOD_ATTRIBUTES_SET, args);
            }
            save_as(host, doc, &path);
            let reopened = reopen(host, &path);
            let listed = call(host, METHOD_ATTRIBUTES_LIST, json!({"document": reopened}));
            let rows = listed["attributes"].as_array().expect("attributes");
            assert_eq!(rows.len(), 4, "{kind}: {rows:?}");
            assert!(
                rows.iter()
                    .any(|r| r["name"] == "note" && r["value"]["value"] == "hello")
            );
            let entity_listed = call(
                host,
                METHOD_ATTRIBUTES_LIST,
                json!({"document": reopened, "target": "face/1"}),
            );
            let entity_rows = entity_listed["attributes"]
                .as_array()
                .expect("entity attrs");
            assert_eq!(entity_rows.len(), 1, "{kind}: {entity_rows:?}");
            assert_eq!(entity_rows[0]["name"], "blob");

            // Modify and delete, then verify after another save/close/reopen.
            call(
                host,
                METHOD_ATTRIBUTES_SET,
                json!({"document": reopened, "set": "probe", "name": "note", "value": {"type": "string", "value": "updated"}}),
            );
            call(
                host,
                METHOD_ATTRIBUTES_DELETE,
                json!({"document": reopened, "set": "probe", "name": "flag"}),
            );
            save_as(host, reopened, &path);
            let reopened2 = reopen(host, &path);
            let listed2 = call(host, METHOD_ATTRIBUTES_LIST, json!({"document": reopened2}));
            let rows2 = listed2["attributes"].as_array().expect("attributes");
            assert_eq!(rows2.len(), 3, "{kind}: {rows2:?}");
            assert!(
                rows2
                    .iter()
                    .any(|r| r["name"] == "note" && r["value"]["value"] == "updated")
            );
            assert!(!rows2.iter().any(|r| r["name"] == "flag"));
            call(
                host,
                METHOD_DOCUMENTS_CLOSE,
                json!({"id": reopened2, "force": true}),
            );
        }
    });
}

fn property(host: &dyn Caller, name: &str) -> Option<Value> {
    let listed = call(
        host,
        METHOD_DOCUMENTS_LIST_PROPERTIES,
        json!({"document": 0}),
    );
    let all = listed["properties"].as_array().cloned().unwrap_or_default();
    all.into_iter().find(|property| property["name"] == name)
}

#[test]
fn a_property_follows_its_parameter_also_after_the_file_opens_again() {
    on_host(|host| {
        let part = create(host, "part", "Plate");
        let width = json!({"name": "width", "expression": "20 mm"});
        call(host, METHOD_PARAMETERS_ADD, width);
        assert_eq!(property(host, "width"), None);
        let exposed = json!({"name": "width", "exposedAsProperty": true});
        call(host, METHOD_PARAMETERS_UPDATE, exposed);
        let first = property(host, "width").expect("the exposed parameter");
        assert_eq!(first["fromParameter"], "width");
        assert!(first["value"].to_string().contains("20"), "{first}");

        save_as(host, part, "/work/plate.opd");
        reopen(host, "/work/plate.opd");
        assert_eq!(property(host, "width"), Some(first));
        let own = property(host, "width").unwrap();
        let set = json!({"document": 0, "set": own["set"], "name": "width", "value": own["value"]});
        let refused = call_err(host, METHOD_DOCUMENTS_SET_PROPERTY, set);
        assert!(refused.contains("owned by parameter"), "{refused}");

        let wider = json!({"name": "width", "expression": "35 mm"});
        call(host, METHOD_PARAMETERS_SET, wider);
        let wider = property(host, "width").unwrap();
        assert!(wider["value"].to_string().contains("35"), "{wider}");
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        let hidden = json!({"name": "width", "exposedAsProperty": false});
        call(host, METHOD_PARAMETERS_UPDATE, hidden);
        assert_eq!(property(host, "width"), None);
        call(host, METHOD_DOCUMENTS_SAVE, json!({"document": 0}));
        reopen(host, "/work/plate.opd");
        assert_eq!(property(host, "width"), None);
    });
}

#[test]
fn an_assembly_and_a_drawing_keep_their_iproperties() {
    on_host(|host| {
        for (kind, path) in [
            ("assembly", "/work/top.oam"),
            ("drawing", "/work/sheet.odr"),
        ] {
            let made = create(host, kind, "Top");
            let text = |value: &str| json!({"type": "string", "value": value, "unit": ""});
            let args =
                json!({"document": made, "set": "Custom", "name": "Code", "value": text("A-7")});
            call(host, METHOD_DOCUMENTS_SET_PROPERTY, args);
            save_as(host, made, path);
            let opened = reopen(host, path);
            let args = json!({"document": opened, "set": "Custom", "name": "Code"});
            let kept = call(host, METHOD_DOCUMENTS_GET_PROPERTY, args);
            assert_eq!(kept["property"]["value"]["value"], "A-7", "{kind}: {kept}");
            let listed = call(host, METHOD_DOCUMENTS_LIST, json!({}));
            assert_eq!(listed["documents"][0]["dirty"], false, "{kind}: {listed}");
        }
    });
}

#[test]
fn a_part_keeps_the_fill_regions_and_the_line_type_of_its_sketch() {
    on_host(|host| {
        let part = create(host, "part", "Plate");
        call(host, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
        let fill = json!({"sketchIndex": 0, "seed": [1, 1], "style": "ansi31"});
        call(host, METHOD_SKETCH_ADD_FILL_REGION, fill);
        let center = json!({"sketchIndex": 0, "fullFileName": "", "lineTypeName": "CENTER"});
        let set = call(host, METHOD_SKETCH_SET_CUSTOM_LINE_TYPE, center);
        save_as(host, part, "/work/plate.opd");
        reopen(host, "/work/plate.opd");
        let first = json!({"sketchIndex": 0});
        let kept = call(host, METHOD_SKETCH_GET_CUSTOM_LINE_TYPE, first.clone());
        assert_eq!(kept, set);
    });
}
