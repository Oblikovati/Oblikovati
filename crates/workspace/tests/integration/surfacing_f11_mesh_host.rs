// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4258` (F11: Canonical ASCII STL Mesh
//! placement `mesh` and Class-A NURBS surface fitting `fitSurface`).

use oblikovati_api::{
    client::Caller,
    wire::{
        featureargs::{self, FitSurface, Mesh},
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default)]
struct MeshGuids(u64);

impl GuidSource for MeshGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("44440000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

fn call_err(host: &dyn Caller, method: &str, payload: Value) -> String {
    let raw = serde_json::to_vec(&payload).expect("encode");
    host.call(method, &raw)
        .expect_err("expected error")
        .to_string()
}

fn add_dto<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn sample_grid_stl() -> String {
    let mut out = String::from("solid scan_grid\n");
    let pt = |ix: usize, iy: usize| -> [f64; 3] {
        let z = if (ix == 1 || ix == 2) && (iy == 1 || iy == 2) {
            0.35
        } else {
            0.0
        };
        [ix as f64, iy as f64, z]
    };
    for iy in 0..3 {
        for ix in 0..3 {
            let (a, b, c, d) = (
                pt(ix, iy),
                pt(ix + 1, iy),
                pt(ix + 1, iy + 1),
                pt(ix, iy + 1),
            );
            for tri in [[a, b, c], [a, c, d]] {
                out.push_str("  facet normal 0 0 1\n    outer loop\n");
                for v in tri {
                    out.push_str(&format!("      vertex {} {} {}\n", v[0], v[1], v[2]));
                }
                out.push_str("    endloop\n  endfacet\n");
            }
        }
    }
    out.push_str("endsolid scan_grid\n");
    out
}

#[test]
fn surfacing_f11_mesh_placement_and_fit_surface_roundtrip() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = MeshGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F11Mesh" }),
    );
    let stl = sample_grid_stl();

    let placed = add_dto(
        &host,
        &Mesh {
            path: stl.clone(),
            solid: false,
        },
    );
    assert!(placed["health"].as_str().unwrap_or_default().is_empty());

    let placed_solid = add_dto(
        &host,
        &Mesh {
            path: stl,
            solid: true,
        },
    );
    assert!(
        placed_solid["health"]
            .as_str()
            .unwrap_or_default()
            .is_empty()
    );

    let mesh_name = placed["name"].as_str().unwrap().to_owned();
    let fitted = add_dto(
        &host,
        &FitSurface {
            cloud: mesh_name,
            degree: 3,
            nu: 4,
            nv: 4,
        },
    );
    assert!(fitted["health"].as_str().unwrap_or_default().is_empty());
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        3
    );

    // Undo/redo & .opd persistence round-trip.
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    call(&host, METHOD_TRANSACTION_REDO, json!({}));
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let path = "f11-mesh.opd";
    call(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({ "newFullDocumentName": path }),
    );
    call(
        &host,
        METHOD_DOCUMENTS_OPEN,
        json!({ "fullDocumentName": path }),
    );
    assert_eq!(
        call(&host, METHOD_BODY_LIST, json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn surfacing_f11_declines_invalid_stl_path_and_bad_fit_degree() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = MeshGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F11Errors" }),
    );

    let bad_mesh = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_MESH,
            "args": Mesh { path: String::new(), solid: false }
        }),
    );
    assert!(bad_mesh.contains("path"), "{bad_mesh}");

    let bad_fit = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FIT_SURFACE,
            "args": FitSurface { cloud: "scan".into(), degree: 9, nu: 4, nv: 4 }
        }),
    );
    assert!(bad_fit.contains("1..=5"), "{bad_fit}");

    let unknown_cloud = call_err(
        &host,
        METHOD_FEATURES_ADD,
        json!({
            "kind": featureargs::KIND_FIT_SURFACE,
            "args": FitSurface { cloud: "missing_mesh".into(), degree: 3, nu: 4, nv: 4 }
        }),
    );
    assert!(unknown_cloud.contains("missing_mesh"), "{unknown_cloud}");

    let placed = add_dto(
        &host,
        &Mesh {
            path: sample_grid_stl(),
            solid: false,
        },
    );
    let mesh_id = placed["id"].as_u64().unwrap();
    let bad_solid = call_err(
        &host,
        METHOD_FEATURES_EDIT,
        json!({ "id": mesh_id, "scalars": [{ "index": 0, "value": "250" }] }),
    );
    assert!(bad_solid.contains("0..=1"), "{bad_solid}");

    let toggled = call(
        &host,
        METHOD_FEATURES_EDIT,
        json!({ "id": mesh_id, "args": { "solid": true } }),
    );
    assert_eq!(
        toggled["feature"]["scalars"][0]["value"].as_f64(),
        Some(1.0)
    );
}

fn dense_grid_stl() -> String {
    let mut out = String::from("solid dense6x6\n");
    for iy in 0..6 {
        for ix in 0..6 {
            let p = |x: usize, y: usize| [x as f64, y as f64, 0.1 * ((x + y) as f64).sin()];
            let (a, b, c, d) = (p(ix, iy), p(ix + 1, iy), p(ix + 1, iy + 1), p(ix, iy + 1));
            for tri in [[a, b, c], [a, c, d]] {
                out.push_str("  facet normal 0 0 1\n    outer loop\n");
                for v in tri {
                    out.push_str(&format!("      vertex {} {} {}\n", v[0], v[1], v[2]));
                }
                out.push_str("    endloop\n  endfacet\n");
            }
        }
    }
    out.push_str("endsolid dense6x6\n");
    out
}

#[test]
fn surfacing_f11_fit_surface_supports_degrees_4_and_5() {
    let (mut ws, mut guids) = (
        Workspace::new(MemoryDocumentFiles::default()),
        MeshGuids::default(),
    );
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F11Deg5" }),
    );
    let m = Mesh {
        path: dense_grid_stl(),
        solid: false,
    };
    let cloud = add_dto(&host, &m)["name"].as_str().unwrap().to_owned();
    let fit = FitSurface {
        cloud,
        degree: 4,
        nu: 6,
        nv: 6,
    };
    let fid = add_dto(&host, &fit)["id"].as_u64().unwrap();
    let edit = json!({ "id": fid, "scalars": [{ "index": 0, "value": "5" }] });
    let res = call(&host, METHOD_FEATURES_EDIT, edit);
    assert_eq!(res["feature"]["scalars"][0]["value"].as_f64(), Some(5.0));
}
