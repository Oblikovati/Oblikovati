// SPDX-License-Identifier: GPL-2.0-only
//! Workspace/host live effects and named refusals for #4423.

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{
    client::Caller,
    types::{GROUND_SHADOW, REALISTIC_RENDERING, WATERCOLOR_RENDERING, WIREFRAME_RENDERING},
    wire::*,
};
use oblikovati_workspace::{AddInPanelRevision, MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn on_host(run: impl FnOnce(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    run(&WorkspaceHost::new(&mut ws, &mut guids, "0.172.0"));
}

fn create(host: &dyn Caller, kind: &str, name: &str) -> u64 {
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": kind, "name": name}),
    )["id"]
        .as_u64()
        .unwrap()
}

fn save_as(host: &dyn Caller, id: u64, path: &str) {
    call(
        host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"document": id, "newFullDocumentName": path}),
    );
}

fn reopen(host: &dyn Caller, path: &str) -> u64 {
    call(host, METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": true}));
    call(
        host,
        METHOD_DOCUMENTS_OPEN,
        json!({"fullDocumentName": path}),
    )["id"]
        .as_u64()
        .unwrap()
}

fn property(host: &dyn Caller, name: &str) -> Option<Value> {
    let listed = call(
        host,
        METHOD_DOCUMENTS_LIST_PROPERTIES,
        json!({"document": 0}),
    );
    listed["properties"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .find(|p| p["name"] == name)
}

#[test]
fn an_assembly_property_follows_its_parameter_across_save_and_open() {
    on_host(|host| {
        let asm = create(host, "assembly", "Frame");
        call(
            host,
            METHOD_PARAMETERS_ADD,
            json!({"name": "span", "expression": "120 mm"}),
        );
        call(
            host,
            METHOD_PARAMETERS_UPDATE,
            json!({"name": "span", "exposedAsProperty": true}),
        );
        let first = property(host, "span").expect("exposed assembly parameter");
        assert_eq!(first["fromParameter"], "span");

        save_as(host, asm, "/work/frame.oam");
        reopen(host, "/work/frame.oam");
        let reopened = property(host, "span").expect("restored exposed parameter");
        assert_eq!(reopened, first);

        let set = json!({
            "document": 0,
            "set": reopened["set"],
            "name": "span",
            "value": reopened["value"],
        });
        let refused = call_err(host, METHOD_DOCUMENTS_SET_PROPERTY, set);
        assert!(refused.contains("owned by parameter"), "{refused}");

        call(
            host,
            METHOD_PARAMETERS_SET,
            json!({"name": "span", "expression": "180 mm"}),
        );
        let updated = property(host, "span").unwrap();
        assert!(updated["value"].to_string().contains("180"), "{updated}");

        call(
            host,
            METHOD_PARAMETERS_UPDATE,
            json!({"name": "span", "exposedAsProperty": false}),
        );
        assert_eq!(property(host, "span"), None);
        call(host, METHOD_DOCUMENTS_SAVE, json!({"document": 0}));
        reopen(host, "/work/frame.oam");
        assert_eq!(property(host, "span"), None);
    });
}

#[test]
fn view_settings_affect_live_state_or_refuse_unsupported_options() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
    create(&host, "part", "ViewProbe");

    call(
        &host,
        METHOD_VIEW_SET_DISPLAY_MODE,
        json!({"mode": WIREFRAME_RENDERING}),
    );
    let mode_err = call_err(
        &host,
        METHOD_VIEW_SET_DISPLAY_MODE,
        json!({"mode": REALISTIC_RENDERING}),
    );
    assert!(mode_err.contains("not supported yet"), "{mode_err}");
    let water_err = call_err(
        &host,
        METHOD_VIEW_SET_DISPLAY_MODE,
        json!({"mode": WATERCOLOR_RENDERING}),
    );
    assert!(water_err.contains("not supported yet"), "{water_err}");

    call(
        &host,
        METHOD_VIEW_SET_SHADOWS,
        json!({"objectShadows": true, "density": 0.65}),
    );
    let ground_err = call_err(
        &host,
        METHOD_VIEW_SET_SHADOWS,
        json!({"objectShadows": true, "groundShadow": GROUND_SHADOW, "density": 0.65}),
    );
    assert!(ground_err.contains("groundShadow"), "{ground_err}");
    let ambient_err = call_err(
        &host,
        METHOD_VIEW_SET_SHADOWS,
        json!({"objectShadows": true, "ambientShadows": true, "density": 0.65}),
    );
    assert!(ambient_err.contains("ambientShadows"), "{ambient_err}");

    call(
        &host,
        METHOD_LIGHTING_SET_STYLE,
        json!({"name": "Warm Light"}),
    );
    let env_err = call_err(&host, METHOD_ENVIRONMENT_SET, json!({"preset": "Studio"}));
    assert!(env_err.contains("not supported yet"), "{env_err}");
    let img_err = call_err(
        &host,
        METHOD_ENVIRONMENT_LOAD_IMAGE,
        json!({"filePath": "/work/sky.hdr"}),
    );
    assert!(img_err.contains("not supported yet"), "{img_err}");

    call(
        &host,
        METHOD_MODEL_HIGHLIGHT_SET_CREATE,
        json!({"name": "inspect", "color": "#ff3300"}),
    );
    call(
        &host,
        METHOD_MODEL_HIGHLIGHT_SET_ADD_ITEMS,
        json!({"name": "inspect", "refs": ["face/1"]}),
    );
    drop(host);

    assert_eq!(ws.display_mode(), WIREFRAME_RENDERING);
    assert!(ws.shadows().object_shadows);
    assert_eq!(ws.lighting_style().name, "Warm Light");
    assert!(!ws.lights().is_empty());
    let highlights = ws.highlighted_items();
    assert_eq!(highlights.len(), 1);
    assert_eq!(highlights[0].1, vec!["face/1".to_owned()]);
}

#[test]
fn ui_surfaces_reach_live_panel_specs_and_web_dialogs_refuse() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");

    call(
        &host,
        METHOD_MINI_TOOLBAR_SET,
        json!({"toolbar": {"id": "tb", "visible": true}}),
    );
    call(
        &host,
        METHOD_BROWSER_SET_PANE,
        json!({"pane": {"id": "pane", "title": "Inspector"}}),
    );
    call(
        &host,
        METHOD_DIALOGS_SHOW_FILE_DIALOG,
        json!({"id": "open-mesh", "title": "Open"}),
    );
    let bar = call(
        &host,
        METHOD_PROGRESS_BEGIN,
        json!({"title": "Import", "steps": 4}),
    )["id"]
        .as_i64()
        .unwrap();
    call(
        &host,
        METHOD_PROGRESS_UPDATE,
        json!({"id": bar, "step": 2, "message": "Halfway"}),
    );
    call(
        &host,
        METHOD_PROMPTS_SHOW,
        json!({"id": "confirm", "message": "Continue?", "buttons": ["Yes", "No"], "default": 0}),
    );
    call(
        &host,
        METHOD_BALLOON_TIP_REGISTER,
        json!({"id": "tip", "title": "Notice", "message": "Ready"}),
    );
    call(&host, METHOD_BALLOON_TIP_SHOW, json!({"id": "tip"}));

    for method in [
        METHOD_DIALOGS_SHOW_WEB_DIALOG,
        METHOD_DIALOGS_CLOSE_WEB_DIALOG,
        METHOD_DIALOGS_LIST_WEB_VIEWS,
    ] {
        let refused = call_err(&host, method, json!({}));
        assert!(refused.contains("not supported yet"), "{method}: {refused}");
    }
    drop(host);

    let (_, specs) = ws
        .addin_panels(&AddInPanelRevision::default())
        .expect("live add-in panel specs");
    assert_eq!(specs.mini_toolbars.len(), 1);
    assert_eq!(specs.browser_panes.len(), 1);
    assert_eq!(specs.file_dialogs.len(), 1);
    assert_eq!(specs.progress.len(), 1);
    assert_eq!(specs.prompts.len(), 1);
    assert_eq!(specs.balloon_tips.len(), 1);
}

