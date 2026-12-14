// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for explicit boolean target body selection in multi-body parts (#4230).
use super::fixture::Fixture;
use serde_json::json;

/// Create a two-body part:
/// - Body 1 (`Solid1`): 20 x 20 x 20 mm at x=[0,20], y=[0,20], z=[0,20] (vol = 8.0 cm^3)
/// - Body 2 (`Solid2`): 20 x 20 x 20 mm at x=[40,60], y=[0,20], z=[0,20] (vol = 8.0 cm^3)
fn two_separate_blocks() -> (Fixture, u64, u64) {
    let mut fx = Fixture::new();
    let sk1 = fx.rect_sketch(None, &[([0.0, 0.0], [20.0, 20.0])]);
    let b1 = fx
        .extrude(json!({
            "sketchIndex": sk1,
            "profileIndex": 0,
            "distance": "20 mm",
            "operation": "new",
        }))
        .expect("body 1");
    let b1_id = b1["id"].as_u64().expect("body 1 id");

    let sk2 = fx.rect_sketch(None, &[([40.0, 0.0], [60.0, 20.0])]);
    let b2 = fx
        .extrude(json!({
            "sketchIndex": sk2,
            "profileIndex": 0,
            "distance": "20 mm",
            "operation": "new",
        }))
        .expect("body 2");
    let b2_id = b2["id"].as_u64().expect("body 2 id");

    assert!((fx.volume_cm3(b1_id) - 8.0).abs() < 1e-4);
    assert!((fx.volume_cm3(b2_id) - 8.0).abs() < 1e-4);
    (fx, b1_id, b2_id)
}

#[test]
fn multibody_cut_targets_only_selected_body_by_name_key_and_geom() {
    // 1) Cut Solid1 by name ("Solid1") — Solid2 stays 8.0 cm^3.
    let (mut fx, _b1_id, b2_id) = two_separate_blocks();
    let initial_keys = fx.solid_body_keys_hex();
    let sk_cut1 = fx.rect_sketch(None, &[([5.0, 5.0], [15.0, 15.0])]);
    let cut1 = fx
        .extrude(json!({
            "sketchIndex": sk_cut1,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "cut",
            "targetBody": "Solid1",
        }))
        .expect("cut Solid1 by name");
    let cut1_id = cut1["id"].as_u64().expect("cut1 id");
    assert!((fx.volume_cm3(cut1_id) - 7.0).abs() < 1e-3);
    assert!((fx.volume_cm3(b2_id) - 8.0).abs() < 1e-4);
    assert_eq!(fx.solid_body_keys_hex().len(), 2);

    // 2) Cut Solid2 by its hex reference key — Solid1 stays 7.0 cm^3.
    let sk_cut2 = fx.rect_sketch(None, &[([45.0, 5.0], [55.0, 15.0])]);
    let cut2 = fx
        .extrude(json!({
            "sketchIndex": sk_cut2,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "cut",
            "targetBody": initial_keys[1],
        }))
        .expect("cut Solid2 by reference key");
    let cut2_id = cut2["id"].as_u64().expect("cut2 id");
    assert!((fx.volume_cm3(cut1_id) - 7.0).abs() < 1e-3);
    assert!((fx.volume_cm3(cut2_id) - 7.0).abs() < 1e-3);

    // 3) Cut Solid1 by targetBodyGeom { point, normal } on its top face z=20 — Solid2 unchanged.
    let wp20 = fx.offset_plane("20 mm");
    let sk_cut3 = fx.rect_sketch(Some(wp20), &[([2.0, 2.0], [7.0, 7.0])]);
    let cut3 = fx
        .extrude(json!({
            "sketchIndex": sk_cut3,
            "profileIndex": 0,
            "distance": "10 mm",
            "direction": "negative",
            "operation": "cut",
            "targetBodyGeom": {
                "point": [10.0, 10.0, 20.0],
                "normal": [0.0, 0.0, 1.0],
            },
        }))
        .expect("cut Solid1 by targetBodyGeom point+normal");
    let cut3_id = cut3["id"].as_u64().expect("cut3 id");
    // Removed 0.5 * 0.5 * 1.0 = 0.25 cm^3 (note: overlaps [5,7]x[5,7]x[10,20] only? No, cut1 was z=[0,10], cut3 is z=[10,20]!)
    assert!((fx.volume_cm3(cut3_id) - 6.75).abs() < 1e-3);
    assert!((fx.volume_cm3(cut2_id) - 7.0).abs() < 1e-3);

    // 4) Cut Solid2 by targetBodyGeom { point } (point-only) — Solid1 unchanged.
    let sk_cut4 = fx.rect_sketch(Some(wp20), &[([42.0, 2.0], [47.0, 7.0])]);
    let cut4 = fx
        .extrude(json!({
            "sketchIndex": sk_cut4,
            "profileIndex": 0,
            "distance": "10 mm",
            "direction": "negative",
            "operation": "cut",
            "targetBodyGeom": { "point": [50.0, 10.0, 10.0] },
        }))
        .expect("cut Solid2 by targetBodyGeom point");
    let cut4_id = cut4["id"].as_u64().expect("cut4 id");
    assert!((fx.volume_cm3(cut3_id) - 6.75).abs() < 1e-3);
    assert!((fx.volume_cm3(cut4_id) - 6.75).abs() < 1e-3);
}

