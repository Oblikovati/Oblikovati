// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for runtime surfacing wire (`surfacing_wire.rs`) and certified sketch drag wire
//! (`sketch_drag_wire.rs`).

use super::super::{
    sketch_drag_wire::{compute_certified_sketch_drag, try_dispatch_certified_sketch_drag},
    surfacing_wire::{RuntimeStudioViewState, try_dispatch_runtime_surfacing},
    wire_server::WireRequest,
};
use crate::{HeadSketchWork, HeadWork, HeadWorkStatus, scripts::ScriptDocumentOwner};
use oblikovati_api::{
    Error as ClientError,
    client::Caller,
    types::{DisplayModeEnum, REALISTIC_RENDERING, SHADED_WITH_EDGES_RENDERING},
    wire::{
        METHOD_FEATURES_ADD, METHOD_SKETCH_TRANSFORM, METHOD_VIEW_GET_DISPLAY_MODE,
        METHOD_VIEW_GET_SHADOWS, METHOD_VIEW_LIST_DISPLAY_MODES, METHOD_VIEW_SET_DISPLAY_MODE,
        METHOD_VIEW_SET_SHADOWS, ShadowSettings,
    },
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::surfacing_feature::SurfacingFeatureDefinition,
    history::{DocumentSnapshot, PartEvalSnapshot},
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchPlane, SketchPoint2D,
    },
    surfacing::primary_surfaces::NurbsSurfacePatch,
};
use serde_json::{Value, json};

struct StubCaller;

impl Caller for StubCaller {
    fn call(&self, _method: &str, _params: &[u8]) -> Result<Vec<u8>, ClientError> {
        Ok(b"{}".to_vec())
    }
}

struct FakeSurfacingDragOwner {
    drag_result: Result<Option<()>, String>,
    surfacing_result: Result<Option<(u64, String, String)>, String>,
    last_drag_commit: Option<bool>,
    recorded_ops: Vec<Option<String>>,
}

impl Default for FakeSurfacingDragOwner {
    fn default() -> Self {
        Self {
            drag_result: Ok(Some(())),
            surfacing_result: Ok(Some((7, "Surf1".into(), "meshSurface".into()))),
            last_drag_commit: None,
            recorded_ops: Vec::new(),
        }
    }
}

impl HeadSketchWork for FakeSurfacingDragOwner {}

impl HeadWork for FakeSurfacingDragOwner {
    fn poll(&mut self, _budget: usize) -> Result<HeadWorkStatus, String> {
        Ok(HeadWorkStatus::default())
    }

    fn close_allowed(&mut self) -> Result<bool, String> {
        Ok(true)
    }

    fn finish(&mut self) -> Result<(), String> {
        Ok(())
    }
}

impl ScriptDocumentOwner for FakeSurfacingDragOwner {
    type Host<'a> = StubCaller;

    fn script_host(&mut self) -> Self::Host<'_> {
        StubCaller
    }

    fn certified_sketch_drag(
        &mut self,
        _sketch_index: i64,
        _entities: &[u64],
        _delta_user: [f64; 2],
        commit: bool,
    ) -> Result<Option<()>, String> {
        self.last_drag_commit = Some(commit);
        self.drag_result.clone()
    }

    fn add_surfacing_operation(
        &mut self,
        requested_name: Option<String>,
        _def: SurfacingFeatureDefinition,
    ) -> Result<Option<(u64, String, String)>, String> {
        self.recorded_ops.push(requested_name);
        self.surfacing_result.clone()
    }
}

fn wire_req(id: u64, method: &str) -> WireRequest {
    WireRequest {
        id,
        method: method.to_owned(),
        params: Value::Null,
    }
}

