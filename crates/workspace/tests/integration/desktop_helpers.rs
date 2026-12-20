// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for `Workspace` desktop helpers: `active_display_snapshot`,
//! `edit_feature_tool`, `start_command_tool`, keyboard routing, REPL, catalog search, and `.opj` loading.

use oblikovati_api::client::Caller;
use oblikovati_api::types::{BASE_ENVIRONMENT, SKETCH_ENVIRONMENT};
use oblikovati_command_core::{
    KeyInputEvent, KeyModifiers, PanelValue, PhysicalKey, RouteDecision, RouterContext,
    ToolLaunchMode,
};
use oblikovati_foundation::{
    DocumentGuid, DocumentId, DocumentKind, FeatureId, GuidSource, IdentityTransitionError,
};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::path::Path;

#[derive(Default)]
struct TestGuids(u64);

impl GuidSource for TestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("aaaa0000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_ok(host: &dyn Caller, method: &str, args: Value) -> Value {
    let raw = host
        .call(method, serde_json::to_string(&args).unwrap().as_bytes())
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&raw).unwrap()
}

fn create_extruded_part(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut TestGuids,
) -> DocumentId {
    let host = WorkspaceHost::new(ws, guids, "0.1.0");
    let created = call_ok(
        &host,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Bracket"}),
    );
    let doc_id = DocumentId::new(created["id"].as_u64().unwrap()).unwrap();
    let sk = call_ok(
        &host,
        oblikovati_api::wire::METHOD_SKETCH_CREATE,
        json!({"plane": "xy"}),
    );
    let sid = sk["sketchIndex"].as_i64().unwrap();
    for [a, b] in [
        [[0.0, 0.0], [20.0, 0.0]],
        [[20.0, 0.0], [20.0, 10.0]],
        [[20.0, 10.0], [0.0, 10.0]],
        [[0.0, 10.0], [0.0, 0.0]],
    ] {
        call_ok(
            &host,
            oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": sid, "kind": "line", "points": [a, b]}),
        );
    }
    call_ok(
        &host,
        oblikovati_api::wire::METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketch": sid, "distance": "15 mm"}}),
    );
    doc_id
}

