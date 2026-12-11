// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for SolidWorks extrude end conditions, two-direction extents,
//! flip side to cut, and multi-profile contour sets (#4228).
pub(crate) mod fixture;
mod offset_from_cone;
mod piston_replay;
mod symmetric_taper;
mod taper_apex;
mod target_body;

use fixture::Fixture;
use serde_json::json;

#[test]
fn offset_from_surface_and_up_to_vertex_and_mid_plane_match_analytic_volumes() {
    let mut fx = Fixture::new();
    // Base block: 20 x 20 x 55 mm (vol = 22.0 cm^3), top face at z = 55 mm.
    let sk0 = fx.rect_sketch(None, &[([0.0, 0.0], [20.0, 20.0])]);
    let base = fx
        .extrude(json!({
            "sketchIndex": sk0,
            "profileIndex": 0,
            "extent": "blind",
            "distance": "55 mm",
            "operation": "new",
        }))
        .expect("base block");
    let base_id = base["id"].as_u64().expect("base id");
    assert!((fx.volume_cm3(base_id) - 22.0).abs() < 1e-4);

    // Cut offset-from-surface: 10 x 10 mm profile, offset 8 mm before top face z=55 => depth 47 mm.
    // Removed volume: 1 * 1 * 4.7 = 4.7 cm^3 => remaining = 17.3 cm^3.
    let sk_cut = fx.rect_sketch(None, &[([5.0, 5.0], [15.0, 15.0])]);
    let cut = fx
        .extrude(json!({
            "sketchIndex": sk_cut,
            "profileIndex": 0,
            "operation": "cut",
            "extent": "offset-from-surface",
            "offset": "8 mm",
            "toFaceGeom": { "point": [10.0, 10.0, 55.0], "normal": [0.0, 0.0, 1.0] },
        }))
        .expect("offset-from-surface cut");
    let cut_id = cut["id"].as_u64().expect("cut id");
    assert!(
        (fx.volume_cm3(cut_id) - 17.3).abs() < 1e-3,
        "offset-from-surface cut: got {}, expected 17.3",
        fx.volume_cm3(cut_id)
    );

    // Reverse offset-from-surface: new 10 x 10 mm boss from XY up to z=55 + 5 mm = 60 mm => 6.0 cm^3.
    let sk_rev = fx.rect_sketch(None, &[([30.0, 0.0], [40.0, 10.0])]);
    let rev = fx
        .extrude(json!({
            "sketchIndex": sk_rev,
            "profileIndex": 0,
            "operation": "new",
            "extent": "offset-from-surface",
            "offset": "5 mm",
            "reverseOffset": true,
            "toFaceGeom": { "point": [2.0, 2.0, 55.0], "normal": [0.0, 0.0, 1.0] },
        }))
        .expect("reverse offset-from-surface");
    assert!((fx.volume_cm3(rev["id"].as_u64().unwrap()) - 6.0).abs() < 1e-3);

    // Up-to-vertex: 10 x 10 mm profile on XY up to vertex at z = 32 mm => 3.2 cm^3.
    let sk_v = fx.rect_sketch(None, &[([50.0, 0.0], [60.0, 10.0])]);
    let vtx = fx
        .extrude(json!({
            "sketchIndex": sk_v,
            "profileIndex": 0,
            "operation": "new",
            "extent": "up-to-vertex",
            "toVertexGeom": { "point": [5.0, 5.0, 32.0] },
        }))
        .expect("up-to-vertex");
    assert!((fx.volume_cm3(vtx["id"].as_u64().unwrap()) - 3.2).abs() < 1e-3);

    // Mid-plane: 10 x 10 mm profile, 14 mm symmetric => 1.4 cm^3.
    let sk_mp = fx.rect_sketch(None, &[([70.0, 0.0], [80.0, 10.0])]);
    let mp = fx
        .extrude(json!({
            "sketchIndex": sk_mp,
            "profileIndex": 0,
            "operation": "new",
            "extent": "mid-plane",
            "distance": "14 mm",
        }))
        .expect("mid-plane");
    assert!((fx.volume_cm3(mp["id"].as_u64().unwrap()) - 1.4).abs() < 1e-3);
}

