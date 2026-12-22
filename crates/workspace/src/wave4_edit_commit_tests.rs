// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `build_edit_args` dirty-control filtering and Sculpt/Trim/Mesh edit commits (#4304).

use crate::{Workspace, WorkspaceHost, workspace_tool_commit::build_edit_args};
use oblikovati_api::{
    client::Caller,
    types::{
        WORK_AXIS_TWO_POINTS, WORK_PLANE_LINE_AND_POINT, WORK_PLANE_NORMAL_TO_CURVE,
        WORK_PLANE_PLANE_AND_POINT, WORK_PLANE_THREE_POINTS, WORK_PLANE_TWO_LINES,
        WORK_POINT_ON_POINT, WORK_POINT_POSITION, WORK_REF_CENTER, WORK_REF_X_AXIS,
        WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE, WORK_REF_Y_AXIS, WORK_REF_Z_AXIS,
    },
    wire::{METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, featureargs},
};
use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind,
};
use oblikovati_foundation::{DocumentGuid, FeatureId, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Default)]
struct EditGuids(u64);

impl GuidSource for EditGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_part(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut EditGuids,
    m: &str,
    v: Value,
) -> Value {
    let host = WorkspaceHost::new(ws, guids, "0.170.0");
    let raw = host.call(m, &serde_json::to_vec(&v).unwrap()).unwrap();
    serde_json::from_slice(&raw).unwrap()
}

fn new_part_ws(name: &str) -> (Workspace<MemoryDocumentFiles>, EditGuids) {
    let (mut ws, mut guids) = (
        Workspace::new(MemoryDocumentFiles::default()),
        EditGuids::default(),
    );
    let _ = call_part(
        &mut ws,
        &mut guids,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": name }),
    );
    (ws, guids)
}

fn add_feature(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut EditGuids,
    kind: &str,
    args: Value,
) -> FeatureId {
    let res = call_part(
        ws,
        guids,
        METHOD_FEATURES_ADD,
        json!({ "kind": kind, "args": args }),
    );
    FeatureId::new(res["id"].as_u64().unwrap()).unwrap()
}

fn choice_control() -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: "trimMode".into(),
        label: "Keep".into(),
        radio: true,
        options: vec!["KeepInside".into(), "KeepOutside".into()],
        selected: "KeepInside".into(),
    }
}

fn selector_control() -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: "surfaces".into(),
        label: "Surfaces".into(),
        kind: SelectorKind::Body,
        selected_count: 0,
        min_count: 1,
        max_count: None,
    }
}

fn edit_spec() -> PropertyPanelSpec {
    let tog = PanelControlSpec::Toggle {
        id: "solid".into(),
        label: "Solid".into(),
        checked: false,
    };
    let mut spec = PropertyPanelSpec::new("Surface.Edit", "Edit");
    spec.sections.push(PanelSection {
        id: "s".into(),
        title: "Edit".into(),
        collapsed: false,
        controls: vec![selector_control(), tog, choice_control()],
    });
    spec
}

fn hydrated_baseline() -> BTreeMap<String, PanelValue> {
    BTreeMap::from([
        (
            "surfaces".into(),
            PanelValue::Selection(vec!["1 surface(s)".into()]),
        ),
        ("trimMode".into(), PanelValue::Choice("KeepOutside".into())),
        ("solid".into(), PanelValue::Toggle(true)),
    ])
}

#[test]
fn build_edit_args_omits_unmodified_baseline_and_serializes_modified_controls() {
    let (spec, base) = (edit_spec(), hydrated_baseline());
    assert_eq!(build_edit_args(&spec, &base, &base).0, None);
    let mut edited = base.clone();
    edited.insert(
        "surfaces".into(),
        PanelValue::Selection(vec!["aabb".into(), "ccdd".into()]),
    );
    edited.insert("trimMode".into(), PanelValue::Choice("KeepInside".into()));
    edited.insert("solid".into(), PanelValue::Toggle(false));
    let expected =
        json!({ "surfaces": ["aabb", "ccdd"], "trimMode": "KeepInside", "solid": false });
    assert_eq!(build_edit_args(&spec, &edited, &base).0, Some(expected));
}

