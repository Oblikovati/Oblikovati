// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests proving `model.physicalProperties` and
//! `analysis.massProperties` aggregate every solid body (summed mass, mass-weighted centroid,
//! parallel-axis inertia about the combined centroid) and return zeros for a 0-body part (#4305).

use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

const TENSOR_KEYS: [[&str; 3]; 3] = [
    ["inertiaXxGmm2", "inertiaXyGmm2", "inertiaZxGmm2"],
    ["inertiaXyGmm2", "inertiaYyGmm2", "inertiaYzGmm2"],
    ["inertiaZxGmm2", "inertiaYzGmm2", "inertiaZzGmm2"],
];
const CENTROID_KEYS: [&str; 3] = ["centroidXMm", "centroidYMm", "centroidZMm"];

#[derive(Default)]
struct MassGuids(u64);

impl GuidSource for MassGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("56560000-0000-4000-8000-{:012x}", self.0)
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

fn num(v: &Value, key: &str) -> f64 {
    v[key]
        .as_f64()
        .unwrap_or_else(|| panic!("{key} missing in {v}"))
}

fn extrude_rectangle(host: &dyn Caller, side: &str, distance: &str, extra: Value) {
    let sketch = call(host, METHOD_SKETCH_CREATE, json!({ "plane": "xy" }));
    let sk = sketch["sketchIndex"].as_i64().expect("sketchIndex");
    let rect = json!({ "sketchIndex": sk, "width": side, "height": side });
    call(host, METHOD_SKETCH_RECTANGLE, rect);
    let mut args = json!({ "sketchIndex": sk, "distance": distance });
    args.as_object_mut()
        .expect("args object")
        .extend(extra.as_object().expect("extra object").clone());
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": "extrude", "args": args }),
    );
}

/// A 20 mm cube above XY plus a separate 10 mm cube below it (two solid bodies).
fn setup_two_body_part(host: &dyn Caller) {
    let doc = json!({ "type": "part", "name": "TwoBodies" });
    call(host, METHOD_DOCUMENTS_CREATE, doc);
    extrude_rectangle(host, "20 mm", "20 mm", json!({}));
    let second = json!({ "operation": "newBody", "direction": "negative" });
    extrude_rectangle(host, "10 mm", "10 mm", second);
}

fn body_props(host: &dyn Caller, index: i64) -> Value {
    call(
        host,
        METHOD_BODY_PHYSICAL_PROPS,
        json!({ "bodyIndex": index }),
    )
}

fn combined_centroid(bodies: &[Value]) -> [f64; 3] {
    let mass: f64 = bodies.iter().map(|b| num(b, "massG")).sum();
    CENTROID_KEYS.map(|k| {
        bodies
            .iter()
            .map(|b| num(b, k) * num(b, "massG"))
            .sum::<f64>()
            / mass
    })
}

/// `I = Σ (I_cm_i + m_i((d_i·d_i)E − d_i⊗d_i))`, with `d_i` from the combined centroid.
fn parallel_axis_tensor(bodies: &[Value], center: [f64; 3]) -> [[f64; 3]; 3] {
    let shifted: Vec<_> = bodies.iter().map(|b| shifted_tensor(b, center)).collect();
    std::array::from_fn(|i| std::array::from_fn(|j| shifted.iter().map(|t| t[i][j]).sum()))
}

fn shifted_tensor(body: &Value, center: [f64; 3]) -> [[f64; 3]; 3] {
    let d: [f64; 3] = std::array::from_fn(|i| num(body, CENTROID_KEYS[i]) - center[i]);
    let dd: f64 = d.iter().map(|v| v * v).sum();
    let m = num(body, "massG");
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            let delta = if i == j { dd } else { 0.0 };
            num(body, TENSOR_KEYS[i][j]) + m * (delta - d[i] * d[j])
        })
    })
}

fn assert_close(actual: f64, expected: f64, label: &str) {
    let tol = 1e-6 * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: got {actual}, expected {expected}"
    );
}

#[test]
fn mass_properties_aggregate_all_solid_bodies_with_parallel_axis_inertia() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = MassGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    setup_two_body_part(&host);
    assert_eq!(call(&host, METHOD_MODEL_TREE, json!({}))["bodies"], 2);
    let bodies = [body_props(&host, 0), body_props(&host, 1)];
    let mass = call(&host, METHOD_ANALYSIS_MASS_PROPERTIES, json!({}));
    let total_mass: f64 = bodies.iter().map(|b| num(b, "massG")).sum();
    assert_close(num(&mass, "volumeMm3"), 9000.0, "combined volume");
    assert_close(num(&mass, "massG"), total_mass, "combined mass");
    let center = combined_centroid(&bodies);
    for (key, expected) in CENTROID_KEYS.iter().zip(center) {
        assert_close(num(&mass, key), expected, key);
    }
    let tensor = parallel_axis_tensor(&bodies, center);
    for (i, row) in TENSOR_KEYS.iter().enumerate() {
        for (j, key) in row.iter().enumerate() {
            assert_close(num(&mass, key), tensor[i][j], key);
        }
    }
}

#[test]
fn model_physical_properties_sum_bodies_with_mass_weighted_centroid() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = MassGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    setup_two_body_part(&host);
    let bodies = [body_props(&host, 0), body_props(&host, 1)];
    let phys = call(&host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
    let total_mass: f64 = bodies.iter().map(|b| num(b, "massG")).sum();
    assert_close(num(&phys, "volume"), 9.0, "combined volume cm³");
    assert_close(num(&phys, "mass"), total_mass, "combined mass");
    let centroid = phys["centroid"].as_array().expect("centroid");
    for (axis, expected_mm) in combined_centroid(&bodies).into_iter().enumerate() {
        let got = centroid[axis].as_f64().expect("centroid component");
        assert_close(got, expected_mm / 10.0, "centroid cm");
    }
}

#[test]
fn mass_properties_of_part_without_solid_bodies_are_zero() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = MassGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.170.0");
    let doc = json!({ "type": "part", "name": "Empty" });
    call(&host, METHOD_DOCUMENTS_CREATE, doc);
    let mass = call(&host, METHOD_ANALYSIS_MASS_PROPERTIES, json!({}));
    for key in ["volumeMm3", "massG", "surfaceAreaMm2", "inertiaXxGmm2"] {
        assert_eq!(num(&mass, key), 0.0, "{key}");
    }
    assert!(CENTROID_KEYS.iter().all(|k| num(&mass, k) == 0.0));
    let phys = call(&host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
    assert_eq!(num(&phys, "mass"), 0.0);
    assert_eq!(num(&phys, "volume"), 0.0);
    assert_eq!(phys["centroid"], json!([0.0, 0.0, 0.0]));
}
