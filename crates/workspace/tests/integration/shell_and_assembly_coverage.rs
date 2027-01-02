// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 `WorkspaceHost` integration tests for shell document/view/UI/preference
//! wire endpoints (#4307).

use oblikovati_api::{
    client::Caller,
    types::{BASE_ENVIRONMENT, SHADED_RENDERING, WIREFRAME_RENDERING},
    wire::*,
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("77770000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode payload");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|err| panic!("{method} failed: {err}"));
    serde_json::from_slice(&reply).expect("decode reply")
}

#[test]
fn shell_documents_batch_save_copy_properties_and_settings_round_trip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");

    let p1 = call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "DocOne"}),
    )["id"]
        .as_u64()
        .unwrap();
    let p2 = call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "DocTwo"}),
    )["id"]
        .as_u64()
        .unwrap();

    verify_document_properties(&host, p1);
    verify_document_display_and_sketch_settings(&host, p1);
    verify_batch_save_and_copy(&host, p1, p2);

    let closed = call(&host, METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": true}));
    assert_eq!(closed["closed"], 2);
}

fn verify_document_properties(host: &dyn Caller, doc_id: u64) {
    let initial = call(
        host,
        METHOD_DOCUMENTS_LIST_PROPERTIES,
        json!({"document": doc_id}),
    );
    assert_eq!(initial["properties"], json!([]), "{initial}");
    let updated = call(
        host,
        METHOD_DOCUMENTS_SET_PROPERTY,
        json!({
            "document": doc_id,
            "set": "Custom",
            "name": "PartCode",
            "value": {"type": "string", "value": "OBK-7", "unit": ""}
        }),
    );
    assert_eq!(updated["property"]["name"], "PartCode");
    let fetched = call(
        host,
        METHOD_DOCUMENTS_GET_PROPERTY,
        json!({"document": doc_id, "set": "Custom", "name": "PartCode"}),
    );
    assert_eq!(fetched["property"]["value"]["value"], "OBK-7");
    assert!(
        host.call(
            METHOD_DOCUMENTS_GET_PROPERTY,
            br#"{"document":0,"set":"Missing","name":"None"}"#
        )
        .is_err()
    );
}

fn verify_document_display_and_sketch_settings(host: &dyn Caller, doc_id: u64) {
    let disp = call(
        host,
        METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
        json!({"document": ""}),
    );
    assert!(disp.is_object());
    let doc_str = doc_id.to_string();
    let set_disp = call(
        host,
        METHOD_DOCUMENT_SET_DISPLAY_SETTINGS,
        json!({"document": doc_str, "settings": disp}),
    );
    assert!(set_disp.is_object());
    assert!(
        host.call(
            METHOD_DOCUMENT_GET_DISPLAY_SETTINGS,
            br#"{"document":"bad-id"}"#
        )
        .is_err()
    );

    let sk = call(
        host,
        METHOD_DOCUMENT_GET_SKETCH_SETTINGS,
        json!({"document": doc_id}),
    );
    let mut settings = sk["settings"].clone();
    let bool_key = settings
        .as_object()
        .and_then(|m| {
            m.iter()
                .find(|(_, v)| v.is_boolean())
                .map(|(k, _)| k.clone())
        })
        .expect("boolean field on SketchSettings");
    let flipped = !settings[&bool_key].as_bool().unwrap();
    settings[&bool_key] = json!(flipped);
    let saved = call(
        host,
        METHOD_DOCUMENT_SET_SKETCH_SETTINGS,
        json!({"document": doc_id, "settings": settings}),
    );
    assert_eq!(saved["settings"][&bool_key], flipped);
}

