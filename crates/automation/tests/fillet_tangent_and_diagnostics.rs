// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for fillet tangent-chain propagation and readable blend diagnostics (#4234).
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs,
        CreateWorkPlaneArgs,
    },
};
use oblikovati_automation::{CertifiedFilletAccess, FileHost, PartReplayService, PartUpdateAccess};
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_persistence::file_access::MemoryDocumentFiles;
use serde_json::json;

#[path = "draft/harness.rs"]
mod harness;
use harness::{
    SilentObserver, TestExtrudeAccess, TestFiles, TestGuids, current_volume_and_normals,
    part_workspace_mm,
};

fn fillet_backend(replay: &PartReplayService) -> CertifiedFilletAccess {
    let policy = <PartReplayService as PartUpdateAccess<
        SilentObserver,
        SilentObserver,
        MemoryDocumentFiles,
    >>::resolution_policy(replay)
    .expect("policy");
    CertifiedFilletAccess::new(policy).expect("fillet access")
}

fn build_block_with_3mm_tangent_chain_boss(
    files: &mut TestFiles,
    guids: &mut TestGuids,
    replay: &mut PartReplayService,
    extrude: &TestExtrudeAccess,
) {
    let client = Client::new(
        FileHost::new(files, guids, "test")
            .with_extrusion(extrude)
            .with_part_update(replay),
    );
    let sk1 = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("base sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk1.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![120.0, 100.0])]),
            ..Default::default()
        })
        .expect("base rect");
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk1.sketch_index,
                "distance": "30 mm",
                "operation": "new"
            }))),
        })
        .expect("extrude base");

    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, 30.0]),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, 1.0, 0.0]),
            ..Default::default()
        })
        .expect("boss plane");
    let sk2 = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .expect("boss sketch");
    let si = sk2.sketch_index;
    let mut nodes: Vec<([f64; 2], Vec<u64>)> = Vec::new();
    let mut keep = |pid: u64, xy: [f64; 2]| {
        if let Some((_, ids)) = nodes
            .iter_mut()
            .find(|(pos, _)| (pos[0] - xy[0]).abs() < 1e-5 && (pos[1] - xy[1]).abs() < 1e-5)
        {
            ids.push(pid);
        } else {
            nodes.push((xy, vec![pid]));
        }
    };
    for (p, q) in [([40.0, 30.0], [43.0, 30.0]), ([43.0, 70.0], [40.0, 70.0])] {
        let r = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: si,
                kind: "line".into(),
                points: Some(vec![Some(p.to_vec()), Some(q.to_vec())]),
                ..Default::default()
            })
            .expect("boss line");
        let ids = r.point_i_ds.expect("line points");
        keep(ids[0], p);
        keep(ids[1], q);
    }
    for (c, p, q) in [
        ([43.0, 50.0], [43.0, 30.0], [43.0, 70.0]),
        ([40.0, 50.0], [40.0, 70.0], [40.0, 30.0]),
    ] {
        let r = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: si,
                kind: "arc".into(),
                variant: "centerStartEnd".into(),
                points: Some(vec![Some(c.to_vec()), Some(p.to_vec()), Some(q.to_vec())]),
                ccw: true,
                ..Default::default()
            })
            .expect("boss arc");
        let ids = r.point_i_ds.expect("arc points");
        keep(ids[1], p);
        keep(ids[2], q);
    }
    for (_, ids) in nodes {
        for &other in &ids[1..] {
            client
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: si,
                    kind: "coincident".into(),
                    entities: Some(vec![ids[0], other]),
                    ..Default::default()
                })
                .expect("coincident");
        }
    }
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": si,
                "distance": "30 mm",
                "operation": "join"
            }))),
        })
        .expect("extrude boss");
}