#[test]
fn multibody_join_up_to_body_repro_4230_joins_only_target_body() {
    // Repro from #4230:
    // Two stacked bodies along Z:
    // - Body 1 (`Solid1`): 20 x 20 x 10 mm at z=[0, 10] (vol = 4.0 cm^3)
    // - Body 2 (`Solid2`): 20 x 20 x 10 mm at z=[30, 40] (vol = 4.0 cm^3)
    // Extrude a 10 x 10 mm boss from z=10 upward with operation="join", extent="up-to-body",
    // toBodyGeom pointing at Body 2, and targetBody="Solid1" (or targetBodyGeom on Body 1).
    // Boss spans z=[10, 30] => +2.0 cm^3 joined into Body 1 (6.0 cm^3); Body 2 stays 4.0 cm^3!
    let mut fx = Fixture::new();
    let sk1 = fx.rect_sketch(None, &[([0.0, 0.0], [20.0, 20.0])]);
    let b1 = fx
        .extrude(json!({
            "sketchIndex": sk1,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
        }))
        .expect("body 1");
    let b1_id = b1["id"].as_u64().expect("b1 id");

    let wp30 = fx.offset_plane("30 mm");
    let sk2 = fx.rect_sketch(Some(wp30), &[([0.0, 0.0], [20.0, 20.0])]);
    let b2 = fx
        .extrude(json!({
            "sketchIndex": sk2,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
        }))
        .expect("body 2");
    let b2_id = b2["id"].as_u64().expect("b2 id");

    assert!((fx.volume_cm3(b1_id) - 4.0).abs() < 1e-4);
    assert!((fx.volume_cm3(b2_id) - 4.0).abs() < 1e-4);

    let wp10 = fx.offset_plane("10 mm");
    let sk_boss = fx.rect_sketch(Some(wp10), &[([5.0, 5.0], [15.0, 15.0])]);
    let joined = fx
        .extrude(json!({
            "sketchIndex": sk_boss,
            "profileIndex": 0,
            "operation": "join",
            "extent": "up-to-body",
            "toBodyGeom": { "point": [10.0, 10.0, 35.0] },
            "targetBodyGeom": { "point": [10.0, 10.0, 5.0] },
        }))
        .expect("join up-to-body with explicit targetBodyGeom");
    let joined_id = joined["id"].as_u64().expect("joined id");

    assert!(
        (fx.volume_cm3(joined_id) - 6.0).abs() < 1e-3,
        "joined body 1: got {}, expected 6.0",
        fx.volume_cm3(joined_id)
    );
    assert!(
        (fx.volume_cm3(b2_id) - 4.0).abs() < 1e-4,
        "body 2 must remain unchanged: got {}, expected 4.0",
        fx.volume_cm3(b2_id)
    );
    assert_eq!(fx.solid_body_keys_hex().len(), 2);
}

#[test]
fn multibody_intersect_targets_only_selected_body() {
    let (mut fx, b1_id, _b2_id) = two_separate_blocks();
    // Intersect Body 2 with a 10 x 10 x 10 mm prism inside Body 2 => Body 2 becomes 1.0 cm^3,
    // Body 1 remains 8.0 cm^3.
    let sk_int = fx.rect_sketch(None, &[([45.0, 5.0], [55.0, 15.0])]);
    let intersected = fx
        .extrude(json!({
            "sketchIndex": sk_int,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "intersect",
            "targetBody": "Solid2",
        }))
        .expect("intersect Solid2");
    let int_id = intersected["id"].as_u64().expect("intersect id");

    assert!((fx.volume_cm3(b1_id) - 8.0).abs() < 1e-4);
    assert!((fx.volume_cm3(int_id) - 1.0).abs() < 1e-3);
    assert_eq!(fx.solid_body_keys_hex().len(), 2);
}

