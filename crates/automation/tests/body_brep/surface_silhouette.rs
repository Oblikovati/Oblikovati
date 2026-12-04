// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for `sketch.projectSilhouette` on curved `Surfacing` bodies
//! (cylinder & sphere) and Scenario 5 of `integration.feature` (#4261):
//! `Project a silhouette and a curve onto a new surface`.

use super::{SilentObserver, TestExtrudeAccess, TestGuids, wire_call};
use oblikovati_api::{json::JsonValue, wire::*};
use oblikovati_automation::{DocumentObserverFactory, FileHost, PartReplayService};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::surfacing::{
    NurbsCurve3D, primary_surfaces::primitive_cylinder, trim_extend::project_curve_onto_surface,
};
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use oblikovati_session::files::FileWorkspace;
use serde_json::json;

struct SilentFactory;
impl DocumentObserverFactory for SilentFactory {
    type Observer = SilentObserver;
    fn create(&mut self) -> Result<Self::Observer, String> {
        Ok(SilentObserver)
    }
}

fn test_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 1e-3,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-9,
    }
}

fn new_harness(
    seed: u64,
) -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    TestGuids,
    PrismResolutionPolicy,
    PartReplayService,
    TransientBrepRegistry,
    SilentFactory,
) {
    let policy = test_policy();
    (
        FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default()),
        TestGuids(seed),
        policy,
        PartReplayService::with_policy(policy).unwrap(),
        TransientBrepRegistry::new(),
        SilentFactory,
    )
}

#[test]
fn scenario5_project_silhouette_and_curve_onto_surfacing_cylinder() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(500);
    let extrude = TestExtrudeAccess(policy);

    let (doc_id, sketch_idx, created_ids) = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_update(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);

        let doc: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            &CreateDocumentArgs {
                type_: "part".into(),
                name: "scenario5-cylinder-silhouette".into(),
                ..Default::default()
            },
        )
        .expect("create part");

        // 1. Create a curved Surfacing cylinder body (radius 2.0, height 6.0 along Z).
        let cyl_args = json!({
            "primitive": "cylinder",
            "origin": [0.0, 0.0, 0.0],
            "axis": [0.0, 0.0, 1.0],
            "radius": 2.0,
            "height": 6.0,
        });
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "surfacePrimitive".into(),
                args: JsonValue::parse(&serde_json::to_string(&cyl_args).unwrap()).unwrap(),
            },
        )
        .expect("add Surfacing cylinder");

        // 2. Create a 2D sketch on the XZ plane (normal = +Y, perpendicular to cylinder axis).
        let sketch: CreateSketchResult = wire_call(
            &host,
            METHOD_SKETCH_CREATE,
            &CreateSketchArgs {
                plane: "XZ".into(),
                ..Default::default()
            },
        )
        .expect("create XZ sketch");

        // 3. Project the curved Surfacing cylinder's silhouette into the XZ sketch.
        let proj: ProjectGeometryResult = wire_call(
            &host,
            METHOD_SKETCH_PROJECT_SILHOUETTE,
            &ProjectSilhouetteArgs {
                sketch_index: sketch.sketch_index,
                face_ref: "face/0".into(),
                proximity_point: Some(vec![2.0, 0.0, 3.0]),
                include_boundary: false,
            },
        )
        .expect("sketch.projectSilhouette on Surfacing cylinder");

        assert!(proj.healthy, "silhouette projection must be healthy");
        let created = proj.created.unwrap_or_default();
        assert!(
            !created.is_empty(),
            "expected non-empty silhouette curves on XZ sketch"
        );
        (doc.id, sketch.sketch_index, created)
    };

    // 4. Verify every projected silhouette line point lies on the cylinder silhouette |x| ~= 2.0.
    let session = files.workspace().session(doc_id).expect("session");
    let sketch = &session.snapshot().sketches.sketches()[sketch_idx as usize];
    let geom = sketch.geometry();
    let mut checked_points = 0usize;
    for id in &created_ids {
        if let Ok(line) = geom.line(oblikovati_model::sketch::SketchEntityId(*id)) {
            for pid in line.endpoints {
                let pt = geom.point(pid).expect("endpoint exists");
                assert!(
                    (pt.position[0].abs() - 2.0).abs() < 0.08,
                    "expected cylinder silhouette |x| ~= 2.0, got {:?}",
                    pt.position
                );
                checked_points += 1;
            }
        }
    }
    assert!(
        checked_points >= 4,
        "expected at least 4 silhouette endpoints"
    );

    // 5. Project a sketch curve onto the curved Surfacing cylinder to obtain a verified Curve-on-Surface.
    let patch = primitive_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2.0, 6.0).unwrap();
    let p_a = patch.eval(0.35, 0.2);
    let p_b = patch.eval(0.45, 0.8);
    let sketch_curve_3d = NurbsCurve3D::line(
        [p_a[0] * 1.15, p_a[1] * 1.15, p_a[2]],
        [p_b[0] * 1.15, p_b[1] * 1.15, p_b[2]],
    );
    let cos = project_curve_onto_surface(&sketch_curve_3d, &patch, None)
        .expect("project curve onto Surfacing cylinder");
    assert!(
        cos.control_points.len() >= 4,
        "expected usable curve-on-surface control points"
    );
    assert!(
        cos.max_3d_residual < 1e-2,
        "COS residual {} too large",
        cos.max_3d_residual
    );
    for &[u, v] in &cos.control_points {
        let p = patch.eval(u, v);
        let radial = p[0].hypot(p[1]);
        assert!(
            (radial - 2.0).abs() < 1e-3,
            "COS point {p:?} must lie on cylinder radius 2.0"
        );
    }
}