#[test]
fn sculpt_edit_commit_succeeds_without_placeholder_failure() {
    let (mut ws, mut guids) = new_part_ws("SculptEdit");
    let bx = json!({ "sizeX": "6 cm", "sizeY": "6 cm", "sizeZ": "6 cm" });
    let _ = add_feature(&mut ws, &mut guids, featureargs::KIND_FREEFORM_BOX, bx);
    let pl = json!({ "sizeX": "12 cm", "sizeY": "12 cm" });
    let _ = add_feature(&mut ws, &mut guids, featureargs::KIND_FREEFORM_PLANE, pl);
    let sc = json!({ "operation": "Fill" });
    let feat_id = add_feature(&mut ws, &mut guids, featureargs::KIND_SCULPT, sc);
    let spec = commit_field_edit(
        &mut ws,
        feat_id,
        "operation",
        PanelValue::Choice("Remove".into()),
    );
    assert_eq!(find_choice(&spec, "operation").as_deref(), Some("Remove"));
}

fn commit_field_edit(
    ws: &mut Workspace<MemoryDocumentFiles>,
    feat_id: FeatureId,
    field: &str,
    val: PanelValue,
) -> PropertyPanelSpec {
    let doc_id = ws.active_document_id().unwrap();
    ws.edit_feature_in_repl(doc_id, feat_id).unwrap();
    let res = ws.edit_active_tool_field(field, val);
    assert!(res.error.is_empty(), "{}", res.error);
    ws.commit_active_tool(false).unwrap();
    ws.edit_feature_in_repl(doc_id, feat_id).unwrap()
}

fn find_choice(spec: &PropertyPanelSpec, target: &str) -> Option<String> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::EnumChoice { id, selected, .. } if id == target => {
                Some(selected.clone())
            }
            _ => None,
        })
}

fn find_toggle(spec: &PropertyPanelSpec, target: &str) -> Option<bool> {
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            PanelControlSpec::Toggle { id, checked, .. } if id == target => Some(*checked),
            _ => None,
        })
}

#[test]
fn trim_scalar_mode_index_not_shadowed_by_hydrated_trim_mode() {
    let (mut ws, mut guids) = new_part_ws("TrimScalar");
    let net = json!({ "uCurves": [[[0.0, 0.0, 0.0], [8.0, 0.0, 0.0]], [[0.0, 6.0, 0.0], [8.0, 6.0, 0.0]]] });
    let _ = add_feature(&mut ws, &mut guids, featureargs::KIND_NETWORK_SURFACE, net);
    let trim =
        json!({ "origin": [4.0, 0.0, 0.0], "normal": [1.0, 0.0, 0.0], "trimMode": "keepOutside" });
    let feat_id = add_feature(&mut ws, &mut guids, featureargs::KIND_TRIM, trim);
    let spec = commit_field_edit(
        &mut ws,
        feat_id,
        "modeIndex",
        PanelValue::Expression("0".into()),
    );
    assert_eq!(
        find_choice(&spec, "trimMode").as_deref(),
        Some("KeepInside")
    );
}

const TETRA_STL: &str = concat!(
    "solid t\n",
    "facet normal 0 0 -1\nouter loop\nvertex 0 0 0\nvertex 0 1 0\nvertex 1 0 0\nendloop\nendfacet\n",
    "facet normal 0 -1 0\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 0 1\nendloop\nendfacet\n",
    "facet normal -1 0 0\nouter loop\nvertex 0 0 0\nvertex 0 0 1\nvertex 0 1 0\nendloop\nendfacet\n",
    "facet normal 1 1 1\nouter loop\nvertex 1 0 0\nvertex 0 1 0\nvertex 0 0 1\nendloop\nendfacet\n",
    "endsolid t"
);

#[test]
fn mesh_scalar_iterations_not_shadowed_by_hydrated_solid() {
    let (mut ws, mut guids) = new_part_ws("MeshScalar");
    let mesh = json!({ "path": TETRA_STL, "solid": true });
    let feat_id = add_feature(&mut ws, &mut guids, featureargs::KIND_MESH, mesh);
    let spec = commit_field_edit(
        &mut ws,
        feat_id,
        "iterations",
        PanelValue::Expression("0".into()),
    );
    assert_eq!(find_toggle(&spec, "solid"), Some(false));
}

