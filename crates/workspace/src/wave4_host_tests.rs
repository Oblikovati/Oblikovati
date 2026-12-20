// SPDX-License-Identifier: GPL-2.0-only
//! Wave 4 regression tests for `WorkspaceHost` (`freeform.*` persistence, `lighting.addLight`,
//! `environment.set`, idempotent `model.select` `"add"`, and `Surface.Stitch` REPL commit).

use crate::{Workspace, WorkspaceHost};
use oblikovati_api::{
    client::Caller,
    wire::{
        METHOD_BODY_LIST, METHOD_COMMANDS_EXECUTE, METHOD_DOCUMENTS_CREATE, METHOD_ENVIRONMENT_GET,
        METHOD_ENVIRONMENT_SET, METHOD_FEATURES_ADD, METHOD_FEATURES_RENAME,
        METHOD_FREEFORM_GET_CAGE, METHOD_FREEFORM_MOVE_VERTICES, METHOD_FREEFORM_SET_LEVEL,
        METHOD_LIGHTING_ADD_LIGHT, METHOD_LIGHTING_LIST_LIGHTS, METHOD_MODEL_SELECT,
        METHOD_MODEL_TREE, METHOD_UI_SEARCH, METHOD_VIEWS_ACTIVATE, METHOD_VIEWS_CAPTURE_NAMED,
        METHOD_VIEWS_CLOSE, METHOD_VIEWS_LIST, METHOD_VIEWS_RENAME, featureargs,
    },
};
use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Default)]
struct Wave4Guids(u64);

impl GuidSource for Wave4Guids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_ws(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut Wave4Guids,
    method: &str,
    args: Value,
) -> Value {
    let host = WorkspaceHost::new(ws, guids, "0.170.0");
    let raw = host
        .call(method, &serde_json::to_vec(&args).unwrap())
        .unwrap();
    serde_json::from_slice(&raw).unwrap()
}

fn call_ws_err(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut Wave4Guids,
    method: &str,
    args: Value,
) -> String {
    let host = WorkspaceHost::new(ws, guids, "0.170.0");
    host.call(method, &serde_json::to_vec(&args).unwrap())
        .unwrap_err()
        .to_string()
}

#[test]
fn workspace_host_persists_freeform_mutations_lighting_environment_and_additive_select() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = Wave4Guids::default();
    let doc_req = json!({ "type": "part", "name": "W4Part" });
    let _ = call_ws(&mut ws, &mut guids, METHOD_DOCUMENTS_CREATE, doc_req);
    verify_freeform_persists(&mut ws, &mut guids);
    verify_lights_and_env(&mut ws, &mut guids);
    verify_additive_selection(&mut ws, &mut guids);
    verify_view_errors(&mut ws, &mut guids);
}

fn verify_freeform_persists(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut Wave4Guids) {
    let req = json!({ "kind": featureargs::KIND_FREEFORM_BOX, "args": { "sizeX": "5 cm" } });
    let fid = call_ws(ws, guids, METHOD_FEATURES_ADD, req)["id"]
        .as_u64()
        .unwrap();
    let _ = call_ws(
        ws,
        guids,
        METHOD_FREEFORM_SET_LEVEL,
        json!({ "id": fid, "level": 3 }),
    );
    let mv = json!({ "id": fid, "vertices": [0], "translation": [2.0, 0.0, 0.0] });
    let _ = call_ws(ws, guids, METHOD_FREEFORM_MOVE_VERTICES, mv);
    let cage = call_ws(ws, guids, METHOD_FREEFORM_GET_CAGE, json!({ "id": fid }));
    assert_eq!(cage["level"].as_i64(), Some(3));
    let rn = json!({ "id": fid, "name": "SubDCube1" });
    let _ = call_ws(ws, guids, METHOD_FEATURES_RENAME, rn);
    let tree = call_ws(ws, guids, METHOD_MODEL_TREE, json!({}));
    let names: Vec<_> = tree["features"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].clone())
        .collect();
    assert!(names.contains(&json!("SubDCube1")), "{names:?}");
}

