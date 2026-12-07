// SPDX-License-Identifier: GPL-2.0-only
//! Wave 4A end-to-end integration tests for `Oblikovati.API v0.169.0`:
//! - Enriched `BodyInfo` (`featureId`, `featureName`, `kind`, `faceKeys`, `edgeKeys`, `collectionId`)
//! - `collections.*` (all 6 methods) & `partDesignViews.setCollectionVisibility`
//! - `symmetry.get`, `symmetry.set`, `symmetry.realize` (associative Mirror + Stitch)
//! - `inspect.setDiagnosticShading` & `inspect.deviationMap`
//! - `freeform.getCage` & `freeform.convertToNurbs`
//! - Typed `oblikovati_api::client::Client` round-trip for Wave 2A + Wave 4A wire structs.

use super::{SilentObserver, TestGuids, approx, part_with_4x2x3_cm_block, wire_call};
use oblikovati_api::{
    client::Client,
    json::{EmptyObject, JsonValue},
    types::{Color, DOCUMENT_PART},
    wire::*,
};
use oblikovati_automation::{FileHost, PartReplayService, prepare_freeform_box};
use oblikovati_martensite::{PrismResolution, PrismResolutionPolicy, TransientBrepRegistry};
use oblikovati_model::{feature::freeform::FreeformBoxSpec, surfacing::NurbsCurve3D};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::files::FileWorkspace;
use serde_json::json;
use std::path::Path;

fn fresh_part() -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    u64,
    TestGuids,
    PartReplayService,
    TransientBrepRegistry,
) {
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut guids = TestGuids(4200);
    let contents = format!("schemaVersion: 2\ndocumentType: {}\n", DOCUMENT_PART.0);
    let package = DocumentPackage::decode(contents.as_bytes()).unwrap();
    let doc_id = files
        .create(
            Path::new("/fixtures/w4a.obk"),
            package,
            SilentObserver,
            "test",
            &mut guids,
        )
        .unwrap()
        .session_id;
    let policy = PrismResolutionPolicy::ModelRelative {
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
    };
    (
        files,
        doc_id,
        guids,
        PartReplayService::with_policy(policy).unwrap(),
        TransientBrepRegistry::new(),
    )
}

fn add_planar_skin(
    host: &FileHost<'_, SilentObserver, SilentObserver, MemoryDocumentFiles>,
    name: &str,
    x0: f64,
    x1: f64,
    z: f64,
) -> serde_json::Value {
    let c0 = NurbsCurve3D::line([x0, 0.0, z], [x1, 0.0, z]);
    let c1 = NurbsCurve3D::line([x0, 4.0, z], [x1, 4.0, z]);
    let raw = serde_json::to_string(&json!({ "name": name, "sections": [c0, c1] })).unwrap();
    wire_call(
        host,
        METHOD_FEATURES_ADD,
        &AddFeatureArgs {
            kind: "skin".into(),
            args: JsonValue::parse(&raw).unwrap(),
        },
    )
    .unwrap()
}