fn assert_selector_roundtrip(
    ws: &mut Workspace<MemoryDocumentFiles>,
    id: FeatureId,
    field: &str,
    vals: Vec<String>,
) {
    let doc_id = ws.active_document_id().unwrap();
    ws.edit_feature_in_repl(doc_id, id).unwrap();
    ws.commit_active_tool(false).unwrap();
    let _ = commit_field_edit(ws, id, field, PanelValue::Selection(vals.clone()));
    let after = ws.edit_feature_tool(doc_id, id).unwrap().commit_values();
    assert_eq!(after.get(field), Some(&PanelValue::Selection(vals)));
}

fn shown_bodies(ws: &Workspace<MemoryDocumentFiles>, id: FeatureId, field: &str) -> Vec<String> {
    let doc_id = ws.active_document_id().unwrap();
    let values = ws.edit_feature_tool(doc_id, id).unwrap().commit_values();
    match values.get(field) {
        Some(PanelValue::Selection(keys)) => keys.clone(),
        other => panic!("{field}: {other:?}"),
    }
}

/// Select bodies by feature number; the panel then shows their reference keys.
fn select_bodies(
    ws: &mut Workspace<MemoryDocumentFiles>,
    id: FeatureId,
    field: &str,
    bodies: &[FeatureId],
) -> Vec<String> {
    let tags = bodies.iter().map(|body| format!("body:{}", body.raw()));
    commit_field_edit(ws, id, field, PanelValue::Selection(tags.collect()));
    let keys = shown_bodies(ws, id, field);
    assert_eq!(keys.len(), bodies.len(), "{keys:?}");
    assert_selector_roundtrip(ws, id, field, keys.clone());
    keys
}

#[test]
fn sculpt_selector_and_unchanged_edits_succeed() {
    let (mut ws, mut guids) = new_part_ws("SculptSel");
    let bx = json!({ "sizeX": "6 cm", "sizeY": "6 cm", "sizeZ": "6 cm" });
    let _ = add_feature(&mut ws, &mut guids, featureargs::KIND_FREEFORM_BOX, bx);
    let pl = json!({ "sizeX": "12 cm", "sizeY": "12 cm" });
    let p1 = add_feature(&mut ws, &mut guids, featureargs::KIND_FREEFORM_PLANE, pl);
    let op = json!({ "operation": "Fill" });
    let sc = add_feature(&mut ws, &mut guids, featureargs::KIND_SCULPT, op);
    select_bodies(&mut ws, sc, "surfaces", &[p1]);
}

#[test]
fn delete_body_selector_and_unchanged_edits_succeed() {
    let (mut ws, mut guids) = new_part_ws("DeleteBodySel");
    let bx = json!({ "sizeX": "6 cm", "sizeY": "6 cm", "sizeZ": "6 cm" });
    let _ = add_feature(
        &mut ws,
        &mut guids,
        featureargs::KIND_FREEFORM_BOX,
        bx.clone(),
    );
    let b2 = add_feature(&mut ws, &mut guids, featureargs::KIND_FREEFORM_BOX, bx);
    let res = call_part(
        &mut ws,
        &mut guids,
        "body.delete",
        json!({ "bodyIndex": 0 }),
    );
    let db = FeatureId::new(res["id"].as_u64().unwrap()).unwrap();
    let before = shown_bodies(&ws, db, "bodies");
    assert_ne!(select_bodies(&mut ws, db, "bodies", &[b2]), before);
}

fn datum_point(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut EditGuids,
    at: [f64; 3],
) -> String {
    let kind = WORK_POINT_POSITION.0.as_ref();
    let args = json!({ "kind": kind, "at": at });
    let res = call_part(ws, guids, "workPoints.create", args);
    format!("point/{}", res["index"].as_u64().unwrap())
}

fn check_datum(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut EditGuids,
    spec: (&str, &str, Value, &str, Vec<String>),
) {
    let (method, kind, refs, field, vals) = spec;
    let res = call_part(ws, guids, method, json!({ "kind": kind, "refs": refs }));
    let id = FeatureId::new(res["index"].as_u64().unwrap()).unwrap();
    assert_selector_roundtrip(ws, id, field, vals);
}

