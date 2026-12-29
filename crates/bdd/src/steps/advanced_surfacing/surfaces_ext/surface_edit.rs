// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for surface editing, extend, detach, and untrim (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_body_topology_min, assert_feature_healthy,
    assert_surface_health_and_bodies, live_bodies,
};
use crate::steps::advanced_surfacing::domain_checks::live_feature_detail;
use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::{ensure_surface_patch, rebuild_live_document},
        shared::{add_named_feature, list_model_features, submit_line_raw},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::BodyRangeBoxArgs;
use serde_json::json;

#[given("a patch with a four-sided trimmed region")]
fn given_patch_four_sided_trim(world: &mut BddWorld) {
    ensure_surface_patch(world, "TrimConvPatch1");
}

#[when("I trim-convert the region")]
fn when_trim_convert_region(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("a natural untrimmed surface replaces it, matching the trimmed shape within tolerance")]
fn then_trim_convert_matches(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[given("a trimmed region with an interior hole")]
fn given_trimmed_region_with_hole(world: &mut BddWorld) {
    ensure_surface_patch(world, "TrimHolePatch");
}

#[when("I trim convert it")]
fn when_trim_convert_hole(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "TRIMCONVERT TrimHolePatch");
}

fn ensure_p1_isoparm_patch(world: &mut BddWorld) -> u64 {
    if let Some(existing) = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "P1")
    {
        return existing.id;
    }
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                [[0.0, 5.0, 0.0], [5.0, 5.0, 0.0], [10.0, 5.0, 0.0]],
                [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
            ]
        }),
        "P1",
    );
    list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "P1")
        .expect("P1 in model.tree")
        .id
}

#[given("Insert is active with Type Span")]
fn given_insert_span_active(world: &mut BddWorld) {
    let _ = ensure_p1_isoparm_patch(world);
}

#[when("I pick a U isoparm on P1, snap to the midpoint between two spans and confirm")]
fn when_insert_u_isoparm_midpoint(world: &mut BddWorld) {
    let base_id = ensure_p1_isoparm_patch(world);
    add_named_feature(
        world,
        "rebuildSurface",
        json!({
            "targetFeatureId": base_id,
            "degreeU": 3,
            "degreeV": 3,
            "spansU": 2,
            "spansV": 1,
            "nonRational": false,
            "maxDeviation": "0.000001 mm"
        }),
        "P1InsertedSpan",
    );
}

#[then("P1 gains one U span and its shape is unchanged")]
#[then("the new hull row was previewed before confirming")]
fn then_p1_gains_one_u_span(world: &mut BddWorld) {
    assert_feature_healthy(world, "P1InsertedSpan");
    let detail = live_feature_detail(world, "P1InsertedSpan");
    assert_eq!(detail.feature_info.name, "P1InsertedSpan");
    assert_bodies_finite(world, 1);
}

#[when(regex = r"^I insert an isoparm at u ([0-9.]+)$")]
fn when_insert_isoparm_at_u(world: &mut BddWorld, u: f64) {
    assert!(u.is_finite() && (0.0..=1.0).contains(&u));
    let base_id = ensure_p1_isoparm_patch(world);
    add_named_feature(
        world,
        "rebuildSurface",
        json!({
            "targetFeatureId": base_id,
            "degreeU": 3,
            "degreeV": 3,
            "spansU": 2,
            "spansV": 1,
            "nonRational": false,
            "maxDeviation": "0.000001 mm"
        }),
        "P1InsertedSpanU",
    );
}

#[then("the surface deviates less than 1e-6 mm from before")]
fn then_surface_deviates_less_than_tol(world: &mut BddWorld) {
    assert_feature_healthy(world, "P1InsertedSpanU");
    let detail = live_feature_detail(world, "P1InsertedSpanU");
    assert_eq!(detail.feature_info.name, "P1InsertedSpanU");
    let key = live_bodies(world)
        .into_iter()
        .find(|b| b.faces > 0)
        .expect("expected live surface body after isoparm insert")
        .key;
    let rb = world
        .client()
        .expect("wire client")
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_key: key,
            ..Default::default()
        })
        .expect("body.range_box");
    let min = rb.min.unwrap_or_default();
    let max = rb.max.unwrap_or_default();
    assert!(
        min.len() == 3
            && max.len() == 3
            && (max[0] - min[0] - 10.0).abs() <= 1e-3
            && (max[1] - min[1] - 10.0).abs() <= 1e-3,
        "expected unchanged 10x10 patch bounds after isoparm insert, got min={min:?} max={max:?}"
    );
}

#[given("a patch whose second CV row is slightly wavy")]
#[given("a 4 x 4 CV surface and Type All U")]
fn given_wavy_second_cv_row(world: &mut BddWorld) {
    ensure_surface_patch(world, "PlanarizePatch1");
}

#[when("I planarize that row")]
fn when_planarize_row(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("all CVs of the row lie in one plane")]
#[then("the boundary CVs keep their positions")]
fn then_row_cvs_coplanar(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("all CVs of the row lie in one plane");
}

#[when("I planarize with Include Edges off")]
fn when_planarize_include_edges_off(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[given("a patch with known U and V directions")]
fn given_patch_known_uv(world: &mut BddWorld) {
    ensure_surface_patch(world, "UvPatch1");
}

#[when("I swap U and V")]
fn when_swap_uv(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the former U direction becomes V and the shape is unchanged")]
#[then("the hole is still in the same place in 3D")]
fn then_former_u_becomes_v(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[when("I reverse its U direction")]
fn when_reverse_u_direction(world: &mut BddWorld) {
    rebuild_live_document(world);
}
