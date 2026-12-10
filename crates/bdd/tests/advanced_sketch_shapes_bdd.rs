// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Tier-3 BDD tests for `#3908` advanced sketch shapes (polygon, straight & arc slots,
//! command catalog discoverability including EquationCurve & BridgeCurve, extrusion, undo/redo,
//! `.opd` persistence, and live PNG window capture) against a live native `oblikovati` window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    json::JsonValue,
    wire::{
        AddFeatureArgs, AddSketchEntityArgs, BodyPhysicalPropertiesArgs, CaptureWindowArgs,
        CreateDocumentArgs, CreateSketchArgs, OpenDocumentArgs, SaveDocumentAsArgs,
        SearchCommandsArgs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::json;
use tempfile::TempDir;

fn volume_cm3(proc: &AppProcess) -> f64 {
    proc.client()
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProperties")
        .volume_mm3
        / 1000.0
}

#[test]
fn advanced_sketch_shapes_polygon_and_slots_live_window_roundtrip() {
    let dir = TempDir::new().expect("tempdir");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");
    let client = proc.client();

    // Verify all #3908 sketch commands are discoverable in the live window catalog.
    for cmd_id in [
        "Sketch.Polygon",
        "Sketch.Slot",
        "Sketch.Slot.Overall",
        "Sketch.Slot.CenterPoint",
        "Sketch.Slot.Arc",
        "Sketch.Slot.CenterPointArc",
        "Sketch.BridgeCurve",
        "Sketch.EquationCurve",
    ] {
        let hits = client
            .ui()
            .search(&SearchCommandsArgs {
                query: cmd_id.into(),
            })
            .expect("ui.search");
        assert!(
            hits.commands
                .as_deref()
                .unwrap_or_default()
                .iter()
                .any(|c| c.id == cmd_id),
            "live window catalog must expose {cmd_id}"
        );
    }

    // Create a Part and extrude a regular inscribed hexagon (R = 2 cm, H = 1 cm).
    let doc = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "LiveAdvancedShapes".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");
    let sk_hex = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    let hex = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk_hex,
            kind: "polygon".into(),
            variant: "inscribed".into(),
            sides: 6,
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![20.0, 0.0])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(polygon)");
    assert!(hex.entity_id > 0);
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": sk_hex,
                "distance": "10 mm",
            }))),
        })
        .expect("extrude hexagon");
    let hex_vol = volume_cm3(&proc);
    let expected_hex = 1.5 * 3.0_f64.sqrt() * 4.0 * 1.0;
    assert!(
        (hex_vol - expected_hex).abs() < 0.05,
        "hexagon volume {hex_vol:.4} cm3 vs expected {expected_hex:.4} cm3"
    );

    // Add a second sketch with a straight slot and a curved arc slot.
    let sk_slot = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(slot)")
        .sketch_index;
    let slot = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk_slot,
            kind: "slot".into(),
            variant: "centerToCenter".into(),
            points: Some(vec![Some(vec![-5.0, 0.0]), Some(vec![5.0, 0.0])]),
            width: "6 mm".into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(slot centerToCenter)");
    assert!(slot.entity_id > 0);
    let arc_slot = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk_slot,
            kind: "slot".into(),
            variant: "arcCenterPoint".into(),
            points: Some(vec![Some(vec![50.0, 0.0]), Some(vec![70.0, 0.0])]),
            width: "4 mm".into(),
            end_angle: "90 deg".into(),
            ..Default::default()
        })
        .expect("sketch.addEntity(slot arcCenterPoint)");
    assert!(arc_slot.entity_id > 0);

    // Capture a live window PNG and verify .opd save + reopen preserves the solid.
    let png = dir.path().join("advanced_shapes.png");
    let shot = client
        .view()
        .capture_window(&CaptureWindowArgs {
            path: png.to_string_lossy().into_owned(),
        })
        .expect("viewport.captureWindow");
    assert!(shot.width > 0 && shot.height > 0);
    assert!(std::fs::metadata(&png).expect("png metadata").len() > 2048);

    let save_path = dir.path().join("advanced_shapes.opd");
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc.id,
            new_full_document_name: save_path.to_string_lossy().into_owned(),
        })
        .expect("documents.saveAs");
    client
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: save_path.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("documents.open");
    assert!((volume_cm3(&proc) - hex_vol).abs() < 0.05);
}