fn verify_lights_and_env(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut Wave4Guids) {
    let req = json!({ "definitionType": 1 });
    let l0 = call_ws(ws, guids, METHOD_LIGHTING_ADD_LIGHT, req.clone());
    let l1 = call_ws(ws, guids, METHOD_LIGHTING_ADD_LIGHT, req);
    assert_eq!(
        (l0["index"].as_i64(), l1["index"].as_i64()),
        (Some(0), Some(1))
    );
    let env_req = json!({ "preset": "dark", "intensity": 0.75 });
    let env = call_ws(ws, guids, METHOD_ENVIRONMENT_SET, env_req);
    assert_eq!(env["preset"].as_str(), Some("dark"));
    assert_eq!(ws.state.studio_lighting.environment.intensity, 0.75);
    let listed = call_ws(ws, guids, METHOD_LIGHTING_LIST_LIGHTS, json!({}));
    assert_eq!(
        listed["lights"].as_array().map(Vec::len),
        Some(2),
        "{listed}"
    );
    let read_env = call_ws(ws, guids, METHOD_ENVIRONMENT_GET, json!({}));
    assert_eq!(read_env, env);
}

/// Regression for PR #4372 review: the lighting read endpoints mirror their write endpoints.
#[test]
fn environment_get_defaults_to_studio_and_lights_start_empty() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = Wave4Guids::default();
    let env = call_ws(&mut ws, &mut guids, METHOD_ENVIRONMENT_GET, json!({}));
    assert_eq!(env["preset"].as_str(), Some("studio"), "{env}");
    assert_eq!(env["intensity"].as_f64(), Some(1.0), "{env}");
    let listed = call_ws(&mut ws, &mut guids, METHOD_LIGHTING_LIST_LIGHTS, json!({}));
    assert_eq!(listed["lights"], json!([]), "{listed}");
    let blank = json!({ "preset": "  ", "intensity": 0.5 });
    let set = call_ws(&mut ws, &mut guids, METHOD_ENVIRONMENT_SET, blank);
    assert_eq!(set["preset"].as_str(), Some("studio"), "{set}");
}

fn verify_additive_selection(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut Wave4Guids) {
    let r0 = json!({ "refs": ["face/1"], "mode": "replace" });
    let _ = call_ws(ws, guids, METHOD_MODEL_SELECT, r0);
    let r1 = json!({ "refs": ["face/1", "face/2"], "mode": "add" });
    let sel = call_ws(ws, guids, METHOD_MODEL_SELECT, r1);
    assert_eq!(sel["count"].as_i64(), Some(2));
}

fn verify_view_errors(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut Wave4Guids) {
    let e1 = call_ws_err(ws, guids, METHOD_VIEWS_CLOSE, json!({ "index": 0 }));
    assert!(e1.contains("index 0") && e1.contains("View 1"), "{e1}");
    let e2 = call_ws_err(
        ws,
        guids,
        METHOD_VIEWS_RENAME,
        json!({ "index": 0, "name": "   " }),
    );
    assert!(e2.contains("\"   \""), "{e2}");
    let e3 = call_ws_err(
        ws,
        guids,
        METHOD_VIEWS_CAPTURE_NAMED,
        json!({ "name": "  " }),
    );
    assert!(e3.contains("\"  \""), "{e3}");
}

#[test]
fn view_and_select_errors_quote_value_and_expected_shape() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = Wave4Guids::default();
    let sel = json!({ "refs": ["face/7"] });
    let e0 = call_ws_err(&mut ws, &mut guids, METHOD_MODEL_SELECT, sel);
    assert!(
        e0.contains("face/7") && e0.contains("expected an active open document"),
        "{e0}"
    );
    let e1 = call_ws_err(&mut ws, &mut guids, METHOD_VIEWS_LIST, json!({}));
    assert!(
        e1.contains("document 0") && e1.contains("expected an active"),
        "{e1}"
    );
    let doc_req = json!({ "type": "part", "name": "ErrPart" });
    let _ = call_ws(&mut ws, &mut guids, METHOD_DOCUMENTS_CREATE, doc_req);
    let e2 = call_ws_err(
        &mut ws,
        &mut guids,
        METHOD_VIEWS_LIST,
        json!({ "document": 999 }),
    );
    assert!(
        e2.contains("document 999") && e2.contains("expected the id of an open"),
        "{e2}"
    );
    let e3 = call_ws_err(
        &mut ws,
        &mut guids,
        METHOD_VIEWS_ACTIVATE,
        json!({ "index": 5 }),
    );
    assert!(
        e3.contains("index 5") && e3.contains("expected a view index in 0..1"),
        "{e3}"
    );
    let e4 = call_ws_err(
        &mut ws,
        &mut guids,
        METHOD_VIEWS_ACTIVATE,
        json!({ "index": -2 }),
    );
    assert!(
        e4.contains("index -2") && e4.contains("expected a view index in 0..1"),
        "{e4}"
    );
}

