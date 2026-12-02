// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for offset-from-surface on conical and cylindrical faces (#4238).
use super::fixture::Fixture;
use oblikovati_api::wire::{AddSketchEntityArgs, CreateSketchArgs};
use serde_json::json;

fn add_hex_sketch(fx: &mut Fixture, wp: Option<i64>, radius_mm: f64) -> i64 {
    let client = fx.client();
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: if wp.is_none() {
                "XY".into()
            } else {
                String::new()
            },
            work_plane_index: wp.map(Box::new),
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

fn build_tappino_dimple(fx: &mut Fixture) -> (i64, f64) {
    // Estrusione1: R = 3 mm, L = 8 mm => 0.226195 cm^3.
    let sk_base = fx.circle_sketch("XY", None, [0.0, 0.0], "3 mm");
    fx.extrude(json!({
        "sketchIndex": sk_base,
        "profileIndex": 0,
        "distance": "8 mm",
        "operation": "new",
    }))
    .expect("base cylinder");

    // Taglio-Estrusione1: R = 2 mm (sqrt(1.91261^2 + 0.584743^2)), cut 6 mm at -60 deg taper.
    let wp_top = fx.offset_plane("8 mm");
    let sk_cut = fx.circle_sketch("XY", Some(wp_top), [0.0, 0.0], "2 mm");
    let cut = fx
        .extrude(json!({
            "sketchIndex": sk_cut,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "distance": "6 mm",
            "taper": "-60 deg",
        }))
        .expect("tapered cone dimple");
    let after_dimple_vol = fx.volume_cm3(cut["id"].as_u64().unwrap());
    (wp_top, after_dimple_vol)
}

#[test]
fn tappino_hex_pocket_offset_from_cone_matches_solidworks_volume() {
    let mut fx = Fixture::new();
    let (wp_top, before_vol) = build_tappino_dimple(&mut fx);
    let h_apex_mm = 2.0 / 60.0_f64.to_radians().tan();
    let mid_z_mm = 8.0 - h_apex_mm * 0.5;

    // Taglio-Estrusione2: regular hexagon circumradius sqrt(3) mm (area 7.7942 mm^2),
    // offset-from-surface 3 mm from the 60 deg cone face (reverseOffset = false).
    // Normal offset of 3 mm shifts the 60 deg cone axially by 3 / sin(60 deg) = 2*sqrt(3) mm,
    // removing exactly 4.5*sqrt(3) * 2*sqrt(3) = 27.0 mm^3 = 0.0270 cm^3 (matches sw_com.json).
    let sk_hex = add_hex_sketch(&mut fx, Some(wp_top), 3.0_f64.sqrt());
    let cut = fx
        .extrude(json!({
            "sketchIndex": sk_hex,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "extent": "offset-from-surface",
            "offset": "3 mm",
            "reverseOffset": false,
            "toFaceGeom": {
                "point": [1.0, 0.0, mid_z_mm],
                "normal": [-0.5, 0.0, 0.8660254]
            },
        }))
        .expect("tappino Taglio-Estrusione2 offset-from-surface cut");
    assert_eq!(fx.solid_body_keys_hex().len(), 1, "expected 1 solid body");
    let after_vol = fx.volume_cm3(cut["id"].as_u64().unwrap());
    let removed = before_vol - after_vol;
    assert!(
        (removed - 0.0270).abs() < 1e-4,
        "Taglio-Estrusione2 removed {removed:.6} cm^3, expected 0.027000 cm^3 (SW: 0.027000)"
    );
    assert!(
        (after_vol - 0.194358).abs() < 1e-4,
        "Taglio-Estrusione2 final volume {after_vol:.6} cm^3, expected 0.194358 cm^3"
    );
}

#[test]
fn cone_offset_from_surface_reverse_offset_moves_in_opposite_directions() {
    let h_apex_mm = 2.0 / 60.0_f64.to_radians().tan();
    let mid_z_mm = 8.0 - h_apex_mm * 0.5;
    let offset_mm = 1.5_f64;
    let hex_r_mm = 1.2_f64;
    let hex_area_cm2 = 1.5 * 3.0_f64.sqrt() * (hex_r_mm * 0.1).powi(2);

    let mut volumes = Vec::new();
    for reverse_offset in [false, true] {
        let mut fx = Fixture::new();
        let _ = build_tappino_dimple(&mut fx);
        let sk_boss = add_hex_sketch(&mut fx, None, hex_r_mm);
        let boss = fx
            .extrude(json!({
                "sketchIndex": sk_boss,
                "profileIndex": 0,
                "operation": "new",
                "direction": "positive",
                "extent": "offset-from-surface",
                "offset": format!("{offset_mm} mm"),
                "reverseOffset": reverse_offset,
                "toFaceGeom": {
                    "point": [1.0, 0.0, mid_z_mm],
                    "normal": [-0.5, 0.0, 0.8660254]
                },
            }))
            .expect("boss offset from cone");
        volumes.push(fx.volume_cm3(boss["id"].as_u64().unwrap()));
    }

    let expected_diff = hex_area_cm2 * (2.0 * (offset_mm * 0.1) / 60.0_f64.to_radians().sin());
    let actual_diff = volumes[1] - volumes[0];
    assert!(
        (actual_diff - expected_diff).abs() < 1e-3,
        "cone reverseOffset=true ({:.6}) vs false ({:.6}): diff {actual_diff:.6} cm^3, expected {expected_diff:.6} cm^3",
        volumes[1],
        volumes[0]
    );
}

#[test]
fn cylinder_offset_from_surface_reverse_offset_moves_in_opposite_directions() {
    let offset_cm = 0.3_f64;
    let mut volumes = Vec::new();
    for reverse_offset in [false, true] {
        let mut fx = Fixture::new();
        let sk_cyl = fx.circle_sketch("XZ", None, [0.0, 0.0], "20 mm");
        fx.extrude(json!({
            "sketchIndex": sk_cyl,
            "profileIndex": 0,
            "distance": "40 mm",
            "operation": "new",
        }))
        .expect("base cylinder");

        let sk_off = fx.rect_sketch(None, &[([-10.0, -30.0], [10.0, -10.0])]);
        let off = fx
            .extrude(json!({
                "sketchIndex": sk_off,
                "profileIndex": 0,
                "operation": "new",
                "extent": "offset-from-surface",
                "offset": "3 mm",
                "reverseOffset": reverse_offset,
                "toFaceGeom": { "point": [0.0, -20.0, 20.0], "normal": [0.0, 0.0, 1.0] },
            }))
            .expect("cylinder offset-from-surface");
        volumes.push(fx.volume_cm3(off["id"].as_u64().unwrap()));
    }

    let expected_diff = 2.0 * (2.0 * 2.0 * offset_cm);
    let actual_diff = volumes[1] - volumes[0];
    assert!(
        (actual_diff - expected_diff).abs() < 1e-2,
        "cylinder reverseOffset=true ({:.6}) vs false ({:.6}): diff {actual_diff:.6} cm^3, expected {expected_diff:.6} cm^3",
        volumes[1],
        volumes[0]
    );
}