#[test]
fn multibody_auto_scope_cut_join_and_explicit_target_bodies() {
    // 3 disjoint 20x20x20 mm boxes at x=[0,20], [40,60], [80,100] (8.0 cm^3 each).
    let (mut fx, _b1, _b2) = two_separate_blocks();
    let sk3 = fx.rect_sketch(None, &[([80.0, 0.0], [100.0, 20.0])]);
    let b3 = fx
        .extrude(json!({
            "sketchIndex": sk3,
            "profileIndex": 0,
            "distance": "20 mm",
            "operation": "new",
        }))
        .expect("body 3");
    let b3_id = b3["id"].as_u64().expect("body 3 id");
    let initial_keys = fx.solid_body_keys_hex();
    assert_eq!(initial_keys.len(), 3);

    // 1) Default auto-scope Cut passing through Solid1 & Solid2 leaves Solid3 untouched.
    let sk_cut = fx.rect_sketch(None, &[([5.0, 5.0], [55.0, 15.0])]);
    fx.extrude(json!({
        "sketchIndex": sk_cut,
        "profileIndex": 0,
        "distance": "10 mm",
        "operation": "cut",
    }))
    .expect("auto-scope cut through 2 of 3 bodies");
    assert_eq!(fx.solid_body_keys_hex().len(), 3);
    assert!((fx.volume_cm3(b3_id) - 8.0).abs() < 1e-4);

    // 2) Explicit targetBodies cuts only Body 1 & Body 2 even when overlapping Body 3.
    let sk_sub = fx.rect_sketch(None, &[([15.0, 2.0], [95.0, 5.0])]);
    fx.extrude(json!({
        "sketchIndex": sk_sub,
        "profileIndex": 0,
        "distance": "10 mm",
        "operation": "cut",
        "targetBodies": [initial_keys[0], initial_keys[1]],
    }))
    .expect("explicit targetBodies subset cut");
    assert_eq!(fx.solid_body_keys_hex().len(), 3);
    assert!((fx.volume_cm3(b3_id) - 8.0).abs() < 1e-4);

    // 3) Default auto-scope Join bridging Solid1 & Solid2 merges them into 1 solid; Solid3 stays separate.
    let sk_join = fx.rect_sketch(None, &[([10.0, 5.0], [50.0, 15.0])]);
    fx.extrude(json!({
        "sketchIndex": sk_join,
        "profileIndex": 0,
        "distance": "10 mm",
        "operation": "join",
    }))
    .expect("auto-scope join bridging 2 bodies");
    assert_eq!(fx.solid_body_keys_hex().len(), 2);
    assert!((fx.volume_cm3(b3_id) - 8.0).abs() < 1e-4);
}

#[test]
fn multibody_target_validation_rejects_non_intersecting_and_malformed_selectors() {
    let (mut fx, _, _) = two_separate_blocks();
    // Non-intersecting auto-scope profile fails with a clear count error.
    let miss_sk = fx.rect_sketch(None, &[([200.0, 200.0], [210.0, 210.0])]);
    for op in ["join", "cut", "intersect"] {
        let err = fx
            .extrude(json!({
                "sketchIndex": miss_sk,
                "profileIndex": 0,
                "distance": "10 mm",
                "operation": op,
            }))
            .expect_err("non-intersecting auto-scope must fail");
        assert!(
            err.contains("0 of 2"),
            "error for {op} should report 0 of 2 bodies: {err}"
        );
    }

    let sk = fx.rect_sketch(None, &[([5.0, 5.0], [15.0, 15.0])]);
    // Specifying both targetBody and targetBodyGeom is rejected.
    let both_err = fx
        .extrude(json!({
            "sketchIndex": sk,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "cut",
            "targetBody": "Solid1",
            "targetBodyGeom": { "point": [10.0, 10.0, 10.0] },
        }))
        .expect_err("both targetBody and targetBodyGeom must fail");
    assert!(
        both_err.contains("not both"),
        "unexpected error: {both_err}"
    );

    // Malformed targetBodies is rejected.
    for bad in [
        json!([]),
        json!([123]),
        json!(["Solid1", "Solid1"]),
        json!(["Solid99"]),
    ] {
        assert!(
            fx.extrude(json!({
                "sketchIndex": sk,
                "profileIndex": 0,
                "distance": "10 mm",
                "operation": "cut",
                "targetBodies": bad,
            }))
            .is_err(),
            "malformed targetBodies must fail: {bad}"
        );
    }

    // Specifying targetBody on operation="new" is rejected.
    let new_err = fx
        .extrude(json!({
            "sketchIndex": sk,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
            "targetBody": "Solid1",
        }))
        .expect_err("targetBody on new must fail");
    assert!(
        new_err.contains("join, cut, or intersect"),
        "unexpected error: {new_err}"
    );

    // Unknown targetBody lists available bodies.
    let missing_err = fx
        .extrude(json!({
            "sketchIndex": sk,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "cut",
            "targetBody": "Solid99",
        }))
        .expect_err("unknown targetBody must fail");
    assert!(
        missing_err.contains("Solid1") && missing_err.contains("Solid2"),
        "missing targetBody error should list available bodies: {missing_err}"
    );
}