fn verify_batch_save_and_copy(host: &dyn Caller, p1: u64, p2: u64) {
    let copied = call(
        host,
        METHOD_DOCUMENTS_SAVE_COPY_AS,
        json!({"document": p1, "targetFileName": "/mem/copy_one.opd"}),
    );
    assert_eq!(copied["fullDocumentName"], "/mem/copy_one.opd");
    assert!(
        host.call(
            METHOD_DOCUMENTS_SAVE_COPY_AS,
            br#"{"document":0,"targetFileName":"   "}"#
        )
        .is_err()
    );

    let batch = call(
        host,
        METHOD_DOCUMENTS_BATCH_SAVE,
        json!({
            "operation": "saveAs",
            "items": [
                {"document": p1, "targetFileName": "/mem/one.opd"},
                {"document": p2, "targetFileName": "/mem/two.opd"},
                {"document": 999, "targetFileName": "/mem/invalid.opd"}
            ]
        }),
    );
    assert_eq!(batch["saved"], 2);
    assert_eq!(batch["results"].as_array().unwrap().len(), 3);
}

#[test]
fn shell_windows_views_selection_camera_prefs_and_ui_endpoints() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");

    let d1 = call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "ViewPartA"}),
    )["id"]
        .as_u64()
        .unwrap();
    let d2 = call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "assembly", "name": "ViewAsmB"}),
    )["id"]
        .as_u64()
        .unwrap();

    verify_windows_and_views(&host, d1, d2);
    verify_selection_and_studio(&host);
    verify_camera_and_display_modes(&host, d1);
    verify_prefs_options_and_keymap(&host);
    verify_ui_environments_and_menus(&host);
}