#[test]
fn fillet_propagates_short_edge_tangent_chain_and_honors_flag() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    build_block_with_3mm_tangent_chain_boss(&mut files, &mut guids, &mut replay, &extrude);
    let fillet = fillet_backend(&replay);
    let (vol_before, _) = current_volume_and_normals(&mut files, doc, &mut replay);

    // Default tangentPropagation=true expands the 3 mm edge to all 4 G1-tangent edges and
    // builds a 10 mm radius fillet (> 3x the single edge length).
    let reply = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_fillet(&fillet)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "fillet".into(),
        args: JsonValue(Some(json!({
            "radius": "10 mm",
            "edgesGeom": [{
                "midpoint": [41.5, 30.0, 30.0],
                "direction": [1.0, 0.0, 0.0]
            }]
        }))),
    })
    .expect("10 mm fillet on 3 mm tangent-chain edge must succeed");
    assert_eq!(reply.0.expect("reply")["healthy"], true);
    let (vol_after, _) = current_volume_and_normals(&mut files, doc, &mut replay);
    assert!(
        vol_after > vol_before + 2.0,
        "expected concave fillet material addition"
    );

    let recorded_edges = {
        let session = files.workspace().session(doc).unwrap();
        let last = session.snapshot().work_geometry.features().last().unwrap();
        match last.definition() {
            PartFeatureDefinition::Fillet(def) => def.edges().len(),
            other => panic!("expected Fillet definition, got {other:?}"),
        }
    };
    assert_eq!(
        recorded_edges, 4,
        "default tangentPropagation must expand 3 mm edge to 4-edge chain"
    );

    // Fresh workspace with explicit tangentPropagation: false -> only 1 edge recorded.
    let (mut files2, doc2, mut guids2, mut replay2, extrude2) = part_workspace_mm();
    build_block_with_3mm_tangent_chain_boss(&mut files2, &mut guids2, &mut replay2, &extrude2);
    let fillet2 = fillet_backend(&replay2);
    Client::new(
        FileHost::new(&mut files2, &mut guids2, "test")
            .with_extrusion(&extrude2)
            .with_fillet(&fillet2)
            .with_part_update(&mut replay2),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "fillet".into(),
        args: JsonValue(Some(json!({
            "radius": "10 mm",
            "tangentPropagation": false,
            "edgesGeom": [{
                "midpoint": [41.5, 30.0, 30.0],
                "direction": [1.0, 0.0, 0.0]
            }]
        }))),
    })
    .expect("explicit tangentPropagation: false must succeed");
    let recorded_no_prop = {
        let session = files2.workspace().session(doc2).unwrap();
        let last = session.snapshot().work_geometry.features().last().unwrap();
        match last.definition() {
            PartFeatureDefinition::Fillet(def) => def.edges().len(),
            other => panic!("expected Fillet definition, got {other:?}"),
        }
    };
    assert_eq!(
        recorded_no_prop, 1,
        "tangentPropagation=false must keep only the selected edge"
    );
}

#[test]
fn fillet_and_chamfer_failures_report_readable_limiting_edges_without_raw_bytes() {
    let (mut files, doc, mut guids, mut replay, extrude) = part_workspace_mm();
    harness::add_extruded_block_40x20x30_mm(&mut files, &mut guids, &mut replay, &extrude);
    let fillet = fillet_backend(&replay);

    let ferr = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_fillet(&fillet)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "fillet".into(),
        args: JsonValue(Some(json!({
            "radius": "500 mm",
            "edgesGeom": [{
                "midpoint": [20.0, 0.0, 30.0],
                "direction": [1.0, 0.0, 0.0]
            }]
        }))),
    })
    .expect_err("500 mm fillet on 40x20x30 mm block must fail")
    .to_string();
    assert!(
        ferr.contains("edge#"),
        "fillet error must name edge#N: {ferr}"
    );
    assert!(
        ferr.contains("mm"),
        "fillet error must report mm coordinates: {ferr}"
    );
    assert!(
        !ferr.contains("[79,"),
        "fillet error must not dump raw byte arrays: {ferr}"
    );

    let cerr = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_fillet(&fillet)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "chamfer".into(),
        args: JsonValue(Some(json!({
            "distance": "500 mm",
            "edgesGeom": [{
                "midpoint": [20.0, 0.0, 30.0],
                "direction": [1.0, 0.0, 0.0]
            }]
        }))),
    })
    .expect_err("500 mm chamfer on 40x20x30 mm block must fail")
    .to_string();
    assert!(
        cerr.contains("edge#"),
        "chamfer error must name edge#N: {cerr}"
    );
    assert!(
        cerr.contains("mm"),
        "chamfer error must report mm coordinates: {cerr}"
    );
    assert!(
        !cerr.contains("[79,"),
        "chamfer error must not dump raw byte arrays: {cerr}"
    );

    // Non-boolean tangentPropagation is rejected cleanly.
    let type_err = Client::new(
        FileHost::new(&mut files, &mut guids, "test")
            .with_extrusion(&extrude)
            .with_fillet(&fillet)
            .with_part_update(&mut replay),
    )
    .features()
    .add(&AddFeatureArgs {
        kind: "fillet".into(),
        args: JsonValue(Some(json!({
            "radius": "2 mm",
            "tangentPropagation": "yes",
            "edgesGeom": [{
                "midpoint": [20.0, 0.0, 30.0],
                "direction": [1.0, 0.0, 0.0]
            }]
        }))),
    })
    .expect_err("non-boolean tangentPropagation must be rejected")
    .to_string();
    assert!(type_err.contains("tangentPropagation"), "{type_err}");
    let _ = doc;
}
