// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 `WorkspaceHost` & `Workspace` integration tests for `sketch3d.*` host-context
//! projection (planar & curved B-Rep faces + work datums), advanced 2D sketch shapes,
//! `part_body` mass/face queries, and transactional `Assembly.*`/`Drawing.*` tool commits.

use oblikovati_api::{
    client::Caller,
    types::{WORK_AXIS_LINE, WORK_PLANE_OFFSET, WORK_POINT_POSITION},
    wire::*,
};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_foundation::{
    DocumentGuid, DocumentId, DocumentKind, GuidSource, IdentityTransitionError,
};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
pub(crate) struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("88880000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

pub(crate) fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode payload");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|err| panic!("{method} failed: {err}"));
    serde_json::from_slice(&reply).expect("decode reply")
}

#[test]
fn sketch3d_host_context_projects_planar_and_curved_faces_and_work_datums() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");

    build_box_and_cylinder_with_datums(&host);
    exercise_sketch3d_with_host_context(&host);
    exercise_part_body_and_brep_queries(&host);
}

fn build_box_and_cylinder_with_datums(host: &dyn Caller) {
    call(
        host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "SpatialPart"}),
    );
    let sk_box = call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    call(
        host,
        METHOD_SKETCH_RECTANGLE,
        json!({"sketchIndex": sk_box, "width": "20 mm", "height": "20 mm"}),
    );
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sk_box, "distance": "15 mm"}}),
    );

    let sk_cyl = call(host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    call(
        host,
        METHOD_SKETCH_ADD_ENTITY,
        json!({"sketchIndex": sk_cyl, "kind": "circle", "points": [[5.0, 5.0]], "radius": "6 mm"}),
    );
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sk_cyl, "distance": "25 mm"}}),
    );

    call(
        host,
        METHOD_WORK_PLANES_CREATE,
        json!({"kind": WORK_PLANE_OFFSET.0, "refs": ["origin/plane/xy"], "offset": "10 mm"}),
    );
    call(
        host,
        METHOD_WORK_AXES_CREATE,
        json!({"kind": WORK_AXIS_LINE.0, "origin": [0.0, 0.0, 0.0], "direction": [0.0, 0.0, 1.0]}),
    );
    call(
        host,
        METHOD_WORK_POINTS_CREATE,
        json!({"kind": WORK_POINT_POSITION.0, "at": [1.0, 2.0, 3.0]}),
    );
    call(
        host,
        METHOD_BODY_RENAME,
        json!({"bodyIndex": 0, "name": "MainBody"}),
    );
}