fn verify_windows_and_views(host: &dyn Caller, d1: u64, d2: u64) {
    assert_eq!(
        call(host, METHOD_WINDOWS_LIST_FRAMES, json!({}))["frames"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        call(host, METHOD_WINDOWS_LIST_TABS, json!({}))["tabs"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    call(host, METHOD_WINDOWS_ACTIVATE_TAB, json!({"document": d1}));
    call(
        host,
        METHOD_WINDOWS_CLOSE_TAB,
        json!({"document": d2, "force": true}),
    );

    assert!(host.call(METHOD_VIEWS_CLOSE, br#"{"index":0}"#).is_err());
    let v2 = call(
        host,
        METHOD_VIEWS_ADD,
        json!({"name": "", "copyActiveCamera": true}),
    );
    assert_eq!(v2["name"], "View 2");
    call(host, METHOD_VIEWS_ACTIVATE, json!({"index": 1}));
    let renamed = call(
        host,
        METHOD_VIEWS_RENAME,
        json!({"index": 1, "name": "IsoView"}),
    );
    assert_eq!(renamed["name"], "IsoView");
    // The window shows one view, thus a divided layout is refused.
    let divided = host.call(METHOD_VIEWS_SET_LAYOUT, br#"{"layout": 2}"#);
    assert!(divided.unwrap_err().0.contains("single view"));
    let layout = call(host, METHOD_VIEWS_GET_LAYOUT, json!({}));
    call(host, METHOD_VIEWS_SET_LAYOUT, layout);
    verify_named_views(host);
    let after_close = call(host, METHOD_VIEWS_CLOSE, json!({"index": 1}));
    assert_eq!(after_close["views"].as_array().unwrap().len(), 1);
}

fn verify_named_views(host: &dyn Caller) {
    let cap = call(host, METHOD_VIEWS_CAPTURE_NAMED, json!({"name": "HomeIso"}));
    assert_eq!(cap["name"], "HomeIso");
    let listed = call(host, METHOD_VIEWS_LIST_NAMED, json!({}));
    assert_eq!(listed["views"].as_array().unwrap().len(), 1);
    call(host, METHOD_VIEWS_RESTORE_NAMED, json!({"name": "HomeIso"}));
    call(host, METHOD_VIEWS_DELETE_NAMED, json!({"name": "HomeIso"}));
    assert!(
        host.call(METHOD_VIEWS_RESTORE_NAMED, br#"{"name":"Missing"}"#)
            .is_err()
    );
}

fn verify_selection_and_studio(host: &dyn Caller) {
    let sel = call(
        host,
        METHOD_MODEL_SELECT,
        json!({
            "mode": "replace",
            "refs": ["face/1", "edge/2", "vertex/3", "body/4", "custom/5"]
        }),
    );
    assert_eq!(sel["count"], 5);
    let toggled = call(
        host,
        METHOD_MODEL_SELECT,
        json!({"mode": "toggle", "refs": ["edge/2"]}),
    );
    assert_eq!(toggled["count"], 4);
    let desel = call(host, METHOD_MODEL_DESELECT, json!({"refs": ["face/1"]}));
    assert_eq!(desel["count"], 3);
    assert_eq!(call(host, METHOD_MODEL_SELECTION, json!({}))["count"], 3);
    assert_eq!(
        call(host, METHOD_MODEL_CLEAR_SELECTION, json!({}))["count"],
        0
    );

    let light = call(
        host,
        METHOD_LIGHTING_ADD_LIGHT,
        json!({"definitionType": oblikovati_api::types::POINT_LIGHT}),
    );
    assert_eq!(light["on"], true);
    let env = call(
        host,
        METHOD_ENVIRONMENT_SET,
        json!({"preset": "", "intensity": 1.2, "rotation": 15.0, "showImage": true}),
    );
    assert_eq!(env["preset"], "None");
}

fn verify_camera_and_display_modes(host: &dyn Caller, doc_id: u64) {
    let modes = call(host, METHOD_VIEW_LIST_DISPLAY_MODES, json!({}));
    assert_eq!(modes["modes"].as_array().unwrap().len(), 7);
    call(
        host,
        METHOD_VIEW_SET_DISPLAY_MODE,
        json!({"mode": WIREFRAME_RENDERING.0}),
    );
    assert_eq!(
        call(host, METHOD_VIEW_GET_DISPLAY_MODE, json!({}))["mode"],
        WIREFRAME_RENDERING.0
    );
    call(
        host,
        METHOD_VIEW_SET_DISPLAY_MODE,
        json!({"mode": SHADED_RENDERING.0}),
    );

    let cam = call(host, METHOD_VIEW_GET_CAMERA, json!({"document": doc_id}));
    call(
        host,
        METHOD_VIEW_SET_CAMERA,
        json!({
            "document": doc_id,
            "eye": cam["eye"],
            "target": cam["target"],
            "up": cam["up"],
            "fov": 0.6
        }),
    );
    for code in [
        10764, 10754, 10755, 10756, 10757, 10758, 10759, 10760, 10761,
    ] {
        let _ = host.call(
            METHOD_VIEW_SET_ORIENTATION,
            serde_json::to_vec(&json!({"document": doc_id, "orientation": code}))
                .unwrap()
                .as_slice(),
        );
    }
    let sh = call(
        host,
        METHOD_VIEW_SET_SHADOWS,
        json!({"groundShadows": false, "objectShadows": true, "ambientShadows": false, "density": 0.5, "softness": 0.0}),
    );
    assert_eq!(sh["density"], 0.5);
    assert_eq!(
        call(host, METHOD_VIEW_GET_SHADOWS, json!({}))["softness"],
        0.0
    );
    assert!(
        host.call(
            METHOD_VIEW_SET_SHADOWS,
            br#"{"density":2.0,"softness":0.5}"#
        )
        .is_err()
    );
}

fn verify_prefs_options_and_keymap(host: &dyn Caller) {
    let hud = call(host, METHOD_APPLICATION_GET_HUD_OPTIONS, json!({}));
    call(host, METHOD_APPLICATION_SET_HUD_OPTIONS, hud);
    let disp = call(host, METHOD_DISPLAY_GET_OPTIONS, json!({}));
    call(host, METHOD_DISPLAY_SET_OPTIONS, disp);
    assert!(
        !call(host, METHOD_THEME_LIST, json!({}))["themes"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(call(host, METHOD_THEME_ACTIVE, json!({}))["name"].is_string());
    assert!(call(host, METHOD_LANGUAGE_INFO, json!({}))["locale"].is_string());
    assert!(
        !call(host, METHOD_FONTS_LIST, json!({}))["faces"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let groups = call(host, METHOD_OPTIONS_LIST_GROUPS, json!({}));
    for g in groups["groups"].as_array().unwrap() {
        let name = g.as_str().unwrap();
        let view = call(host, METHOD_OPTIONS_GET_GROUP, json!({"group": name}));
        call(host, METHOD_OPTIONS_SET_GROUP, view);
    }
    assert!(
        host.call(METHOD_OPTIONS_GET_GROUP, br#"{"group":"unknown"}"#)
            .is_err()
    );

    let bindings = call(host, METHOD_KEYMAP_LIST, json!({}));
    let action_id = bindings["bindings"][0]["actionId"]
        .as_str()
        .unwrap()
        .to_owned();
    call(
        host,
        METHOD_KEYMAP_SET_CHORD,
        json!({"actionId": action_id, "chord": "Ctrl+Alt+Shift+K"}),
    );
    call(
        host,
        METHOD_KEYMAP_SET_ALIAS,
        json!({"actionId": action_id, "alias": "KTEST"}),
    );
    let exported = call(host, METHOD_KEYMAP_EXPORT, json!({}));
    call(host, METHOD_KEYMAP_RESET, json!({"actionId": action_id}));
    call(host, METHOD_KEYMAP_IMPORT, exported);
    call(host, METHOD_KEYMAP_RESET_ALL, json!({}));
}

fn verify_ui_environments_and_menus(host: &dyn Caller) {
    assert!(call(host, METHOD_RIBBON_LIST, json!({}))["tabs"].is_array());
    call(host, METHOD_STATUS_SET_TEXT, json!({"text": "ReadyTest"}));
    assert_eq!(
        call(host, METHOD_STATUS_GET_TEXT, json!({}))["text"],
        "ReadyTest"
    );
    call(
        host,
        METHOD_UI_REGISTER_ENVIRONMENT,
        json!({"environment": BASE_ENVIRONMENT.0, "name": "Part Modeling"}),
    );
    call(
        host,
        METHOD_UI_ACTIVATE_ENVIRONMENT,
        json!({"environment": BASE_ENVIRONMENT.0}),
    );
    assert!(
        !call(host, METHOD_UI_LIST_ENVIRONMENTS, json!({}))["environments"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    call(
        host,
        METHOD_UI_REGISTER_PARALLEL_ENVIRONMENT,
        json!({"environment": {"id": "fem", "displayName": "Stress Analysis"}}),
    );
    call(
        host,
        METHOD_UI_ACTIVATE_PARALLEL_ENVIRONMENT,
        json!({"id": "fem"}),
    );
    call(host, METHOD_UI_EXIT_PARALLEL_ENVIRONMENT, json!({}));

    let mm = call(
        host,
        METHOD_UI_GET_MARKING_MENU,
        json!({"environment": BASE_ENVIRONMENT.0}),
    );
    call(host, METHOD_UI_SET_MARKING_MENU, json!({"menu": mm}));
    let vis = call(host, METHOD_UI_GET_OBJECT_VISIBILITY, json!({}));
    call(
        host,
        METHOD_UI_SET_OBJECT_VISIBILITY,
        json!({"visibility": vis}),
    );
    let layout = call(host, METHOD_UI_GET_WORKSPACE_LAYOUT, json!({}));
    call(
        host,
        METHOD_UI_SET_WORKSPACE_LAYOUT,
        json!({"layout": layout}),
    );
    call(
        host,
        METHOD_UI_SET_CONTEXT_MENU,
        json!({"addin": "test", "kind": "body", "items": []}),
    );
}