fn setup_datum_points(name: &str) -> (Workspace<MemoryDocumentFiles>, EditGuids, [String; 3]) {
    let (mut ws, mut guids) = new_part_ws(name);
    let r1 = datum_point(&mut ws, &mut guids, [1.0, 0.0, 0.0]);
    let r2 = datum_point(&mut ws, &mut guids, [0.0, 1.0, 0.0]);
    let r3 = datum_point(&mut ws, &mut guids, [0.0, 0.0, 1.0]);
    (ws, guids, [r1, r2, r3])
}

fn check_plane_datum(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut EditGuids,
    kind: &str,
    refs: Value,
    edit: (&str, Vec<String>),
) {
    let args = json!({ "kind": kind, "refs": refs });
    let res = call_part(ws, guids, "workPlanes.create", args);
    let id = FeatureId::new(res["index"].as_u64().unwrap()).unwrap();
    assert_selector_roundtrip(ws, id, edit.0, edit.1);
}

#[test]
fn work_plane_parallel_and_three_point_selector_edits() {
    let (mut ws, mut guids, [r1, r2, r3]) = setup_datum_points("WorkPlaneDatumsA");
    let (c, xy, xz) = (WORK_REF_CENTER, WORK_REF_XY_PLANE, WORK_REF_XZ_PLANE);
    let k1 = WORK_PLANE_PLANE_AND_POINT.0.as_ref();
    let k2 = WORK_PLANE_THREE_POINTS.0.as_ref();
    let p_edit = ("base_plane", vec![xz.into()]);
    let t_edit = ("points", vec![c.into(), r2.clone(), r3]);
    check_plane_datum(&mut ws, &mut guids, k1, json!([xy, r1]), p_edit);
    check_plane_datum(&mut ws, &mut guids, k2, json!([c, r1, r2]), t_edit);
}

#[test]
fn work_plane_axis_datum_selector_edits() {
    let (mut ws, mut guids, [_, r2, _]) = setup_datum_points("WorkPlaneDatumsB");
    let (x, y, z) = (WORK_REF_X_AXIS, WORK_REF_Y_AXIS, WORK_REF_Z_AXIS);
    let k3 = WORK_PLANE_LINE_AND_POINT.0.as_ref();
    let k4 = WORK_PLANE_NORMAL_TO_CURVE.0.as_ref();
    let k5 = WORK_PLANE_TWO_LINES.0.as_ref();
    // The point is on the Y axis, so only another axis makes a plane with it.
    let e3 = ("axis", vec![z.into()]);
    let e4 = ("axis", vec![z.into()]);
    let e5 = ("axes", vec![y.into(), z.into()]);
    check_plane_datum(&mut ws, &mut guids, k3, json!([x, r2]), e3);
    check_plane_datum(&mut ws, &mut guids, k4, json!([x, r2]), e4);
    check_plane_datum(&mut ws, &mut guids, k5, json!([x, y]), e5);
}

#[test]
fn work_axis_and_point_datum_slices_support_selector_edits() {
    let (mut ws, mut guids, [r1, _, r3]) = setup_datum_points("WorkAxisPointDatums");
    let (c, ka, kp) = (
        WORK_REF_CENTER,
        WORK_AXIS_TWO_POINTS.0.as_ref(),
        WORK_POINT_ON_POINT.0.as_ref(),
    );
    let ax = (
        "workAxes.create",
        ka,
        json!([c, r1]),
        "points",
        vec![c.into(), r3.clone()],
    );
    let pt = ("workPoints.create", kp, json!([r1]), "reference", vec![r3]);
    check_datum(&mut ws, &mut guids, ax);
    check_datum(&mut ws, &mut guids, pt);
}

#[test]
fn work_plane_offset_selector_edit() {
    use oblikovati_api::types::WORK_PLANE_OFFSET;
    let (mut ws, mut guids) = new_part_ws("WorkPlaneOffsetSel");
    let kind = WORK_PLANE_OFFSET.0.as_ref();
    let args = json!({ "kind": kind, "refs": [WORK_REF_XY_PLANE], "offset": "2 cm" });
    let res = call_part(&mut ws, &mut guids, "workPlanes.create", args);
    let id = FeatureId::new(res["index"].as_u64().unwrap()).unwrap();
    assert_selector_roundtrip(&mut ws, id, "base_plane", vec![WORK_REF_XZ_PLANE.into()]);
}