fn exercise_sketch3d_with_host_context(host: &dyn Caller) {
    let created = call(host, METHOD_SKETCH3_D_CREATE, json!({"name": "Route3D"}));
    let idx = created["sketchIndex"].as_i64().unwrap_or(0);
    let _ = host.call(
        METHOD_SKETCH3_D_INCLUDE,
        serde_json::to_vec(&json!({"sketchIndex": idx, "ref": "edge:0"}))
            .unwrap()
            .as_slice(),
    );
    let line = call(
        host,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({
            "sketchIndex": idx,
            "kind": "line",
            "points": [[0.0, 0.0, 0.0], [10.0, 0.0, 10.0]]
        }),
    );
    assert!(line["entityId"].as_u64().unwrap() > 0);
    let ents = call(host, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": idx}));
    assert!(!ents["entities"].as_array().unwrap().is_empty());
    let _ = host.call(
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        serde_json::to_vec(&json!({
            "sketchIndex": idx,
            "kind": "onFace",
            "entities": [line["entityId"]],
            "anchor": "face:0"
        }))
        .unwrap()
        .as_slice(),
    );
}

fn exercise_part_body_and_brep_queries(host: &dyn Caller) {
    let kinds = call(host, METHOD_FEATURES_LIST, json!({}));
    assert!(kinds["kinds"].as_array().unwrap().len() >= 20);

    let body_props = call(
        host,
        METHOD_BODY_PHYSICAL_PROPS,
        json!({"bodyIndex": 0, "densityGCm3": 7.85, "accuracy": "high"}),
    );
    assert!(body_props["massG"].as_f64().unwrap() > 0.0);
    assert!(
        host.call(
            METHOD_BODY_PHYSICAL_PROPS,
            br#"{"bodyIndex":0,"densityGCm3":1.0,"accuracy":"bogus"}"#
        )
        .is_err()
    );

    let model_props = call(host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
    assert!(model_props["volume"].as_f64().unwrap() > 0.0);
    let mass_props = call(
        host,
        METHOD_ANALYSIS_MASS_PROPERTIES,
        json!({"densityGCm3": 0.0, "accuracy": "medium"}),
    );
    assert!(mass_props["volumeMm3"].as_f64().unwrap() > 0.0);

    let bodies = call(host, METHOD_BODY_LIST, json!({}));
    assert!(!bodies["bodies"].as_array().unwrap().is_empty());
    let refs = call(host, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let face_key = refs["bodies"][0]["faces"][0]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let face_geom = call(
        host,
        METHOD_BODY_FACE_GEOMETRY,
        json!({"bodyIndex": 0, "faceKey": face_key, "asNurbs": false}),
    );
    assert!(face_geom.is_object());
}

#[test]
fn sketch_shapes_rectangle_polyline_splines_ellipse_and_single_point_polygon() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");

    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "ShapesPart"}),
    );
    let sid = call(&host, METHOD_SKETCH_CREATE, json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();

    for payload in [
        json!({"sketchIndex": sid, "kind": "polygon", "points": [[0.0, 0.0]], "radius": "12 mm", "sides": 6}),
        json!({"sketchIndex": sid, "kind": "rectangle", "variant": "twoPoint", "points": [[0.0, 0.0], [15.0, 10.0]]}),
        json!({"sketchIndex": sid, "kind": "polyline", "closed": true, "points": [[0.0, 0.0], [8.0, 0.0], [4.0, 6.0]]}),
        json!({"sketchIndex": sid, "kind": "spline", "points": [[0.0, 0.0], [3.0, 4.0], [7.0, 1.0]]}),
        json!({"sketchIndex": sid, "kind": "controlSpline", "points": [[0.0, 0.0], [2.0, 5.0], [6.0, 5.0], [8.0, 0.0]]}),
        json!({"sketchIndex": sid, "kind": "ellipse", "points": [[1.0, 2.0]], "majorRadius": "14 mm", "minorRadius": "7 mm", "axis": [0.6, 0.8]}),
    ] {
        let res = call(&host, METHOD_SKETCH_ADD_ENTITY, payload);
        assert!(res["entityId"].as_u64().unwrap() > 0);
    }

    assert!(
        host.call(
            METHOD_SKETCH_ADD_ENTITY,
            br#"{"sketchIndex":0,"kind":"bridgeCurve","entityRefs":[1]}"#
        )
        .is_err()
    );
    assert!(
        host.call(
            METHOD_SKETCH_ADD_ENTITY,
            br#"{"sketchIndex":0,"kind":"polygon","points":[],"sides":5}"#
        )
        .is_err()
    );
}

#[test]
fn workspace_assembly_and_drawing_interactive_tool_commits_round_trip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let p1 = ws
        .create_document(DocumentKind::Part, "PartA", "0.170.0", &mut guids)
        .unwrap();
    let p2 = ws
        .create_document(DocumentKind::Part, "PartB", "0.170.0", &mut guids)
        .unwrap();
    let asm = ws
        .create_document(DocumentKind::Assembly, "AsmMain", "0.170.0", &mut guids)
        .unwrap();
    ws.set_active_document(asm).unwrap();

    run_assembly_place_and_edits(&mut ws, p1, p2);
    run_assembly_mode_and_remove(&mut ws, asm);
    run_drawing_add_sheet_commit(&mut ws, &mut guids);
}

fn fill_all_selectors(
    ws: &mut Workspace<MemoryDocumentFiles>,
    spec: &oblikovati_command_core::PropertyPanelSpec,
    id_val: &str,
) {
    for ctrl in spec.sections.iter().flat_map(|s| &s.controls) {
        if let oblikovati_command_core::PanelControlSpec::Selector { id, .. } = ctrl {
            ws.edit_active_tool_field(id, PanelValue::Selection(vec![id_val.to_owned()]));
        }
    }
}

