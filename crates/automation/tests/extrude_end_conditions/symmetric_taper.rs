// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for symmetric / mid-plane tapered extrusions (#4231).
use super::fixture::Fixture;
use serde_json::json;

#[test]
fn mid_plane_positive_and_negative_taper_volume_matches_two_halves() {
    for taper in ["4 deg", "-4 deg"] {
        let mut fx_sym = Fixture::new();
        let sk = fx_sym.rect_sketch(None, &[([-20.0, -10.0], [20.0, 10.0])]);
        let sym = fx_sym
            .extrude(json!({
                "sketchIndex": sk,
                "profileIndex": 0,
                "extent": "mid-plane",
                "distance": "19.4 mm",
                "taper": taper,
                "operation": "new",
            }))
            .expect("mid-plane tapered extrude");
        let sym_vol = fx_sym.volume_cm3(sym["id"].as_u64().unwrap());

        let mut fx_pos = Fixture::new();
        let sk_p = fx_pos.rect_sketch(None, &[([-20.0, -10.0], [20.0, 10.0])]);
        let pos = fx_pos
            .extrude(json!({
                "sketchIndex": sk_p,
                "profileIndex": 0,
                "distance": "9.7 mm",
                "direction": "positive",
                "taper": taper,
                "operation": "new",
            }))
            .expect("positive half tapered extrude");
        let pos_vol = fx_pos.volume_cm3(pos["id"].as_u64().unwrap());

        let mut fx_neg = Fixture::new();
        let sk_n = fx_neg.rect_sketch(None, &[([-20.0, -10.0], [20.0, 10.0])]);
        let neg = fx_neg
            .extrude(json!({
                "sketchIndex": sk_n,
                "profileIndex": 0,
                "distance": "9.7 mm",
                "direction": "negative",
                "taper": taper,
                "operation": "new",
            }))
            .expect("negative half tapered extrude");
        let neg_vol = fx_neg.volume_cm3(neg["id"].as_u64().unwrap());

        let expected = pos_vol + neg_vol;
        let rel_err = (sym_vol - expected).abs() / expected;
        assert!(
            rel_err < 1e-4,
            "mid-plane taper {taper}: got {sym_vol:.6} cm^3, expected {expected:.6} cm^3 (rel_err={rel_err:.6})"
        );
    }
}

