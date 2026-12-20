// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `build_edit_args` dirty-control filtering and Sculpt/Trim/Mesh edit commits (#4304).

use crate::{Workspace, WorkspaceHost, workspace_tool_commit::build_edit_args};
use oblikovati_api::{
    client::Caller,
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