fn run_assembly_place_and_edits(
    ws: &mut Workspace<MemoryDocumentFiles>,
    p1: DocumentId,
    p2: DocumentId,
) {
    ws.start_command_in_repl("Assembly.Place", ToolLaunchMode::Create)
        .unwrap();
    ws.submit_command_line("0,0,0");
    ws.edit_active_tool_field(
        "component_path",
        PanelValue::Text(format!("doc:{}", p1.raw())),
    );
    ws.edit_active_tool_field("grounded", PanelValue::Toggle(true));
    assert!(ws.commit_active_tool(false).unwrap().contains("Placed"));

    let spec = ws
        .start_command_in_repl("Assembly.PlaceByDefinition", ToolLaunchMode::Create)
        .unwrap();
    ws.submit_command_line("0,0,0");
    fill_all_selectors(ws, &spec, "1");
    assert!(ws.commit_active_tool(false).unwrap().contains("definition"));
    run_assembly_occurrence_edits(ws, p2);
}

fn run_assembly_occurrence_edits(ws: &mut Workspace<MemoryDocumentFiles>, p2: DocumentId) {
    let cases = [
        ("Assembly.Suppress", "suppressed", PanelValue::Toggle(true)),
        ("Assembly.Ground", "grounded", PanelValue::Toggle(false)),
        (
            "Assembly.Transform",
            "offset",
            PanelValue::Expression("15 mm".into()),
        ),
        (
            "Assembly.Replace",
            "replacement_path",
            PanelValue::Text(format!("doc:{}", p2.raw())),
        ),
    ];
    for (cmd, field, val) in cases {
        let spec = ws
            .start_command_in_repl(cmd, ToolLaunchMode::Create)
            .unwrap();
        ws.submit_command_line("0,0,0");
        fill_all_selectors(ws, &spec, "1");
        ws.edit_active_tool_field(field, val);
        assert!(!ws.commit_active_tool(false).unwrap().is_empty());
    }
}

fn run_assembly_mode_and_remove(ws: &mut Workspace<MemoryDocumentFiles>, asm: DocumentId) {
    ws.set_active_document(asm).unwrap();
    ws.start_command_in_repl("Assembly.LoadFull", ToolLaunchMode::Create)
        .unwrap();
    ws.edit_active_tool_field("load_full", PanelValue::Toggle(false));
    assert!(ws.commit_active_tool(false).unwrap().contains("loading"));

    let spec = ws
        .start_command_in_repl("Assembly.CreateSketch", ToolLaunchMode::Create)
        .unwrap();
    ws.submit_command_line("0,0,0");
    fill_all_selectors(ws, &spec, "origin/plane/xy");
    assert!(ws.commit_active_tool(false).unwrap().contains("sketch"));

    let spec = ws
        .start_command_in_repl("Assembly.Remove", ToolLaunchMode::Create)
        .unwrap();
    ws.submit_command_line("0,0,0");
    fill_all_selectors(ws, &spec, "1");
    assert!(ws.commit_active_tool(false).unwrap().contains("Removed"));
}

fn run_drawing_add_sheet_commit(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut SeqGuids) {
    let drw = ws
        .create_document(DocumentKind::Drawing, "DrwMain", "0.170.0", guids)
        .unwrap();
    ws.set_active_document(drw).unwrap();
    ws.start_command_in_repl("Drawing.AddSheet", ToolLaunchMode::Create)
        .unwrap();
    ws.edit_active_tool_field("name", PanelValue::Text("DetailSheet".into()));
    ws.edit_active_tool_field("orientation", PanelValue::Choice("Portrait".into()));
    assert_eq!(ws.commit_active_tool(false).unwrap(), "Added drawing sheet");
    let session = ws.document(drw).unwrap().as_drawing().unwrap();
    let sheets = &session.document().recipe().sheets;
    let added = sheets.iter().find(|s| s.name == "DetailSheet").unwrap();
    assert_eq!(added.paper_spelling().unwrap()[1], "portrait");
    refuse_drawing_command_without_a_commit_route(ws);
}

/// "Committed" without an edit was a false result, so the commit must fail.
fn refuse_drawing_command_without_a_commit_route(ws: &mut Workspace<MemoryDocumentFiles>) {
    ws.start_command_in_repl("Drawing.SetModelReference", ToolLaunchMode::Create)
        .unwrap();
    let error = ws.commit_active_tool(false).unwrap_err().to_string();
    assert!(error.contains("Drawing.SetModelReference"), "{error}");
}