#[test]
fn project_silhouette_on_surfacing_sphere_traces_equator_circle() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(510);
    let extrude = TestExtrudeAccess(policy);

    let (doc_id, sketch_idx, created_ids) = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_update(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);

        let doc: DocumentInfo = wire_call(
            &host,
            METHOD_DOCUMENTS_CREATE,
            &CreateDocumentArgs {
                type_: "part".into(),
                name: "scenario5-sphere-silhouette".into(),
                ..Default::default()
            },
        )
        .expect("create part");

        let sphere_args = json!({
            "primitive": "sphere",
            "center": [0.0, 0.0, 0.0],
            "radius": 3.0,
        });
        let _: serde_json::Value = wire_call(
            &host,
            METHOD_FEATURES_ADD,
            &AddFeatureArgs {
                kind: "surfacePrimitive".into(),
                args: JsonValue::parse(&serde_json::to_string(&sphere_args).unwrap()).unwrap(),
            },
        )
        .expect("add Surfacing sphere");

        let sketch: CreateSketchResult = wire_call(
            &host,
            METHOD_SKETCH_CREATE,
            &CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            },
        )
        .expect("create XY sketch");

        let proj: ProjectGeometryResult = wire_call(
            &host,
            METHOD_SKETCH_PROJECT_SILHOUETTE,
            &ProjectSilhouetteArgs {
                sketch_index: sketch.sketch_index,
                face_ref: String::new(),
                proximity_point: Some(vec![3.0, 0.0, 0.0]),
                include_boundary: false,
            },
        )
        .expect("sketch.projectSilhouette on Surfacing sphere");

        assert!(proj.healthy);
        let created = proj.created.unwrap_or_default();
        assert!(
            created.len() >= 8,
            "expected polygonal equator silhouette on sphere, got {} curves",
            created.len()
        );
        (doc.id, sketch.sketch_index, created)
    };

    let session = files.workspace().session(doc_id).expect("session");
    let sketch = &session.snapshot().sketches.sketches()[sketch_idx as usize];
    let geom = sketch.geometry();
    for id in &created_ids {
        if let Ok(line) = geom.line(oblikovati_model::sketch::SketchEntityId(*id)) {
            for pid in line.endpoints {
                let pt = geom.point(pid).expect("endpoint exists");
                let r = pt.position[0].hypot(pt.position[1]);
                assert!(
                    (r - 3.0).abs() < 0.15,
                    "expected sphere silhouette radius ~= 3.0, got {r} at {:?}",
                    pt.position
                );
            }
        }
    }
}