#[test]
fn two_direction_independent_end_conditions_curved_and_mixed() {
    let mut fx = Fixture::new();
    let sk_cyl = fx.circle_sketch("XZ", None, [0.0, 0.0], "20 mm");
    fx.extrude(json!({
        "sketchIndex": sk_cyl,
        "profileIndex": 0,
        "distance": "40 mm",
        "operation": "new",
    }))
    .expect("base cylinder");

    // Two-direction up-to-surface in BOTH directions (like Estrusione5).
    let sk_two = fx.rect_sketch(None, &[([-10.0, 10.0], [10.0, 30.0])]);
    let two = fx
        .extrude(json!({
            "sketchIndex": sk_two,
            "profileIndex": 0,
            "operation": "new",
            "direction": "positive",
            "extent": "up-to-surface",
            "toFaceGeom": { "point": [0.0, 20.0, 20.0], "normal": [0.0, 0.0, 1.0] },
            "extent2": "up-to-surface",
            "toFaceGeom2": { "point": [0.0, 20.0, -20.0], "normal": [0.0, 0.0, -1.0] },
        }))
        .expect("two-direction up-to-surface");
    let r = 2.0_f64;
    let x = 1.0_f64;
    let half = 2.0 * (x * (r * r - x * x).sqrt() + r * r * (x / r).asin());
    let got = fx.volume_cm3(two["id"].as_u64().unwrap());
    assert!(
        (got - 2.0 * half).abs() < 1e-2,
        "two-direction curved up-to-surface: got {got}, expected {}",
        2.0 * half
    );

    // Mixed two-direction: Dir 1 blind 12 mm + Dir 2 up-to-vertex at z = -8 mm => total 20 mm.
    let sk_mix = fx.rect_sketch(None, &[([40.0, 0.0], [50.0, 10.0])]);
    let mix = fx
        .extrude(json!({
            "sketchIndex": sk_mix,
            "profileIndex": 0,
            "operation": "new",
            "extent": "blind",
            "distance": "12 mm",
            "extent2": "up-to-vertex",
            "toVertexGeom2": { "point": [0.0, 0.0, -8.0] },
        }))
        .expect("mixed blind + up-to-vertex");
    assert!((fx.volume_cm3(mix["id"].as_u64().unwrap()) - 2.0).abs() < 1e-3);
}

#[test]
fn up_to_next_and_up_to_body_cuts_match_analytic_volumes() {
    let mut fx = Fixture::new();
    let sk_box = fx.rect_sketch(None, &[([0.0, 0.0], [30.0, 30.0])]);
    fx.extrude(json!({
        "sketchIndex": sk_box,
        "profileIndex": 0,
        "distance": "30 mm",
        "operation": "new",
    }))
    .expect("outer box");
    let wp10 = fx.offset_plane("10 mm");
    let sk_cav = fx.rect_sketch(Some(wp10), &[([5.0, 5.0], [25.0, 25.0])]);
    let cav = fx
        .extrude(json!({
            "sketchIndex": sk_cav,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "cut",
        }))
        .expect("cavity");
    assert!((fx.volume_cm3(cav["id"].as_u64().unwrap()) - 23.0).abs() < 1e-3);

    let sk_next = fx.rect_sketch(None, &[([10.0, 10.0], [20.0, 20.0])]);
    let next_cut = fx
        .extrude(json!({
            "sketchIndex": sk_next,
            "profileIndex": 0,
            "operation": "cut",
            "extent": "up-to-next",
        }))
        .expect("up-to-next cut");
    let vol_after_next = fx.volume_cm3(next_cut["id"].as_u64().unwrap());
    assert!(
        (vol_after_next - 22.0).abs() < 1e-3,
        "up-to-next cut: got {vol_after_next}, expected 22.0"
    );

    let wp40 = fx.offset_plane("40 mm");
    let sk_body = fx.rect_sketch(Some(wp40), &[([1.0, 1.0], [5.0, 5.0])]);
    let body_cut = fx
        .extrude(json!({
            "sketchIndex": sk_body,
            "profileIndex": 0,
            "operation": "cut",
            "direction": "negative",
            "extent": "up-to-body",
        }))
        .expect("up-to-body cut");
    let vol_after_body = fx.volume_cm3(body_cut["id"].as_u64().unwrap());
    assert!(
        (vol_after_body - 21.52).abs() < 1e-3,
        "up-to-body cut: got {vol_after_body}, expected 21.52"
    );
}

#[test]
fn flip_side_to_cut_and_multi_profile_contour_sets_work_in_single_feature() {
    let mut fx = Fixture::new();
    let sk0 = fx.rect_sketch(None, &[([0.0, 0.0], [40.0, 40.0])]);
    fx.extrude(json!({
        "sketchIndex": sk0,
        "profileIndex": 0,
        "distance": "30 mm",
        "operation": "new",
    }))
    .expect("base block");

    let wp30 = fx.offset_plane("30 mm");
    let sk_flip = fx.rect_sketch(Some(wp30), &[([10.0, 10.0], [30.0, 30.0])]);
    let flipped = fx
        .extrude(json!({
            "sketchIndex": sk_flip,
            "profileIndex": 0,
            "distance": "10 mm",
            "direction": "negative",
            "operation": "cut",
            "flipSideToCut": true,
        }))
        .expect("flip side to cut");
    let vol_flip = fx.volume_cm3(flipped["id"].as_u64().unwrap());
    assert!(
        (vol_flip - 36.0).abs() < 1e-3,
        "flipSideToCut: got {vol_flip}, expected 36.0"
    );

    assert!(
        fx.extrude(json!({
            "sketchIndex": sk_flip,
            "profileIndex": 0,
            "distance": "5 mm",
            "operation": "join",
            "flipSideToCut": true,
        }))
        .is_err()
    );

    let sk_multi = fx.rect_sketch(
        None,
        &[([2.0, 2.0], [7.0, 7.0]), ([33.0, 33.0], [38.0, 38.0])],
    );
    let multi_cut = fx
        .extrude(json!({
            "sketchIndex": sk_multi,
            "profileIndices": [0, 1],
            "distance": "10 mm",
            "operation": "cut",
        }))
        .expect("multi-profile cut");
    let vol_multi_cut = fx.volume_cm3(multi_cut["id"].as_u64().unwrap());
    assert!(
        (vol_multi_cut - 35.5).abs() < 1e-3,
        "multi-profile cut: got {vol_multi_cut}, expected 35.5"
    );

    let multi_join = fx
        .extrude(json!({
            "sketchIndex": sk_multi,
            "profileIndices": [0, 1],
            "distance": "10 mm",
            "operation": "join",
        }))
        .expect("multi-profile join");
    let vol_multi_join = fx.volume_cm3(multi_join["id"].as_u64().unwrap());
    assert!(
        (vol_multi_join - 36.0).abs() < 1e-3,
        "multi-profile join: got {vol_multi_join}, expected 36.0"
    );
}

