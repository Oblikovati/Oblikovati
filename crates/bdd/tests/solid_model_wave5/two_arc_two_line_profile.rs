// SPDX-License-Identifier: GPL-2.0-only
//! Black-box regression for issue #4212: extruding a closed two-arc, two-line profile on a
//! tilted fixed-frame work plane across Cut+, Cut-, Join, and New Solid operations.

use super::{
    add_arc_mm, add_circle_mm, add_constraint, add_feature, add_line_mm, assert_model_healthy,
    create_part_doc, create_xy_sketch, frame_origin_mm, list_bodies, spawn_live_desktop,
};
use oblikovati_api::{
    client::Client,
    wire::{CreateSketchArgs, CreateWorkPlaneArgs, SketchArgs},
};
use oblikovati_bdd::WireCaller;
use serde_json::json;

const ORIGIN_MM: [f64; 3] = [
    -5.691_894_966_666_89e-17,
    -0.3947300232920622,
    -1.3205652381991434,
];
const X_AXIS: [f64; 3] = [-1.0, -4.129655938309494e-17, 1.2343950435497456e-17];
const Y_AXIS: [f64; 3] = [
    -4.310195969135864e-17,
    0.9581132662832115,
    -0.2863895406122855,
];
const PROFILE_AREA_TOL_CM2: f64 = 0.05; // tol:metric

pub(crate) fn run() {
    let proc = spawn_live_desktop();
    let client = proc.client();
    create_part_doc(&client, "TwoArcTwoLineTiltedExtrude");
    author_base_cylinder(&client);
    let si = author_tilted_two_arc_two_line_sketch(&client);
    assert_single_closed_profile(&client, si);
    extrude_all_four_operations(&client, si);
    assert_two_solids_and_healthy_features(&client);
}

fn author_base_cylinder(client: &Client<&WireCaller>) {
    let base_sk = create_xy_sketch(client);
    add_circle_mm(client, base_sk, [0.0, 0.0], "43.1 mm");
    add_feature(
        client,
        "extrude",
        json!({ "sketchIndex": base_sk, "profileIndex": 0, "distance": "55 mm", "operation": "new" }),
    );
}

fn author_tilted_two_arc_two_line_sketch(client: &Client<&WireCaller>) -> i64 {
    let si = create_tilted_sketch(client);
    let r_pts = [[18.5, -12.5], [2.75, -22.205024], [18.5, 6.0]];
    let l_pts = [[-18.5, -12.5], [-2.75, -22.205024], [-18.5, 6.0]];
    let (_, [_, a1_s, a1_e]) = add_arc_mm(client, si, r_pts, true);
    let (_, [_, a2_s, a2_e]) = add_arc_mm(client, si, l_pts, false);
    let (_, [l1_s, l1_e]) = add_line_mm(client, si, [-2.75, -22.205024], [2.75, -22.205024]);
    let (_, [l2_s, l2_e]) = add_line_mm(client, si, [-18.5, 6.0], [18.5, 6.0]);
    for pair in [[a1_s, l1_e], [a1_e, l2_e], [a2_s, l1_s], [a2_e, l2_s]] {
        add_constraint(client, si, "coincident", &pair);
    }
    si
}

fn create_tilted_sketch(client: &Client<&WireCaller>) -> i64 {
    let wp_args = CreateWorkPlaneArgs {
        kind: "fixed-frame".into(),
        origin: frame_origin_mm(ORIGIN_MM),
        x_axis: Some(X_AXIS.to_vec()),
        y_axis: Some(Y_AXIS.to_vec()),
        ..Default::default()
    };
    let wp = client.work_planes().create(&wp_args).expect("workPlane");
    let sk_args = CreateSketchArgs {
        work_plane_index: Some(Box::new(wp.index)),
        ..Default::default()
    };
    let sk = client.sketch().create(&sk_args).expect("sketch");
    assert_eq!(sk.sketch_index, 1);
    sk.sketch_index
}

fn assert_single_closed_profile(client: &Client<&WireCaller>, sketch_index: i64) {
    let profiles = client
        .sketch()
        .profiles(&SketchArgs { sketch_index })
        .expect("sketch.profiles")
        .profiles
        .unwrap_or_default();
    assert_eq!(profiles.len(), 1, "expected 1 profile, got {profiles:?}");
    assert!(profiles[0].closed);
    assert!((profiles[0].area - 23.15).abs() < PROFILE_AREA_TOL_CM2);
}

fn extrude_all_four_operations(client: &Client<&WireCaller>, sketch_index: i64) {
    for (operation, direction) in [
        ("cut", "positive"),
        ("cut", "negative"),
        ("join", "positive"),
        ("new", "positive"),
    ] {
        add_feature(
            client,
            "extrude",
            json!({
                "sketchIndex": sketch_index,
                "profileIndex": 0,
                "distance": "18.8 mm",
                "operation": operation,
                "direction": direction,
            }),
        );
    }
}

fn assert_two_solids_and_healthy_features(client: &Client<&WireCaller>) {
    let tree = client.model().tree().expect("model.tree");
    let feat_count = tree.features.unwrap_or_default().len();
    assert!(
        feat_count >= 5,
        "expected base + 4 extrudes, got {feat_count}"
    );
    let bodies = list_bodies(client);
    assert_eq!(bodies.len(), 2, "expected base solid + New Solid body");
    assert!(bodies.iter().all(|b| b.solid));
    assert_model_healthy(client);
}
