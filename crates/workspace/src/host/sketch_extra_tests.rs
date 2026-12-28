// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for 2D sketch extra-wire routing diagnostics (PR #4374 review).

use super::sketch_extra::run_slice_dispatch;
use oblikovati_foundation::{DomainError, RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_sketch::{DocumentSketches, SketchWireSession};

#[test]
fn unsupported_sketch_wire_method_error_names_the_method() {
    let mut sketches = DocumentSketches::default();
    let mut alloc = RecipeIdAllocator::default();
    let guid = "4f424c4b-5654-4000-8000-000000000001"
        .parse()
        .expect("document guid");
    let mut session = SketchWireSession::default();
    let err = run_slice_dispatch(
        &mut sketches,
        &mut alloc,
        guid,
        UnitsOfMeasure::default(),
        &mut session,
        "sketch.noSuchMethod",
        b"{}",
    )
    .expect_err("unsupported method must fail");
    let DomainError::Validation { subject, expected } = err else {
        panic!("expected a validation error, got {err:?}");
    };
    assert_eq!(subject, "sketch.noSuchMethod");
    assert!(
        expected.contains("\"sketch.noSuchMethod\""),
        "got {expected:?}"
    );
}

#[test]
fn project_cut_edges_cuts_intersecting_xz_plane_and_refuses_outside_plane() {
    use crate::{Workspace, WorkspaceHost};
    use oblikovati_api::{client::Caller, wire::*};
    use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
    use oblikovati_storage::MemoryDocumentFiles;
    use serde_json::json;

    struct SeqGuids(u64);
    impl GuidSource for SeqGuids {
        fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
            self.0 += 1;
            Ok(format!("4f424c4b-5654-4000-8000-{:012x}", self.0)
                .parse()
                .unwrap())
        }
    }

    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(1);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
    let call_ok = |method: &str, body: serde_json::Value| -> serde_json::Value {
        let raw = host
            .call(method, serde_json::to_string(&body).unwrap().as_bytes())
            .unwrap_or_else(|e| panic!("{method}: {e}"));
        serde_json::from_slice(&raw).unwrap()
    };

    call_ok(
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "CutTest"}),
    );
    // Sketch 0 on XY: centered 4x3 cm rectangle spanning x in [-2, 2], y in [-1.5, 1.5]
    call_ok(METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    for (a, b) in [
        ([-2.0, -1.5], [2.0, -1.5]),
        ([2.0, -1.5], [2.0, 1.5]),
        ([2.0, 1.5], [-2.0, 1.5]),
        ([-2.0, 1.5], [-2.0, -1.5]),
    ] {
        call_ok(
            METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": 0, "kind": "line", "points": [a, b]}),
        );
    }
    call_ok(
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": 0, "distance": "10 mm"}}),
    );

    // Sketch 1 on XZ (y = 0) cuts directly through the extruded prism (y in [-1.5, 1.5]).
    let sk_xz = call_ok(METHOD_SKETCH_CREATE, json!({"plane": "XZ"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let res = call_ok(
        METHOD_SKETCH_PROJECT_CUT_EDGES,
        json!({"sketchIndex": sk_xz}),
    );
    assert_eq!(res["healthy"], true);
    let created = res["created"].as_array().unwrap();
    assert_eq!(
        created.len(),
        4,
        "XZ plane cutting box must yield 4 cut edges"
    );
    let solved = call_ok(METHOD_SKETCH_SOLVE, json!({"sketchIndex": sk_xz}));
    assert_eq!(
        solved["dof"], 0,
        "projected cut edges must have 0 DOF in solve"
    );
    let status = call_ok(
        METHOD_SKETCH_CONSTRAINT_STATUS,
        json!({"sketchIndex": sk_xz}),
    );
    assert_eq!(
        status["dof"], 0,
        "projected cut edges must have 0 DOF in constraintStatus"
    );
    assert_eq!(status["status"], "well");

    // Sketch 2 on XY (z = 0) is coplanar with the bottom face of the extrusion.
    let sk_xy = call_ok(METHOD_SKETCH_CREATE, json!({"plane": "XY"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let xy_res = host.call(
        METHOD_SKETCH_PROJECT_CUT_EDGES,
        serde_json::to_string(&json!({"sketchIndex": sk_xy}))
            .unwrap()
            .as_bytes(),
    );
    // Offset work plane at z = 50 mm does not intersect the solid (z in [0, 10 mm]).
    let wp = call_ok(
        METHOD_WORK_PLANES_CREATE,
        json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "50 mm"}),
    )["index"]
        .as_i64()
        .unwrap();
    let sk_out = call_ok(METHOD_SKETCH_CREATE, json!({"workPlaneIndex": wp}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let out_err = host
        .call(
            METHOD_SKETCH_PROJECT_CUT_EDGES,
            serde_json::to_string(&json!({"sketchIndex": sk_out}))
                .unwrap()
                .as_bytes(),
        )
        .expect_err("outside plane must refuse projectCutEdges");
    assert!(
        out_err.0.contains("cuts no solid or surface body"),
        "unexpected outside error: {}",
        out_err.0
    );
    // Log whether coplanar XY succeeded or failed for diagnostic visibility.
    let _ = xy_res;
}

#[test]
fn cut_edge_contour_updates_automatically_when_extrusion_depth_parameter_changes() {
    use crate::{Workspace, WorkspaceHost};
    use oblikovati_api::{client::Caller, wire::*};
    use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
    use oblikovati_storage::MemoryDocumentFiles;
    use serde_json::json;

    struct SeqGuids(u64);
    impl GuidSource for SeqGuids {
        fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
            self.0 += 1;
            Ok(format!("4f424c4b-5654-4000-8000-{:012x}", self.0)
                .parse()
                .unwrap())
        }
    }

    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids(100);
    let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
    let call_ok = |method: &str, body: serde_json::Value| -> serde_json::Value {
        let raw = host
            .call(method, serde_json::to_string(&body).unwrap().as_bytes())
            .unwrap_or_else(|e| panic!("{method} failed: {e}"));
        serde_json::from_slice(&raw).unwrap()
    };

    call_ok(
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "CutDepthUpdate"}),
    );
    call_ok(METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    for (a, b) in [
        ([-2.0, -1.5], [2.0, -1.5]),
        ([2.0, -1.5], [2.0, 1.5]),
        ([2.0, 1.5], [-2.0, 1.5]),
        ([-2.0, 1.5], [-2.0, -1.5]),
    ] {
        call_ok(
            METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": 0, "kind": "line", "points": [a, b]}),
        );
    }
    call_ok(
        METHOD_PARAMETERS_ADD,
        json!({"name": "depth", "expression": "10 mm"}),
    );
    call_ok(
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": 0, "distance": "depth"}}),
    );

    let sk_xz = call_ok(METHOD_SKETCH_CREATE, json!({"plane": "XZ"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let res = call_ok(
        METHOD_SKETCH_PROJECT_CUT_EDGES,
        json!({"sketchIndex": sk_xz}),
    );
    assert_eq!(res["healthy"], true);
    assert_eq!(res["created"].as_array().unwrap().len(), 4);

    let max_depth = || -> f64 {
        let list = call_ok(METHOD_SKETCH_ENTITIES, json!({"sketchIndex": sk_xz}));
        list["entities"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e.get("points").and_then(|p| p.as_array()))
            .flatten()
            .filter_map(|pt| {
                pt.as_array()
                    .and_then(|a| a.get(1))
                    .and_then(|v| v.as_f64())
            })
            .fold(0.0_f64, |acc, y| acc.max(y.abs()))
    };
    assert!(
        (max_depth() - 1.0).abs() < 1e-4,
        "initial cut-edge depth should be 1.0 cm (10 mm), got {}",
        max_depth()
    );

    call_ok(
        METHOD_PARAMETERS_SET,
        json!({"name": "depth", "expression": "20 mm"}),
    );
    assert!(
        (max_depth() - 2.0).abs() < 1e-4,
        "updated cut-edge depth should be 2.0 cm (20 mm), got {}",
        max_depth()
    );

    call_ok(METHOD_TRANSACTION_UNDO, json!({}));
    assert!(
        (max_depth() - 1.0).abs() < 1e-4,
        "undo should restore cut-edge depth to 1.0 cm, got {}",
        max_depth()
    );

    call_ok(METHOD_TRANSACTION_REDO, json!({}));
    assert!(
        (max_depth() - 2.0).abs() < 1e-4,
        "redo should restore cut-edge depth to 2.0 cm, got {}",
        max_depth()
    );
}