#[test]
fn symmetric_direction_taper_supports_new_join_cut_intersect_and_flip_side_to_cut() {
    // Base block: 60 x 60 x 40 mm centered on XY via mid-plane => 144 cm^3.
    let mut fx = Fixture::new();
    let sk_base = fx.rect_sketch(None, &[([-30.0, -30.0], [30.0, 30.0])]);
    let base = fx
        .extrude(json!({
            "sketchIndex": sk_base,
            "profileIndex": 0,
            "direction": "symmetric",
            "distance": "40 mm",
            "operation": "new",
        }))
        .expect("base block");
    let base_vol = fx.volume_cm3(base["id"].as_u64().unwrap());
    assert!((base_vol - 144.0).abs() < 1e-3);

    // Cut with mid-plane + 30 deg taper (exact repro shape from #4231).
    let sk_cut = fx.rect_sketch(None, &[([-8.0, -8.0], [8.0, 8.0])]);
    let cut = fx
        .extrude(json!({
            "sketchIndex": sk_cut,
            "profileIndex": 0,
            "extent": "mid-plane",
            "distance": "19.4 mm",
            "taper": "30 deg",
            "operation": "cut",
        }))
        .expect("mid-plane 30 deg cut");
    let after_cut = fx.volume_cm3(cut["id"].as_u64().unwrap());

    // Compare against standalone mid-plane 30 deg volume.
    let mut fx_tool = Fixture::new();
    let sk_tool = fx_tool.rect_sketch(None, &[([-8.0, -8.0], [8.0, 8.0])]);
    let tool = fx_tool
        .extrude(json!({
            "sketchIndex": sk_tool,
            "profileIndex": 0,
            "direction": "symmetric",
            "distance": "19.4 mm",
            "taper": "30 deg",
            "operation": "new",
        }))
        .expect("standalone symmetric 30 deg tool");
    let tool_vol = fx_tool.volume_cm3(tool["id"].as_u64().unwrap());
    assert!(
        ((base_vol - after_cut) - tool_vol).abs() / tool_vol < 1e-4,
        "mid-plane 30 deg cut removed {:.6} cm^3, expected {tool_vol:.6} cm^3",
        base_vol - after_cut
    );

    // Join symmetric tapered boss onto a separate block.
    let mut fx_join = Fixture::new();
    let sk_jb = fx_join.rect_sketch(None, &[([-20.0, -20.0], [20.0, 20.0])]);
    fx_join
        .extrude(json!({
            "sketchIndex": sk_jb,
            "profileIndex": 0,
            "direction": "symmetric",
            "distance": "10 mm",
            "operation": "new",
        }))
        .expect("join base");
    let sk_jp = fx_join.rect_sketch(None, &[([-5.0, -5.0], [5.0, 5.0])]);
    let joined = fx_join
        .extrude(json!({
            "sketchIndex": sk_jp,
            "profileIndex": 0,
            "direction": "symmetric",
            "distance": "30 mm",
            "taper": "4 deg",
            "operation": "join",
        }))
        .expect("symmetric tapered join");
    assert!(fx_join.volume_cm3(joined["id"].as_u64().unwrap()) > 16.0);

    // Intersect symmetric tapered prism with base block.
    let mut fx_int = Fixture::new();
    let sk_ib = fx_int.rect_sketch(None, &[([-30.0, -30.0], [30.0, 30.0])]);
    fx_int
        .extrude(json!({
            "sketchIndex": sk_ib,
            "profileIndex": 0,
            "direction": "symmetric",
            "distance": "40 mm",
            "operation": "new",
        }))
        .expect("intersect base");
    let sk_ip = fx_int.rect_sketch(None, &[([-8.0, -8.0], [8.0, 8.0])]);
    let intersected = fx_int
        .extrude(json!({
            "sketchIndex": sk_ip,
            "profileIndex": 0,
            "direction": "symmetric",
            "distance": "19.4 mm",
            "taper": "30 deg",
            "operation": "intersect",
        }))
        .expect("symmetric tapered intersect");
    let int_vol = fx_int.volume_cm3(intersected["id"].as_u64().unwrap());
    assert!(
        (int_vol - tool_vol).abs() / tool_vol < 1e-4,
        "symmetric tapered intersect: got {int_vol:.6}, expected {tool_vol:.6}"
    );

    // Flip side to cut with symmetric taper.
    let mut fx_flip = Fixture::new();
    let sk_fb = fx_flip.rect_sketch(None, &[([-30.0, -30.0], [30.0, 30.0])]);
    fx_flip
        .extrude(json!({
            "sketchIndex": sk_fb,
            "profileIndex": 0,
            "direction": "symmetric",
            "distance": "19.4 mm",
            "operation": "new",
        }))
        .expect("flip base");
    let sk_fp = fx_flip.rect_sketch(None, &[([-8.0, -8.0], [8.0, 8.0])]);
    let flipped = fx_flip
        .extrude(json!({
            "sketchIndex": sk_fp,
            "profileIndex": 0,
            "direction": "symmetric",
            "distance": "19.4 mm",
            "taper": "30 deg",
            "operation": "cut",
            "flipSideToCut": true,
        }))
        .expect("symmetric tapered flipSideToCut");
    let flip_vol = fx_flip.volume_cm3(flipped["id"].as_u64().unwrap());
    assert!(
        (flip_vol - tool_vol).abs() / tool_vol < 1e-4,
        "symmetric tapered flipSideToCut: got {flip_vol:.6}, expected {tool_vol:.6}"
    );
}

#[test]
fn collapsing_symmetric_taper_reports_distance_and_angle() {
    let mut fx = Fixture::new();
    // Non-square rectangle collapses to a ridge rather than a single pyramid apex.
    let sk = fx.rect_sketch(None, &[([-5.0, -10.0], [5.0, 10.0])]);
    let err = fx
        .extrude(json!({
            "sketchIndex": sk,
            "profileIndex": 0,
            "extent": "mid-plane",
            "distance": "20 mm",
            "taper": "-45 deg",
            "operation": "new",
        }))
        .expect_err("collapsing taper must fail");
    assert!(
        err.contains("20.0000 mm") || err.contains("10.0000 mm"),
        "expected distance in collapsing taper error, got: {err}"
    );
    assert!(
        err.contains("-45.0000 deg"),
        "expected angle in collapsing taper error, got: {err}"
    );
}