fn setup_two_plane_part() -> (Workspace<MemoryDocumentFiles>, Wave4Guids, Vec<String>) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = Wave4Guids::default();
    let doc = json!({ "type": "part", "name": "StitchPart" });
    let _ = call_ws(&mut ws, &mut guids, METHOD_DOCUMENTS_CREATE, doc);
    let plane = json!({
        "kind": featureargs::KIND_FREEFORM_PLANE,
        "args": { "sizeX": "4 cm", "sizeY": "4 cm" }
    });
    let _ = call_ws(&mut ws, &mut guids, METHOD_FEATURES_ADD, plane.clone());
    let _ = call_ws(&mut ws, &mut guids, METHOD_FEATURES_ADD, plane);
    let list = call_ws(&mut ws, &mut guids, METHOD_BODY_LIST, json!({}));
    let keys = list["bodies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["key"].as_str().unwrap().to_owned())
        .collect();
    (ws, guids, keys)
}

#[test]
fn stitch_part_slice_enforces_selection_and_commits_in_repl() {
    use oblikovati_command_core::PanelValue;
    let (mut ws, _guids, keys) = setup_two_plane_part();
    let spec = ws
        .start_command_in_repl("Surface.Stitch", ToolLaunchMode::Create)
        .unwrap();
    assert_eq!(spec.command_id, "Surface.Stitch");
    assert!(ws.commit_active_tool(false).is_err());
    let _ = ws.edit_active_tool_field("surfaces", PanelValue::Selection(vec![keys[0].clone()]));
    assert!(ws.commit_active_tool(false).is_err());
    let _ = ws.edit_active_tool_field("surfaces", PanelValue::Selection(keys));
    let msg = ws.commit_active_tool(false).expect("commit Surface.Stitch");
    assert!(msg.contains("Stitch Surface"), "{msg}");
}

fn last_part_feature(
    ws: &Workspace<MemoryDocumentFiles>,
) -> (
    oblikovati_foundation::DocumentId,
    oblikovati_foundation::FeatureId,
    oblikovati_part::PartFeatureDefinition,
) {
    let doc_id = ws.state.active_document_id().unwrap();
    let doc = ws
        .state
        .require_document(doc_id)
        .unwrap()
        .as_part()
        .unwrap();
    let feat = doc.document().features().features().last().unwrap();
    let fid = oblikovati_foundation::FeatureId::new(feat.id().0).unwrap();
    (doc_id, fid, feat.definition().clone())
}

#[test]
fn stitch_edit_commit_hydrates_surfaces_and_persists_maintain_as_surface() {
    use oblikovati_command_core::PanelValue;
    let (mut ws, _guids, keys) = setup_two_plane_part();
    let _ = ws
        .start_command_in_repl("Surface.Stitch", ToolLaunchMode::Create)
        .unwrap();
    let _ = ws.edit_active_tool_field("surfaces", PanelValue::Selection(keys));
    let _ = ws.commit_active_tool(false).expect("create stitch");
    let (doc_id, fid, _) = last_part_feature(&ws);
    let spec = ws
        .edit_feature_in_repl(doc_id, fid)
        .expect("hydrate stitch");
    assert!(spec.is_valid(), "hydrated stitch spec invalid: {spec:?}");
    let res = ws.edit_active_tool_field("maintainAsSurface", PanelValue::Toggle(false));
    assert!(res.error.is_empty(), "{res:?}");
    let _ = ws.commit_active_tool(false).expect("commit stitch edit");
    let (_, _, def) = last_part_feature(&ws);
    assert!(
        matches!(def, oblikovati_part::PartFeatureDefinition::Stitch(s) if !s.maintain_as_surface()),
        "maintainAsSurface edit was dropped"
    );
}

fn flip_toggle() -> oblikovati_command_core::PanelControlSpec {
    oblikovati_command_core::PanelControlSpec::Toggle {
        id: "flip".into(),
        label: "Flip".into(),
        checked: false,
    }
}