#[test]
fn assembly_ds_joints_refuse_while_contact_sets_and_positional_reps_persist() {
    on_host(|host| {
        let part = create(host, "part", "Block");
        save_as(host, part, "/work/block.opd");
        let asm = create(host, "assembly", "Mech");
        let id_matrix: [f64; 16] = std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 });
        call(
            host,
            METHOD_ASSEMBLY_PLACE,
            json!({"name": "Block:1", "document": part, "transform": id_matrix}),
        );

        for method in [
            METHOD_DS_JOINTS_LIST,
            METHOD_DS_JOINTS_ADD,
            METHOD_DS_JOINTS_SET_IMPOSED_MOTION,
            METHOD_DS_JOINTS_DELETE,
        ] {
            let refused = call_err(host, method, json!({}));
            assert!(
                refused.contains("dynamic simulation solver"),
                "{method}: {refused}"
            );
        }

        let set_id = call(host, METHOD_CONTACT_SETS_CREATE, json!({"name": "Pair"}))["contactSet"]
            ["id"]
            .as_u64()
            .unwrap();
        call(
            host,
            METHOD_CONTACT_SETS_ADD_MEMBER,
            json!({"set": set_id, "occurrence": 1}),
        );
        call(
            host,
            METHOD_CONTACT_SOLVER_SET_ENABLED,
            json!({"enabled": true}),
        );
        let pos_id = call(
            host,
            METHOD_POSITIONAL_REPS_CAPTURE,
            json!({"name": "Extended"}),
        )["representation"]["id"]
            .as_u64()
            .unwrap();
        call(host, METHOD_POSITIONAL_REPS_ACTIVATE, json!({"id": pos_id}));

        save_as(host, asm, "/work/mech.oam");
        reopen(host, "/work/mech.oam");
        let solver = call(host, METHOD_CONTACT_SOLVER_STATUS, json!({}));
        assert_eq!(solver["solver"]["enabled"], true);
        assert_eq!(solver["solver"]["setCount"], 1);
        let reps = call(host, METHOD_POSITIONAL_REPS_LIST, json!({}));
        assert_eq!(reps["representations"][0]["name"], "Extended");
        assert_eq!(reps["representations"][0]["active"], true);
    });
}