#[test]
fn curved_offset_from_surface_and_tapered_flip_side_to_cut() {
    let mut fx = Fixture::new();
    let sk_cyl = fx.circle_sketch("XZ", None, [0.0, 0.0], "20 mm");
    fx.extrude(json!({
        "sketchIndex": sk_cyl,
        "profileIndex": 0,
        "distance": "40 mm",
        "operation": "new",
    }))
    .expect("base cylinder");

    let sk_off = fx.rect_sketch(None, &[([-10.0, 10.0], [10.0, 30.0])]);
    let off = fx
        .extrude(json!({
            "sketchIndex": sk_off,
            "profileIndex": 0,
            "operation": "new",
            "extent": "offset-from-surface",
            "offset": "3 mm",
            "toFaceGeom": { "point": [0.0, 20.0, 20.0], "normal": [0.0, 0.0, 1.0] },
        }))
        .expect("curved offset-from-surface");
    let r = 2.0_f64;
    let x = 1.0_f64;
    let half = 2.0 * (x * (r * r - x * x).sqrt() + r * r * (x / r).asin());
    let expected = half - (2.0 * 2.0 * 0.3);
    let got = fx.volume_cm3(off["id"].as_u64().unwrap());
    assert!(
        (got - expected).abs() < 1e-2,
        "curved offset-from-surface: got {got}, expected {expected}"
    );

    let mut fx2 = Fixture::new();
    let sk_base = fx2.circle_sketch("XY", None, [0.0, 0.0], "30 mm");
    fx2.extrude(json!({
        "sketchIndex": sk_base,
        "profileIndex": 0,
        "distance": "20 mm",
        "operation": "new",
    }))
    .expect("base disk");
    let wp20 = fx2.offset_plane("20 mm");
    let sk_top = fx2.circle_sketch("XY", Some(wp20), [0.0, 0.0], "15 mm");
    let tapered_flip = fx2
        .extrude(json!({
            "sketchIndex": sk_top,
            "profileIndex": 0,
            "distance": "10 mm",
            "direction": "negative",
            "taper": "20 deg",
            "operation": "cut",
            "flipSideToCut": true,
        }))
        .expect("tapered flip-side-to-cut");
    let r1 = 1.5_f64;
    let r2 = r1 + 1.0 * 20.0_f64.to_radians().tan();
    let bottom_cyl = std::f64::consts::PI * 3.0_f64.powi(2) * 1.0;
    let top_frustum = (std::f64::consts::PI * 1.0 / 3.0) * (r1 * r1 + r1 * r2 + r2 * r2);
    let expected_vol = bottom_cyl + top_frustum;
    let got_vol = fx2.volume_cm3(tapered_flip["id"].as_u64().unwrap());
    assert!(
        (got_vol - expected_vol).abs() < 5e-2,
        "tapered flip-side-to-cut: got {got_vol}, expected {expected_vol}"
    );
}

#[test]
fn default_extrude_direction_is_positive_along_each_origin_axis() {
    for (plane, axis) in [("YZ", 0), ("XZ", 1), ("XY", 2)] {
        let mut fx = Fixture::new();
        let sk = fx.circle_sketch(plane, None, [0.0, 0.0], "10 mm");
        let res = fx
            .extrude(json!({
                "sketchIndex": sk,
                "profileIndex": 0,
                "distance": "20 mm",
                "operation": "new",
            }))
            .expect("default extrude");
        let [min_cm, max_cm] = fx.cap_axis_span_cm(res["id"].as_u64().unwrap(), axis);
        assert!(min_cm.abs() < 1e-6, "{plane} min={min_cm}");
        assert!((max_cm - 2.0).abs() < 1e-6, "{plane} max={max_cm}");
    }
}