#[test]
fn active_display_snapshot_tessellates_part_and_populates_browser_and_edit_tool() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids::default();
    assert!(ws.active_display_snapshot().unwrap().is_none());

    let doc_id = create_extruded_part(&mut ws, &mut guids);
    let snap = ws
        .active_display_snapshot()
        .unwrap()
        .expect("active part snapshot");
    assert_eq!(snap.document_id, doc_id);
    assert_eq!(snap.document_kind, DocumentKind::Part);
    assert!(
        !snap.faces.is_empty(),
        "extruded part must tessellate display faces"
    );
    assert!(
        snap.faces.iter().any(|f| !f.triangles.is_empty()),
        "display faces must carry triangles"
    );
    assert!(
        !snap.browser_features.is_empty(),
        "browser must list authored Extrude feature"
    );

    let first_feat = snap.browser_features[0].id;
    assert!(
        snap.browser_features[0].editable,
        "Part feature browser rows must be editable"
    );
    let edit_tool = ws.edit_feature_tool(doc_id, first_feat).unwrap();
    let edit_spec = edit_tool.panel_spec();
    assert_eq!(edit_spec.command_id, "Create.Extrude");
    assert!(!edit_spec.sections.is_empty());

    let via_start = ws
        .start_command_tool(
            "Create.Extrude",
            ToolLaunchMode::Edit {
                target_id: first_feat,
            },
        )
        .unwrap();
    assert_eq!(via_start.command_id(), "Create.Extrude");

    // Transactional Apply (keep_open=true), rejected invalid edit, OK (keep_open=false), and Undo.
    let gen0 = ws.active_document().unwrap().generation();
    let _ = ws.edit_feature_in_repl(doc_id, first_feat).unwrap();
    let edit_res = ws.edit_active_tool_field("distance", PanelValue::Expression("18 mm".into()));
    assert!(edit_res.error.is_empty());
    let apply_msg = ws.commit_active_tool(true).unwrap();
    assert!(!apply_msg.is_empty());
    assert!(
        ws.repl().active_tool().is_some(),
        "Apply must keep tool active"
    );
    assert!(ws.active_document().unwrap().generation() > gen0);

    let _ = ws.edit_active_tool_field("distance", PanelValue::Expression("invalid_expr".into()));
    assert!(
        ws.commit_active_tool(false).is_err(),
        "invalid quantity expression must reject without dropping the tool"
    );
    assert!(ws.repl().active_tool().is_some());

    let _ = ws.edit_active_tool_field("distance", PanelValue::Expression("24 mm".into()));
    let _ = ws.commit_active_tool(false).unwrap();
    assert!(ws.repl().active_tool().is_none(), "OK must close the tool");
    ws.undo(doc_id).unwrap();
    ws.undo(doc_id).unwrap();

    // Place the open Part into an Assembly and verify world-space display triangles (B4).
    let asm_id = ws
        .create_document(DocumentKind::Assembly, "TopAsm", "0.1.0", &mut guids)
        .unwrap();
    assert!(ws.edit_feature_tool(asm_id, first_feat).is_err());
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
        call_ok(
            &host,
            oblikovati_api::wire::METHOD_ASSEMBLY_PLACE,
            json!({
                "document": doc_id.raw(),
                "name": "Bracket:1",
                "transform": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
            }),
        );
    }
    let asm_snap = ws.active_display_snapshot().unwrap().unwrap();
    assert_eq!(asm_snap.document_kind, DocumentKind::Assembly);
    assert!(
        !asm_snap.faces.is_empty() && asm_snap.faces.iter().any(|f| !f.triangles.is_empty()),
        "evaluated Assembly with placed Part must tessellate world display triangles"
    );
    assert!(
        !asm_snap.browser_features.is_empty()
            && asm_snap.browser_features.iter().all(|row| !row.editable),
        "Assembly occurrence browser rows must not advertise Part feature editing"
    );

    let drw_id = ws
        .create_document(DocumentKind::Drawing, "Sheet1", "0.1.0", &mut guids)
        .unwrap();
    let drw_snap = ws.active_display_snapshot().unwrap().unwrap();
    assert_eq!(drw_snap.document_id, drw_id);
    assert!(
        !drw_snap.browser_features.is_empty()
            && drw_snap.browser_features.iter().all(|row| !row.editable),
        "Drawing sheet browser rows must not advertise Part feature editing"
    );
}