#[test]
fn scalar_create_arg_prefers_the_edited_value_over_the_spec_default() {
    use crate::workspace_tool_commit::scalar_create_arg;
    use oblikovati_command_core::{PanelControlSpec, PanelValue};
    let mut values = std::collections::BTreeMap::new();
    assert_eq!(
        scalar_create_arg(&flip_toggle(), &values),
        Some(("flip", json!(false)))
    );
    values.insert("flip".to_owned(), PanelValue::Toggle(true));
    assert_eq!(
        scalar_create_arg(&flip_toggle(), &values),
        Some(("flip", json!(true)))
    );
    let text = PanelControlSpec::TextInput {
        id: "name".into(),
        label: "Name".into(),
        value: "Srf1".into(),
        required: false,
    };
    assert_eq!(
        scalar_create_arg(&text, &values),
        Some(("name", json!("Srf1")))
    );
    let choice = PanelControlSpec::EnumChoice {
        id: "mode".into(),
        label: "Mode".into(),
        options: vec!["a".into(), "b".into()],
        selected: "a".into(),
        radio: false,
    };
    values.insert("mode".to_owned(), PanelValue::Choice("b".into()));
    assert_eq!(
        scalar_create_arg(&choice, &values),
        Some(("mode", json!("b")))
    );
}

fn assert_ui_search_contains(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut Wave4Guids,
    query: &str,
    expected_id: &str,
) {
    let res = call_ws(ws, guids, METHOD_UI_SEARCH, json!({ "query": query }));
    let cmds = res["commands"].as_array().unwrap();
    assert!(
        cmds.iter().any(|c| c["id"].as_str() == Some(expected_id)),
        "{query} -> {cmds:?}"
    );
}

#[test]
fn ui_search_finds_implemented_surfacing_slices_and_rejects_unimplemented_stubs() {
    let (mut ws, mut guids) = (
        Workspace::new(MemoryDocumentFiles::default()),
        Wave4Guids::default(),
    );
    for (q, id) in [
        ("Surface.CvCurve", "Surface.CvCurve"),
        ("Boundary Patch", "Surface.BoundaryPatch"),
        ("Stitch Surface", "Surface.Stitch"),
    ] {
        assert_ui_search_contains(&mut ws, &mut guids, q, id);
    }
    let err = call_ws_err(
        &mut ws,
        &mut guids,
        METHOD_COMMANDS_EXECUTE,
        json!({ "id": "Surface.CenterPivot" }),
    );
    assert!(err.contains("Surface.CenterPivot"), "{err}");
}

fn edit_args_test_spec() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Surface.Edit", "Edit");
    spec.sections.push(PanelSection {
        id: "s".into(),
        title: "Edit".into(),
        collapsed: false,
        controls: vec![
            PanelControlSpec::Selector {
                id: "surfaces".into(),
                label: "Surfaces".into(),
                kind: SelectorKind::Body,
                selected_count: 0,
                min_count: 2,
                max_count: None,
            },
            PanelControlSpec::Toggle {
                id: "solid".into(),
                label: "Solid".into(),
                checked: false,
            },
            PanelControlSpec::EnumChoice {
                id: "trimMode".into(),
                label: "Keep".into(),
                options: vec!["KeepInside".into(), "KeepOutside".into()],
                selected: "KeepInside".into(),
                radio: true,
            },
        ],
    });
    spec
}

#[test]
fn build_edit_args_includes_selector_and_omits_unhydrated_defaults() {
    let spec = edit_args_test_spec();
    let values = BTreeMap::from([(
        "surfaces".into(),
        PanelValue::Selection(vec!["aabb".into(), "ccdd".into()]),
    )]);
    let args = crate::workspace_tool_commit::build_edit_args(&spec, &values);
    assert_eq!(args.0, Some(json!({ "surfaces": ["aabb", "ccdd"] })));
}

#[test]
fn build_edit_args_preserves_hydrated_keep_outside_and_solid_true() {
    let spec = edit_args_test_spec();
    let values = BTreeMap::from([
        ("trimMode".into(), PanelValue::Choice("KeepOutside".into())),
        ("solid".into(), PanelValue::Toggle(true)),
    ]);
    let args = crate::workspace_tool_commit::build_edit_args(&spec, &values);
    assert_eq!(
        args.0,
        Some(json!({ "trimMode": "KeepOutside", "solid": true }))
    );
}