#[test]
fn work_plane_angle_axis_selector_edit() {
    use oblikovati_api::types::WORK_PLANE_LINE_PLANE_ANGLE;
    let (mut ws, mut guids) = new_part_ws("WorkPlaneAngleSel");
    let kind = WORK_PLANE_LINE_PLANE_ANGLE.0.as_ref();
    let refs = [WORK_REF_X_AXIS, WORK_REF_XY_PLANE];
    let args = json!({ "kind": kind, "refs": refs, "angle": "30 deg" });
    let res = call_part(&mut ws, &mut guids, "workPlanes.create", args);
    let id = FeatureId::new(res["index"].as_u64().unwrap()).unwrap();
    assert_selector_roundtrip(&mut ws, id, "axis", vec![WORK_REF_Y_AXIS.into()]);
    // The Y axis is normal to the XZ plane, so that plane cannot be the reference.
    let doc_id = ws.active_document_id().unwrap();
    ws.edit_feature_in_repl(doc_id, id).unwrap();
    let normal = PanelValue::Selection(vec![WORK_REF_XZ_PLANE.into()]);
    ws.edit_active_tool_field("base_plane", normal);
    let error = ws.commit_active_tool(false).unwrap_err().to_string();
    assert!(error.contains("WorkPlane.AtAngleAboutAxis"), "{error}");
    let _ = ws.escape_command_line();
    let yz = vec![oblikovati_api::types::WORK_REF_YZ_PLANE.into()];
    assert_selector_roundtrip(&mut ws, id, "base_plane", yz);
}

fn setup_sculpt_two_planes() -> (Workspace<MemoryDocumentFiles>, [FeatureId; 3]) {
    let (mut ws, mut guids) = new_part_ws("SculptNewSolid");
    let bx = json!({ "sizeX": "6 cm", "sizeY": "6 cm", "sizeZ": "6 cm" });
    let _ = add_feature(&mut ws, &mut guids, featureargs::KIND_FREEFORM_BOX, bx);
    let pl = json!({ "sizeX": "12 cm", "sizeY": "12 cm" });
    let kp = featureargs::KIND_FREEFORM_PLANE;
    let p1 = add_feature(&mut ws, &mut guids, kp, pl.clone());
    let p2 = add_feature(&mut ws, &mut guids, kp, pl);
    let args =
        json!({ "operation": "Fill", "surfaces": [{ "bodyIndex": 1, "direction": "positive" }] });
    let sc = add_feature(&mut ws, &mut guids, featureargs::KIND_SCULPT, args);
    (ws, [sc, p1, p2])
}

#[test]
fn a_sculpt_edit_that_the_kernel_cannot_make_keeps_the_feature() {
    let (mut ws, [sc, _, _]) = setup_sculpt_two_planes();
    let doc_id = ws.active_document_id().unwrap();
    ws.edit_feature_in_repl(doc_id, sc).unwrap();
    // One plane does not enclose a volume.
    ws.edit_active_tool_field("operation", PanelValue::Choice("NewSolid".into()));
    let error = ws.commit_active_tool(false).unwrap_err().to_string();
    assert!(error.contains("closed solid volume"), "{error}");
    let kept = ws.edit_feature_in_repl(doc_id, sc).unwrap();
    assert_eq!(find_choice(&kept, "operation").as_deref(), Some("Fill"));
    let remove = PanelValue::Choice("Remove".into());
    let changed = commit_field_edit(&mut ws, sc, "operation", remove);
    assert_eq!(
        find_choice(&changed, "operation").as_deref(),
        Some("Remove")
    );
}

#[test]
fn sculpt_hydrated_selector_append_succeeds() {
    let (mut ws, [sc, p1, p2]) = setup_sculpt_two_planes();
    let first = shown_bodies(&ws, sc, "surfaces");
    let both = select_bodies(&mut ws, sc, "surfaces", &[p1, p2]);
    assert_eq!(first, both[..1]);
    assert_ne!(both[0], both[1]);
}