#[test]
fn workspace_command_tools_keyboard_routing_search_repl_and_project_file() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids::default();

    // Zero-Doc CatalogState disables RequiresActiveDocument commands (B3).
    assert!(!ws.catalog().catalog_state().has_active_document);
    let zero_doc_res = ws.submit_command_line("E");
    assert!(
        !zero_doc_res.error.is_empty(),
        "Extrude must be disabled in Zero-Doc state"
    );

    let _doc_id = create_extruded_part(&mut ws, &mut guids);
    assert!(ws.catalog().catalog_state().has_active_document);
    ws.set_active_environment(SKETCH_ENVIRONMENT);
    assert_eq!(ws.active_environment(), SKETCH_ENVIRONMENT);
    assert_eq!(
        ws.catalog().catalog_state().active_environment,
        SKETCH_ENVIRONMENT
    );
    ws.set_active_environment(BASE_ENVIRONMENT);

    for cmd_id in [
        "Create.Extrude",
        "Create.Revolve",
        "Create.Sweep",
        "Create.Loft",
        "Modify.Fillet",
        "Modify.Chamfer",
        "Modify.Hole",
        "Modify.Shell",
        "Modify.MoveBodies",
        "Pattern.Rectangular",
        "Pattern.Circular",
        "Pattern.Mirror",
        "WorkPlane.Offset",
        "Sketch.Line",
        "Assembly.Place",
        "Drawing.BaseView",
    ] {
        let tool = ws
            .start_command_tool(cmd_id, ToolLaunchMode::Create)
            .unwrap_or_else(|e| panic!("start_command_tool({cmd_id}) failed: {e}"));
        assert_eq!(tool.command_id(), cmd_id);
        assert!(!tool.panel_spec().sections.is_empty());
    }
    assert!(
        ws.start_command_tool("Unknown.Command", ToolLaunchMode::Create)
            .is_err()
    );
    assert!(
        ws.edit_feature_tool(DocumentId::new(999).unwrap(), FeatureId::new(1).unwrap())
            .is_err()
    );

    // Search, descriptors, bindable operations, REPL, and keyboard routing.
    assert!(!ws.search_commands("extrude").is_empty());
    assert!(!ws.catalog_descriptors().is_empty());
    assert!(!ws.bindable_operations().is_empty());

    let key = KeyInputEvent {
        key: PhysicalKey::E,
        modifiers: KeyModifiers::default(),
        text: Some('e'),
        pressed: true,
        repeat: false,
    };
    assert_eq!(
        ws.route_key(&key, &RouterContext::default()),
        RouteDecision::BeginCommandTyping { seed: Some('e') }
    );

    let res = ws.submit_command_line("E");
    assert!(res.error.is_empty(), "unexpected REPL error: {}", res.error);
    assert!(res.awaiting);
    let esc = ws.escape_command_line();
    assert!(!esc.awaiting);

    // Load `.opj` project file through `DocumentFiles`.
    let project_path = Path::new("/virtual/shop.opj");
    ws.files_mut()
        .insert(project_path, b"name: \"Shop Floor\"\n".to_vec())
        .unwrap();
    ws.load_project_file(project_path).unwrap();
    assert_eq!(ws.project().name(), "Shop Floor");
    assert!(ws.project().root().is_some());
}

#[test]
fn command_bar_repl_launch_binds_active_part_parameter_sheet() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids::default();
    let doc_id = ws
        .create_document(DocumentKind::Part, "ParamPart", "0.1.0", &mut guids)
        .unwrap();
    let _ = ws
        .edit_part(doc_id, "add d0", |doc| doc.add_model_parameter("10 mm"))
        .unwrap();
    let started = ws.submit_command_line("E");
    assert!(started.error.is_empty() && started.awaiting);
    let ok = ws.edit_active_tool_field("distance", PanelValue::Expression("d0".into()));
    assert!(
        ok.error.is_empty(),
        "Command-Bar Extrude must accept live parameter d0: {}",
        ok.error
    );
    let bad = ws.edit_active_tool_field("distance", PanelValue::Expression("no_such_param".into()));
    assert!(!bad.error.is_empty());
    let _ = ws.escape_command_line();
}

fn create_sketched_part(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut TestGuids,
) -> DocumentId {
    let host = WorkspaceHost::new(ws, guids, "0.1.0");
    let created = call_ok(
        &host,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "ReplWirePart"}),
    );
    let sk = call_ok(
        &host,
        oblikovati_api::wire::METHOD_SKETCH_CREATE,
        json!({"plane": "xy"}),
    );
    let sid = sk["sketchIndex"].as_i64().unwrap();
    for [a, b] in [
        [[1.0, 0.0], [3.0, 0.0]],
        [[3.0, 0.0], [3.0, 2.0]],
        [[3.0, 2.0], [1.0, 2.0]],
        [[1.0, 2.0], [1.0, 0.0]],
    ] {
        call_ok(
            &host,
            oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": sid, "kind": "line", "points": [a, b]}),
        );
    }
    DocumentId::new(created["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn wire_command_line_submit_drains_pending_commit_into_workspace() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids::default();
    let doc_id = create_sketched_part(&mut ws, &mut guids);
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
        let start = call_ok(
            &host,
            oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT,
            json!({ "line": "EXTRUDE" }),
        );
        assert_eq!(start["awaiting"], true);
        let _ = call_ok(
            &host,
            oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT,
            json!({ "line": "0,0,0" }),
        );
        let _ = call_ok(
            &host,
            oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT,
            json!({ "line": "15" }),
        );
        let done_val = call_ok(
            &host,
            oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT,
            json!({ "line": "DONE" }),
        );
        let done: oblikovati_api::wire::CommandLineResult =
            serde_json::from_value(done_val).unwrap();
        assert!(done.error.is_empty(), "wire commit failed: {done:?}");
        assert!(!done.awaiting);
    }
    let snap = ws.active_display_snapshot().unwrap().unwrap();
    assert_eq!(snap.document_id, doc_id);
    assert_eq!(snap.browser_features.len(), 1);
}

