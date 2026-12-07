// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD binding for `extrusion-taper-through-all`.
use super::super::ApplicationWorld;
use super::priority_helpers::{
    add_circle, add_extrude_json, assert_model_healthy, body_volume_mm3, create_offset_plane,
    create_sketch_on_plane, create_sketch_on_work_plane, new_metric_part,
};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, wire::AddFeatureArgs};
use serde_json::json;
use std::cell::RefCell;

thread_local! {
    static THROUGH_ALL_OUTCOME: RefCell<Option<Result<f64, String>>> = const { RefCell::new(None) };
}

const BASE_CYLINDER_VOL_MM3: f64 = std::f64::consts::PI * 6.0 * 6.0 * 10.0;

#[given("a part whose end face carries a circle sketch of radius 2.7 mm")]
fn part_with_end_face_circle_2_7mm(world: &mut ApplicationWorld) {
    THROUGH_ALL_OUTCOME.with(|cell| *cell.borrow_mut() = None);
    new_metric_part(world);
    let sk_base = create_sketch_on_plane(world, "XY");
    add_circle(world, sk_base, [0.0, 0.0], 6.0);
    add_extrude_json(
        world,
        json!({
            "sketchIndex": sk_base,
            "profileIndex": 0,
            "distance": "10 mm",
            "operation": "new",
        }),
    );
    let wp_end = create_offset_plane(world, "XY", 10.0);
    let sk_cut = create_sketch_on_work_plane(world, wp_end);
    add_circle(world, sk_cut, [0.0, 0.0], 2.7);
    world.pump(Vec::new());
}

#[when("a cut with extent through-all and a taper of 60 deg is added through the bridge")]
fn add_tapered_through_all_cut_through_bridge(world: &mut ApplicationWorld) {
    let client = Client::new(world.app().owner.document_host());
    let outcome = client
        .features()
        .add(&AddFeatureArgs {
            kind: "extrude".into(),
            args: serde_json::from_value(json!({
                "sketchIndex": 1,
                "profileIndex": 0,
                "operation": "cut",
                "direction": "negative",
                "extent": "through-all",
                "taper": "-60 deg",
            }))
            .expect("encode extrude args"),
        })
        .map_err(|err| err.to_string());
    world.pump(Vec::new());
    let recorded = outcome.map(|_| body_volume_mm3(world, 0));
    THROUGH_ALL_OUTCOME.with(|cell| *cell.borrow_mut() = Some(recorded));
}

#[then(
    "the cut is created as in SolidWorks, where a draft is allowed with the Through All end condition"
)]
fn assert_tapered_through_all_cut_created(world: &mut ApplicationWorld) {
    let outcome = THROUGH_ALL_OUTCOME
        .with(|cell| cell.borrow().clone())
        .expect("expected recorded through-all cut outcome");
    let remaining_mm3 = outcome.expect("expected through-all tapered cut to succeed");
    assert_model_healthy(world);
    let removed_mm3 = BASE_CYLINDER_VOL_MM3 - remaining_mm3;
    let r = 2.7_f64;
    let h_apex = r / 60.0_f64.to_radians().tan();
    let expected_mm3 = std::f64::consts::PI * r * r * h_apex / 3.0;
    let rel_err = (removed_mm3 - expected_mm3).abs() / expected_mm3;
    assert!(
        rel_err < 1e-3,
        "through-all 60 deg tapered cut removed {removed_mm3:.4} mm^3, expected {expected_mm3:.4} mm^3"
    );
}

#[then("the error \"Extrude Taper A requires a distance extent\" is not raised")]
fn assert_no_taper_distance_extent_error(_world: &mut ApplicationWorld) {
    let outcome = THROUGH_ALL_OUTCOME
        .with(|cell| cell.borrow().clone())
        .expect("expected recorded through-all cut outcome");
    if let Err(err) = outcome {
        assert!(
            !err.contains("Extrude Taper A requires a distance extent"),
            "unexpected distance-extent error: {err}"
        );
        panic!("tapered through-all cut failed with unexpected error: {err}");
    }
}
