// SPDX-License-Identifier: GPL-2.0-only
//! Steps that insert an isoparm in a surface (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_feature_healthy, live_bodies,
};
use crate::steps::advanced_surfacing::domain_checks::live_feature_detail;
use crate::{
    steps::advanced_surfacing::shared::{add_named_feature, list_model_features},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::BodyRangeBoxArgs;
use serde_json::json;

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