fn sample_planar_patch_json() -> Value {
    let patch = NurbsSurfacePatch {
        u_degree: 1,
        v_degree: 1,
        u_knots: vec![0.0, 0.0, 1.0, 1.0],
        v_knots: vec![0.0, 0.0, 1.0, 1.0],
        cv_grid: vec![
            vec![[0.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
            vec![[10.0, 0.0, 0.0], [10.0, 10.0, 0.0]],
        ],
        weights: None,
    };
    serde_json::to_value(patch).expect("patch json")
}

fn sample_mesh_args_json(mode: &str) -> Value {
    let n = 6usize;
    let mut vertices = Vec::new();
    for iy in 0..n {
        for ix in 0..n {
            let z = if (1..n - 1).contains(&ix) && (1..n - 1).contains(&iy) {
                1.0
            } else {
                0.0
            };
            vertices.push([ix as f64 * 2.0, iy as f64 * 2.0, z]);
        }
    }
    let mut triangles = Vec::new();
    for iy in 0..(n - 1) {
        for ix in 0..(n - 1) {
            let i0 = iy * n + ix;
            let i1 = i0 + 1;
            let i2 = i0 + n;
            let i3 = i2 + 1;
            triangles.push([i0, i1, i3]);
            triangles.push([i0, i3, i2]);
        }
    }
    let iterations = if mode == "reduce" { 24 } else { 1 };
    json!({
        "name": "MeshOp",
        "mode": mode,
        "vertices": vertices,
        "triangles": triangles,
        "iterations": iterations,
        "factor": 0.5
    })
}

#[test]
fn studio_view_state_persists_display_modes_and_validates_shadows() {
    let mut state = RuntimeStudioViewState::default();
    assert!(
        state
            .try_dispatch(&wire_req(1, "documents.list"), b"{}")
            .is_none()
    );

    let initial = state
        .try_dispatch(&wire_req(2, METHOD_VIEW_GET_DISPLAY_MODE), b"{}")
        .expect("getDisplayMode");
    assert_eq!(
        initial.ok.expect("ok")["mode"],
        json!(SHADED_WITH_EDGES_RENDERING.0)
    );

    let set_ok = state
        .try_dispatch(
            &wire_req(3, METHOD_VIEW_SET_DISPLAY_MODE),
            serde_json::to_vec(&json!({ "mode": REALISTIC_RENDERING.0 }))
                .expect("json")
                .as_slice(),
        )
        .expect("setDisplayMode");
    assert_eq!(set_ok.ok.expect("ok")["name"], json!("Realistic"));

    let set_bad = state
        .try_dispatch(
            &wire_req(4, METHOD_VIEW_SET_DISPLAY_MODE),
            serde_json::to_vec(&json!({ "mode": DisplayModeEnum(999_999).0 }))
                .expect("json")
                .as_slice(),
        )
        .expect("bad mode");
    assert!(
        set_bad
            .error
            .expect("err")
            .contains("unknown DisplayModeEnum")
    );

    let listed = state
        .try_dispatch(&wire_req(5, METHOD_VIEW_LIST_DISPLAY_MODES), b"{}")
        .expect("list");
    let modes = listed.ok.expect("modes")["modes"]
        .as_array()
        .expect("array")
        .clone();
    assert_eq!(modes.len(), 12);
    assert!(
        modes
            .iter()
            .any(|m| m["name"] == "Realistic" && m["active"] == true)
    );

    let shadows = ShadowSettings {
        density: 0.6,
        softness: 0.4,
        ..Default::default()
    };
    let shadows_ok = state
        .try_dispatch(
            &wire_req(6, METHOD_VIEW_SET_SHADOWS),
            serde_json::to_vec(&shadows).expect("json").as_slice(),
        )
        .expect("setShadows");
    assert!(shadows_ok.error.is_none(), "{:?}", shadows_ok.error);

    let get_shadows = state
        .try_dispatch(&wire_req(7, METHOD_VIEW_GET_SHADOWS), b"{}")
        .expect("getShadows");
    assert_eq!(get_shadows.ok.expect("ok")["density"], json!(0.6));

    let bad_density = ShadowSettings {
        density: 1.5,
        ..Default::default()
    };
    let bad_softness = ShadowSettings {
        softness: -0.1,
        ..Default::default()
    };
    for bad in [bad_density, bad_softness] {
        let resp = state
            .try_dispatch(
                &wire_req(8, METHOD_VIEW_SET_SHADOWS),
                serde_json::to_vec(&bad).expect("json").as_slice(),
            )
            .expect("bad shadows");
        assert!(resp.error.is_some());
    }
}

#[test]
fn runtime_surfacing_dispatches_mesh_and_deform_variants_and_rejects_invalid_inputs() {
    let mut owner = FakeSurfacingDragOwner::default();
    assert!(
        try_dispatch_runtime_surfacing(&wire_req(1, "documents.list"), b"{}", &mut owner).is_none()
    );
    let non_surf = serde_json::to_vec(&json!({ "kind": "extrude", "args": {} })).expect("json");
    assert!(
        try_dispatch_runtime_surfacing(&wire_req(2, METHOD_FEATURES_ADD), &non_surf, &mut owner)
            .is_none()
    );

    for (kind, mode) in [
        ("meshSurface", "fitNurbsFromMesh"),
        ("nurbsToMesh", "nurbsToMesh"),
        ("meshSmooth", "smooth"),
        ("meshReduce", "reduce"),
        ("meshHoleFill", "holeFill"),
        ("meshOffset", "offset"),
        ("fitNurbsFromMesh", "fitNurbs"),
    ] {
        let payload = serde_json::to_vec(&json!({
            "kind": kind,
            "args": sample_mesh_args_json(mode)
        }))
        .expect("json");
        let resp =
            try_dispatch_runtime_surfacing(&wire_req(3, METHOD_FEATURES_ADD), &payload, &mut owner)
                .expect("mesh handled");
        assert!(resp.error.is_none(), "{kind} failed: {:?}", resp.error);
    }

    for bad_mesh in [
        json!({ "kind": "meshSurface", "args": { "mode": "bogus", "vertices": [[0,0,0],[1,0,0],[0,1,0]], "triangles": [[0,1,2]] } }),
        json!({ "kind": "meshSmooth", "args": { "vertices": [[0,0,0],[1,0,0],[0,1,0]], "triangles": [[0,1,2]], "iterations": 999 } }),
        json!({ "kind": "meshSmooth", "args": {} }),
    ] {
        let payload = serde_json::to_vec(&bad_mesh).expect("json");
        let resp =
            try_dispatch_runtime_surfacing(&wire_req(4, METHOD_FEATURES_ADD), &payload, &mut owner)
                .expect("mesh err");
        assert!(resp.error.is_some());
    }

    let patch = sample_planar_patch_json();
    for (kind, mode) in [
        ("deformSurface", "bend"),
        ("latticeFfd", "lattice"),
        ("bendDeform", "bend"),
        ("twistDeform", "twist"),
        ("taperDeform", "taper"),
        ("stretchDeform", "stretch"),
    ] {
        let payload = serde_json::to_vec(&json!({
            "kind": kind,
            "args": {
                "name": "DefOp",
                "mode": mode,
                "baseSurface": patch,
                "magnitude": 0.25,
                "axis": 0,
                "rangeMin": 0.0,
                "rangeMax": 1.0,
                "latticeCounts": [2, 2, 2]
            }
        }))
        .expect("json");
        let resp =
            try_dispatch_runtime_surfacing(&wire_req(5, METHOD_FEATURES_ADD), &payload, &mut owner)
                .expect("deform handled");
        assert!(resp.error.is_none(), "{kind} failed: {:?}", resp.error);
    }

    for bad_deform in [
        json!({ "kind": "deformSurface", "args": { "mode": "unknown", "baseSurface": patch, "magnitude": 0.1 } }),
        json!({ "kind": "bendDeform", "args": { "baseSurface": patch, "magnitude": 0.1, "axis": 5 } }),
        json!({ "kind": "twistDeform", "args": { "baseSurface": patch, "magnitude": 0.1, "rangeMin": 1.0, "rangeMax": 0.0 } }),
    ] {
        let payload = serde_json::to_vec(&bad_deform).expect("json");
        let resp =
            try_dispatch_runtime_surfacing(&wire_req(6, METHOD_FEATURES_ADD), &payload, &mut owner)
                .expect("deform err");
        assert!(resp.error.is_some());
    }

    owner.surfacing_result = Ok(None);
    let payload = serde_json::to_vec(&json!({
        "kind": "meshSmooth",
        "args": sample_mesh_args_json("smooth")
    }))
    .expect("json");
    assert!(
        try_dispatch_runtime_surfacing(&wire_req(7, METHOD_FEATURES_ADD), &payload, &mut owner)
            .is_none()
    );
    owner.surfacing_result = Err("owner failure".into());
    let err_resp =
        try_dispatch_runtime_surfacing(&wire_req(8, METHOD_FEATURES_ADD), &payload, &mut owner)
            .expect("owner err");
    assert_eq!(err_resp.error.as_deref(), Some("owner failure"));
}

#[test]
fn certified_sketch_drag_wire_dispatches_and_computes_point_line_circle_and_declines() {
    let mut owner = FakeSurfacingDragOwner::default();
    assert!(
        try_dispatch_certified_sketch_drag(&wire_req(1, "documents.list"), b"{}", &mut owner)
            .is_none()
    );

    let non_drag = serde_json::to_vec(&json!({
        "sketchIndex": 0,
        "op": "rotate",
        "entities": [1],
        "vector": [1.0, 0.0]
    }))
    .expect("json");
    assert!(
        try_dispatch_certified_sketch_drag(
            &wire_req(2, METHOD_SKETCH_TRANSFORM),
            &non_drag,
            &mut owner
        )
        .is_none()
    );

    let bad_vec = serde_json::to_vec(&json!({
        "sketchIndex": 0,
        "op": "drag",
        "entities": [1],
        "vector": [1.0]
    }))
    .expect("json");
    let bad_resp = try_dispatch_certified_sketch_drag(
        &wire_req(3, METHOD_SKETCH_TRANSFORM),
        &bad_vec,
        &mut owner,
    )
    .expect("bad vec");
    assert!(bad_resp.error.expect("err").contains("expected [dx, dy]"));

    for (op, expected_commit) in [("dragPreview", false), ("drag", true)] {
        let payload = serde_json::to_vec(&json!({
            "sketchIndex": 0,
            "op": op,
            "entities": [1],
            "vector": [2.0, -1.0]
        }))
        .expect("json");
        let resp = try_dispatch_certified_sketch_drag(
            &wire_req(4, METHOD_SKETCH_TRANSFORM),
            &payload,
            &mut owner,
        )
        .expect("drag handled");
        assert!(resp.error.is_none());
        assert_eq!(owner.last_drag_commit, Some(expected_commit));
    }

    owner.drag_result = Ok(None);
    let ok_payload = serde_json::to_vec(&json!({
        "sketchIndex": 0,
        "op": "drag",
        "entities": [1],
        "vector": [1.0, 0.0]
    }))
    .expect("json");
    assert!(
        try_dispatch_certified_sketch_drag(
            &wire_req(5, METHOD_SKETCH_TRANSFORM),
            &ok_payload,
            &mut owner
        )
        .is_none()
    );
    owner.drag_result = Err("declined".into());
    let decl = try_dispatch_certified_sketch_drag(
        &wire_req(6, METHOD_SKETCH_TRANSFORM),
        &ok_payload,
        &mut owner,
    )
    .expect("declined");
    assert_eq!(decl.error.as_deref(), Some("declined"));

    let mut snap = DocumentSnapshot::from_part_eval_snapshot(&PartEvalSnapshot::default());
    assert!(compute_certified_sketch_drag(&snap, 0, &[], [1.0, 0.0]).is_err());
    assert!(compute_certified_sketch_drag(&snap, 0, &[1], [1.0, 0.0]).is_err());

    let mut geom = Sketch2D::default();
    geom.add_point(SketchEntityId(1), [0.0, 0.0]).expect("p1");
    geom.add_point(SketchEntityId(2), [4.0, 0.0]).expect("p2");
    geom.add_point(SketchEntityId(3), [10.0, 5.0]).expect("p3");
    geom.add_line(SketchEntityId(10), [SketchEntityId(1), SketchEntityId(2)])
        .expect("line");
    geom.add_circle(SketchEntityId(11), SketchEntityId(3), 2.0)
        .expect("circle");
    snap.sketches
        .add(DocumentSketchId(1), "Sketch1", SketchPlane::xy(), geom)
        .expect("add sketch");

    let (sid, moved_pt, changed_pt) =
        compute_certified_sketch_drag(&snap, 0, &[1], [1.0, 0.5]).expect("point drag");
    assert_eq!(sid, DocumentSketchId(1));
    assert!(changed_pt);
    assert!(moved_pt.point(SketchEntityId(1)).expect("p1").position[0] > 0.0);

    let (_, _, changed_line) =
        compute_certified_sketch_drag(&snap, -1, &[10], [0.5, 0.0]).expect("line drag");
    assert!(changed_line);

    let (_, _, changed_circle) =
        compute_certified_sketch_drag(&snap, 0, &[11], [0.0, 0.5]).expect("circle drag");
    assert!(changed_circle);

    assert!(compute_certified_sketch_drag(&snap, 0, &[999], [1.0, 0.0]).is_err());

    let mut grounded = snap
        .sketches
        .get(DocumentSketchId(1))
        .expect("sk")
        .geometry()
        .clone();
    grounded
        .add_constraint(
            SketchConstraintId(1),
            PlanarConstraint::Ground {
                points: vec![SketchPoint2D {
                    id: SketchEntityId(1),
                    position: [0.0, 0.0],
                }],
            },
        )
        .expect("ground");
    snap.sketches
        .replace_geometry(DocumentSketchId(1), grounded)
        .expect("replace");
    let (_, stuck, changed_grounded) =
        compute_certified_sketch_drag(&snap, 0, &[1], [2.0, 0.0]).expect("grounded drag");
    assert!(!changed_grounded);
    assert_eq!(
        stuck.point(SketchEntityId(1)).expect("p1").position,
        [0.0, 0.0]
    );
}