fn add_rect_sketch(host: &dyn Caller, x0: f64, y0: f64, x1: f64, y1: f64) -> i64 {
    let sk = call_ok(
        host,
        oblikovati_api::wire::METHOD_SKETCH_CREATE,
        json!({"plane": "xy"}),
    );
    let sid = sk["sketchIndex"].as_i64().unwrap();
    for [a, b] in [
        [[x0, y0], [x1, y0]],
        [[x1, y0], [x1, y1]],
        [[x1, y1], [x0, y1]],
        [[x0, y1], [x0, y0]],
    ] {
        call_ok(
            host,
            oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": sid, "kind": "line", "points": [a, b]}),
        );
    }
    sid
}

fn create_circular_pattern_part(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut TestGuids,
) -> (DocumentId, FeatureId) {
    let doc_id = ws
        .create_document(DocumentKind::Part, "CircEditPart", "0.1.0", guids)
        .unwrap();
    let host = WorkspaceHost::new(ws, guids, "0.1.0");
    let sk1 = add_rect_sketch(&host, -30.0, -30.0, 30.0, 30.0);
    call_ok(
        &host,
        oblikovati_api::wire::METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sk1, "distance": "2 cm"}}),
    );
    let sk2 = add_rect_sketch(&host, 12.0, -4.0, 20.0, 4.0);
    let cut = call_ok(
        &host,
        oblikovati_api::wire::METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sk2, "distance": "2 cm", "operation": "cut"}}),
    );
    let cpat = call_ok(
        &host,
        oblikovati_api::wire::METHOD_FEATURES_ADD,
        json!({
            "kind": oblikovati_api::wire::featureargs::KIND_PATTERN_CIRCULAR,
            "args": { "sourceFeature": cut["id"], "count": 4, "angleDeg": 180.0 }
        }),
    );
    (
        doc_id,
        FeatureId::new(cpat["id"].as_u64().unwrap()).unwrap(),
    )
}

#[test]
fn circular_pattern_edit_tool_round_trip_preserves_angle_and_count_order() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids::default();
    let (doc_id, cpat_id) = create_circular_pattern_part(&mut ws, &mut guids);
    let _ = ws.edit_feature_in_repl(doc_id, cpat_id).unwrap();
    let a = ws.edit_active_tool_field("angle", PanelValue::Expression("270 deg".into()));
    assert!(a.error.is_empty(), "angle edit failed: {a:?}");
    let c = ws.edit_active_tool_field("count", PanelValue::Expression("6".into()));
    assert!(c.error.is_empty(), "count edit failed: {c:?}");
    ws.commit_active_tool(false).expect("commit circular edit");
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let got = call_ok(
        &host,
        oblikovati_api::wire::METHOD_FEATURES_GET,
        json!({ "id": cpat_id.raw() }),
    );
    let scalars = got["feature"]["scalars"].as_array().unwrap();
    assert!((scalars[0]["value"].as_f64().unwrap() - 270.0).abs() < 1e-4);
    assert!((scalars[1]["value"].as_f64().unwrap() - 6.0).abs() < 1e-4);
}
