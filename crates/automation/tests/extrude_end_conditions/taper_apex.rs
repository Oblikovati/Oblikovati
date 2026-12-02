// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end automation tests for tapered extrudes clamping at cone apex (#4236).
use super::fixture::Fixture;
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;

fn cone_volume_cm3(r_mm: f64, angle_deg: f64) -> f64 {
    let r = r_mm * 0.1;
    let h = r / angle_deg.to_radians().tan();
    std::f64::consts::PI * r * r * h / 3.0
}

fn add_hex_sketch(fx: &mut Fixture, wp: i64, radius_mm: f64) -> i64 {
    let client = fx.client();
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp)),
            ..Default::default()
        })
        .expect("create hex sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "polygon".into(),
            sides: 6,
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![radius_mm, 0.0])]),
            ..Default::default()
        })
        .expect("add hex polygon");
    sk.sketch_index
}

#[test]
fn tapered_cut_clamps_at_cone_apex_and_supports_downstream_offset_from_surface() {
    let mut fx = Fixture::new();
    // Base cylinder: diameter 6 mm (R = 3 mm), length 8 mm => V = pi * 0.3^2 * 0.8 cm^3.
    let sk_base = fx.circle_sketch("XY", None, [0.0, 0.0], "3 mm");
    let base = fx
        .extrude(json!({
            "sketchIndex": sk_base,
            "profileIndex": 0,
            "distance": "8 mm",
            "operation": "new",
        }))
        .expect("base cylinder");
    let base_vol = fx.volume_cm3(base["id"].as_u64().unwrap());
    let expected_base = std::f64::consts::PI * 0.3 * 0.3 * 0.8;
    assert!((base_vol - expected_base).abs() < 1e-4);

    // Top face at z = 8 mm: circle R = 1.9126 mm, cut 6 mm deep at -60 deg inward taper.
    let wp_top = fx.offset_plane("8 mm");
    let sk_cut = fx.circle_sketch("XY", Some(wp_top), [0.0, 0.0], "1.9126 mm");
    let cut = fx
        .extrude(json!({
            "sketchIndex": sk_cut,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "distance": "6 mm",
            "taper": "-60 deg",
        }))
        .expect("tapered cone apex cut");
    let cut_id = cut["id"].as_u64().unwrap();
    assert_eq!(fx.solid_body_keys_hex().len(), 1, "expected 1 solid body");

    let after_cut_vol = fx.volume_cm3(cut_id);
    let removed = base_vol - after_cut_vol;
    let expected_removed = cone_volume_cm3(1.9126, 60.0);
    let rel_err = (removed - expected_removed).abs() / expected_removed;
    assert!(
        rel_err < 1e-3,
        "cone apex cut removed {:.6} cm^3 ({:.4} mm^3), expected {:.6} cm^3 ({:.4} mm^3), rel_err={rel_err:.6}",
        removed,
        removed * 1000.0,
        expected_removed,
        expected_removed * 1000.0
    );

    // Downstream feature: hex pocket cut on the same top plane, offset-from-surface 3 mm
    // referencing the conical face created by the tapered cut (like Taglio-Estrusione2).
    let sk_hex = add_hex_sketch(&mut fx, wp_top, 1.5);
    let h_apex_mm = 1.9126 / 60.0_f64.to_radians().tan();
    let mid_r_mm = 1.9126 * 0.5;
    let mid_z_mm = 8.0 - h_apex_mm * 0.5;
    let hex_cut = fx
        .extrude(json!({
            "sketchIndex": sk_hex,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "extent": "offset-from-surface",
            "offset": "3 mm",
            "reverseOffset": false,
            "toFaceGeom": {
                "point": [mid_r_mm, 0.0, mid_z_mm],
                "normal": [-0.5, 0.0, 0.8660254]
            },
        }))
        .expect("downstream hex cut offset from conical face");
    let after_hex_vol = fx.volume_cm3(hex_cut["id"].as_u64().unwrap());
    assert_eq!(
        fx.solid_body_keys_hex().len(),
        1,
        "expected 1 solid body after downstream hex cut"
    );
    let hex_area_cm2 = 1.5 * 3.0_f64.sqrt() * 0.15 * 0.15;
    let expected_hex_removed = hex_area_cm2 * (0.3 / 60.0_f64.to_radians().sin());
    let actual_hex_removed = after_cut_vol - after_hex_vol;
    assert!(
        (actual_hex_removed - expected_hex_removed).abs() < 1e-3,
        "downstream hex pocket removed {actual_hex_removed:.6} cm^3, expected {expected_hex_removed:.6} cm^3"
    );
}

#[test]
fn tapered_cut_r3mm_and_tapered_boss_clamp_at_cone_apex() {
    // R = 3 mm cut 6 mm deep at -60 deg into R = 5 mm cylinder.
    let mut fx = Fixture::new();
    let sk_base = fx.circle_sketch("XY", None, [0.0, 0.0], "5 mm");
    let base = fx
        .extrude(json!({
            "sketchIndex": sk_base,
            "profileIndex": 0,
            "distance": "8 mm",
            "operation": "new",
        }))
        .expect("base cylinder");
    let base_vol = fx.volume_cm3(base["id"].as_u64().unwrap());

    let wp_top = fx.offset_plane("8 mm");
    let sk_cut = fx.circle_sketch("XY", Some(wp_top), [0.0, 0.0], "3 mm");
    let cut = fx
        .extrude(json!({
            "sketchIndex": sk_cut,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "distance": "6 mm",
            "taper": "-60 deg",
        }))
        .expect("r3mm tapered cut");
    let removed = base_vol - fx.volume_cm3(cut["id"].as_u64().unwrap());
    let expected = cone_volume_cm3(3.0, 60.0);
    assert!(
        (removed - expected).abs() / expected < 1e-3,
        "r=3mm cut removed {removed:.6} cm^3, expected {expected:.6} cm^3"
    );

    // Tapered boss clamping at cone apex (R = 1.9126 mm, 6 mm, -60 deg).
    let mut fx_boss = Fixture::new();
    let sk_boss = fx_boss.circle_sketch("XY", None, [0.0, 0.0], "1.9126 mm");
    let boss = fx_boss
        .extrude(json!({
            "sketchIndex": sk_boss,
            "profileIndex": 0,
            "distance": "6 mm",
            "taper": "-60 deg",
            "operation": "new",
        }))
        .expect("tapered cone boss");
    let boss_vol = fx_boss.volume_cm3(boss["id"].as_u64().unwrap());
    let expected_boss = cone_volume_cm3(1.9126, 60.0);
    assert!(
        (boss_vol - expected_boss).abs() / expected_boss < 1e-3,
        "cone boss volume {boss_vol:.6} cm^3, expected {expected_boss:.6} cm^3"
    );
}