#[test]
fn w4a_collections_and_part_design_view_visibility_round_trip() {
    let (mut files, _doc, mut guids, mut replay, mut brep) = fresh_part();
    let host = FileHost::new(&mut files, &mut guids, "w4a")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    add_planar_skin(&host, "SkinA", 0.0, 4.0, 0.0);
    add_planar_skin(&host, "SkinB", 0.0, 4.0, 2.0);

    let client = Client::new(host);
    let listed = client.body().list(&EmptyObject {}).expect("body.list");
    let bodies = listed.bodies.expect("bodies");
    assert_eq!(bodies.len(), 2);
    assert_eq!(bodies[0].kind, "surface");
    assert_eq!(bodies[0].feature_name, "SkinA");
    assert!(bodies[0].feature_id > 0);
    assert!(
        !bodies[0]
            .face_keys
            .as_deref()
            .unwrap_or_default()
            .is_empty()
    );
    assert!(
        !bodies[0]
            .edge_keys
            .as_deref()
            .unwrap_or_default()
            .is_empty()
    );
    let key_a = bodies[0].key.clone();
    let key_b = bodies[1].key.clone();

    let created = client
        .collections()
        .create(&CollectionsCreateArgs {
            name: "Primary Surfaces".into(),
            visible: Some(Box::new(true)),
            color: Some(Box::new(Color {
                r: 30,
                g: 144,
                b: 255,
                opacity: 1.0,
                source: Default::default(),
            })),
            reference_lock: false,
            body_keys: Some(vec![key_a.clone()]),
        })
        .expect("collections.create");
    let cid = created.collection.id.clone();
    assert_eq!(cid, "c1");
    assert_eq!(created.collection.body_keys, Some(vec![key_a.clone()]));

    let bodies_after = client
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap();
    assert_eq!(bodies_after[0].collection_id, cid);
    assert_eq!(bodies_after[1].collection_id, "");

    let added = client
        .collections()
        .assign_bodies(&CollectionsAssignBodiesArgs {
            id: cid.clone(),
            body_keys: Some(vec![key_b.clone()]),
            mode: "add".into(),
        })
        .expect("collections.assignBodies add");
    assert_eq!(added.collection.body_keys.as_ref().map(Vec::len), Some(2));

    let removed = client
        .collections()
        .assign_bodies(&CollectionsAssignBodiesArgs {
            id: cid.clone(),
            body_keys: Some(vec![key_b]),
            mode: "remove".into(),
        })
        .expect("collections.assignBodies remove");
    assert_eq!(removed.collection.body_keys, Some(vec![key_a]));

    let renamed = client
        .collections()
        .rename(&CollectionsRenameArgs {
            id: cid.clone(),
            name: "ClassA".into(),
        })
        .expect("collections.rename");
    assert_eq!(renamed.collection.name, "ClassA");

    let locked = client
        .collections()
        .set_properties(&CollectionsSetPropertiesArgs {
            id: cid.clone(),
            visible: None,
            color: None,
            reference_lock: Some(Box::new(true)),
        })
        .expect("collections.setProperties");
    assert!(locked.collection.reference_lock);
    assert!(locked.collection.visible);

    let views = client
        .part_design_views()
        .list(&EmptyObject {})
        .expect("views.list");
    let active_id = views.views.unwrap()[0].id;
    let hidden_view = client
        .part_design_views()
        .set_collection_visibility(&SetPartDesignViewCollectionVisibilityArgs {
            id: active_id,
            collection_i_ds: Some(vec![cid.clone()]),
            visible: false,
        })
        .expect("partDesignViews.setCollectionVisibility hide");
    assert_eq!(
        hidden_view.view.hidden_collection_i_ds,
        Some(vec![cid.clone()])
    );
    let cols_now = client
        .collections()
        .list(&EmptyObject {})
        .expect("collections.list")
        .collections
        .unwrap();
    assert!(!cols_now[0].visible);

    let err = client
        .part_design_views()
        .set_collection_visibility(&SetPartDesignViewCollectionVisibilityArgs {
            id: active_id,
            collection_i_ds: Some(vec!["unknown-cid".into()]),
            visible: true,
        })
        .unwrap_err();
    assert!(err.0.contains("collection"), "unexpected error: {err}");

    let deleted = client
        .collections()
        .delete(&CollectionsDeleteArgs { id: cid })
        .expect("collections.delete");
    assert!(deleted.deleted);
    assert_eq!(
        client
            .body()
            .list(&EmptyObject {})
            .unwrap()
            .bodies
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn w4a_symmetry_state_and_realize_mirror_and_stitch() {
    let (mut files, _doc, mut guids, mut replay, mut brep) = fresh_part();
    let host = FileHost::new(&mut files, &mut guids, "w4a")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    add_planar_skin(&host, "HalfHood", 0.0, 4.0, 0.0);
    let client = Client::new(host);
    let initial = client
        .symmetry()
        .get(&SymmetryGetArgs::default())
        .expect("symmetry.get");
    assert!(!initial.enabled);
    assert_eq!(initial.work_plane_ref, "origin/plane/xz");

    let bodies = client
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap();
    let half_key = bodies[0].key.clone();

    let state = client
        .symmetry()
        .set(&SymmetrySetArgs {
            enabled: true,
            work_plane_ref: "origin/plane/yz".into(),
            target_body_keys: Some(vec![half_key.clone()]),
            collection_id: String::new(),
            centerline_continuity: "g2".into(),
            show_zebra: true,
        })
        .expect("symmetry.set");
    assert!(state.enabled);
    assert_eq!(state.work_plane_ref, "origin/plane/yz");
    assert_eq!(state.centerline_continuity, "g2");
    assert!(state.show_zebra);

    let readback = client
        .symmetry()
        .get(&SymmetryGetArgs::default())
        .expect("symmetry.get");
    assert_eq!(readback.work_plane_ref, "origin/plane/yz");
    assert_eq!(readback.target_body_keys, Some(vec![half_key]));

    let realized = client
        .symmetry()
        .realize(&SymmetryRealizeArgs {
            stitch: true,
            stitch_tolerance: "0.05 mm".into(),
            name: "HoodSymmetry".into(),
            ..Default::default()
        })
        .expect("symmetry.realize");
    assert_eq!(realized.mirror_feature.feature_info.name, "HoodSymmetry");
    assert!(realized.stitch_feature.is_some());
    assert!(!realized.outputs.body_key.is_empty());

    let deps = client
        .features()
        .dependencies(&FeatureDependenciesArgs {
            document: 0,
            id: realized.mirror_feature.feature_info.id,
        })
        .expect("features.dependencies on realized mirror");
    assert_eq!(deps.id, realized.mirror_feature.feature_info.id);
}

#[test]
fn w4a_inspect_diagnostic_shading_and_deviation_map() {
    let (mut files, _doc, mut guids, mut replay, mut brep) = fresh_part();
    let host = FileHost::new(&mut files, &mut guids, "w4a")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);

    add_planar_skin(&host, "BasePlane", 0.0, 4.0, 0.0);
    add_planar_skin(&host, "OffsetPlane", 0.0, 4.0, 2.0);
    let client = Client::new(host);

    let zebra = client
        .inspect()
        .set_diagnostic_shading(&DiagnosticShadingArgs {
            mode: "zebra".into(),
            stripe_count: 12,
            stripe_direction: Some(vec![0.0, 0.0, 1.0]),
            ..Default::default()
        })
        .expect("inspect.setDiagnosticShading zebra");
    assert_eq!(zebra.mode, "zebra");
    assert!(zebra.active);

    let off = client
        .inspect()
        .set_diagnostic_shading(&DiagnosticShadingArgs {
            mode: "off".into(),
            ..Default::default()
        })
        .expect("inspect.setDiagnosticShading off");
    assert!(!off.active);

    assert!(
        client
            .inspect()
            .set_diagnostic_shading(&DiagnosticShadingArgs {
                mode: "notAMode".into(),
                ..Default::default()
            })
            .is_err()
    );

    let bodies = client
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap();
    let dev = client
        .inspect()
        .deviation_map(&DeviationMapArgs {
            source_body_key: bodies[0].key.clone(),
            target_body_key: bodies[1].key.clone(),
            sample_density: 5,
            show_overlay: true,
            ..Default::default()
        })
        .expect("inspect.deviationMap");
    assert_eq!(dev.unit, "cm");
    assert_eq!(dev.sample_count, 25);
    approx(dev.max_deviation, 2.0, 1e-4);
    approx(dev.mean_deviation, 2.0, 1e-4);
    approx(dev.rms_deviation, 2.0, 1e-4);
    assert_eq!(dev.samples.as_ref().map(Vec::len), Some(25));
}

#[path = "unified_w4a_api_extra.rs"]
mod extra;
