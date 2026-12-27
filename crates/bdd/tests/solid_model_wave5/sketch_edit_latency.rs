// SPDX-License-Identifier: GPL-2.0-only
//! Black-box regression for issue #4210: editing an unrelated/unused sketch after three boolean
//! solid features (cylinder + 8-curve join + 8-curve cut) must stay within latency budget and
//! preserve solid body identity without corrupting or rebuilding the solid.

use super::{
    add_arc_mm, add_circle_mm, add_constraint, add_feature, add_line_mm, assert_model_healthy,
    body_volume_mm3, create_part_doc, create_xy_sketch, frame_origin_mm, list_bodies,
    spawn_live_desktop,
};
use oblikovati_api::{
    client::Client,
    wire::{CreateSketchArgs, CreateWorkPlaneArgs},
};
use oblikovati_bdd::WireCaller;
use serde_json::json;
use std::time::Instant;

const VOLUME_TOL_MM3: f64 = 1.0e-3; // tol:metric

enum Seg {
    Arc([[f64; 2]; 3], bool),
    Line([f64; 2], [f64; 2]),
}

const S3_SEGS: &[Seg] = &[
    Seg::Arc([[0.0, 0.0], [26.5, 33.990587], [-26.5, 33.990587]], true),
    Seg::Arc(
        [[8.0, 26.391245], [28.0, 26.391245], [26.5, 33.990587]],
        true,
    ),
    Seg::Arc(
        [[-8.0, 26.391245], [-28.0, 26.391245], [-26.5, 33.990587]],
        false,
    ),
    Seg::Arc(
        [[-8.0, -26.391245], [-28.0, -26.391245], [-26.5, -33.990587]],
        true,
    ),
    Seg::Arc(
        [[8.0, -26.391245], [28.0, -26.391245], [26.5, -33.990587]],
        false,
    ),
    Seg::Arc([[0.0, 0.0], [26.5, -33.990587], [-26.5, -33.990587]], false),
    Seg::Line([28.0, -26.391245], [28.0, 26.391245]),
    Seg::Line([-28.0, -26.391245], [-28.0, 26.391245]),
];

const S4_SEGS: &[Seg] = &[
    Seg::Arc(
        [
            [-8.0, -26.391245],
            [-25.5, -26.391245],
            [-24.424534, -32.431499],
        ],
        true,
    ),
    Seg::Arc(
        [
            [0.0, 0.0],
            [-24.424534, -32.431499],
            [24.424534, -32.431499],
        ],
        true,
    ),
    Seg::Arc(
        [
            [8.0, -26.391245],
            [24.424534, -32.431499],
            [25.5, -26.391245],
        ],
        true,
    ),
    Seg::Arc(
        [[8.0, 26.391245], [25.5, 26.391245], [24.424534, 32.431499]],
        true,
    ),
    Seg::Arc(
        [[0.0, 0.0], [24.424534, 32.431499], [-24.424534, 32.431499]],
        true,
    ),
    Seg::Arc(
        [
            [-8.0, 26.391245],
            [-24.424534, 32.431499],
            [-25.5, 26.391245],
        ],
        true,
    ),
    Seg::Line([-25.5, 26.391245], [-25.5, -26.391245]),
    Seg::Line([25.5, -26.391245], [25.5, 26.391245]),
];

pub(crate) fn run() {
    let proc = spawn_live_desktop();
    let client = proc.client();
    create_part_doc(&client, "ThreeFeatureSketchEditLatency");
    build_three_boolean_solid_features(&client);
    let before_body = primary_solid_snapshot(&client);
    let max_line_s = measure_four_unused_sketch_lines(&client);
    let after_body = primary_solid_snapshot(&client);
    assert_eq!(after_body.0, before_body.0, "solid reference key changed");
    assert_eq!(after_body.1, before_body.1, "solid face/edge count changed");
    assert!((after_body.2 - before_body.2).abs() <= VOLUME_TOL_MM3);
    assert_within_latency_budget(max_line_s);
    assert_model_healthy(&client);
}

fn build_three_boolean_solid_features(client: &Client<&WireCaller>) {
    let s1 = create_xy_sketch(client);
    add_circle_mm(client, s1, [0.0, 0.0], "43.1 mm");
    extrude_profile(client, s1, "23 mm", "new", "positive");
    let s3 = author_profile_sketch(client, [0.0, 0.0, 23.0], S3_SEGS);
    extrude_profile(client, s3, "32 mm", "join", "negative");
    let s4 = author_profile_sketch(client, [0.0, 0.0, 55.0], S4_SEGS);
    extrude_profile(client, s4, "8 mm", "cut", "negative");
}

fn extrude_profile(client: &Client<&WireCaller>, sk: i64, dist: &str, op: &str, dir: &str) {
    let params = json!({
        "sketchIndex": sk, "profileIndex": 0, "distance": dist, "operation": op, "direction": dir
    });
    add_feature(client, "extrude", params);
}

fn author_profile_sketch(client: &Client<&WireCaller>, origin_mm: [f64; 3], segs: &[Seg]) -> i64 {
    let si = create_fixed_frame_sketch(client, origin_mm);
    let mut nodes: Vec<([f64; 2], Vec<u64>)> = Vec::new();
    for seg in segs {
        add_seg_and_collect_nodes(client, si, seg, &mut nodes);
    }
    weld_coincident_nodes(client, si, &nodes);
    si
}

fn create_fixed_frame_sketch(client: &Client<&WireCaller>, origin_mm: [f64; 3]) -> i64 {
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: frame_origin_mm(origin_mm),
            x_axis: Some(vec![1.0, 0.0, 0.0]),
            y_axis: Some(vec![0.0, -1.0, 0.0]),
            ..Default::default()
        })
        .expect("workPlanes.create(fixed-frame)");
    client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .expect("sketch.create(workPlane)")
        .sketch_index
}

fn add_seg_and_collect_nodes(
    client: &Client<&WireCaller>,
    si: i64,
    seg: &Seg,
    nodes: &mut Vec<([f64; 2], Vec<u64>)>,
) {
    match *seg {
        Seg::Line(start, end) => {
            let (_, [p0, p1]) = add_line_mm(client, si, start, end);
            record_node(nodes, p0, start);
            record_node(nodes, p1, end);
        }
        Seg::Arc(pts, ccw) => {
            let (_, [c, s, e]) = add_arc_mm(client, si, pts, ccw);
            record_node(nodes, c, pts[0]);
            record_node(nodes, s, pts[1]);
            record_node(nodes, e, pts[2]);
        }
    }
}

fn record_node(nodes: &mut Vec<([f64; 2], Vec<u64>)>, pid: u64, xy: [f64; 2]) {
    if let Some((_, ids)) = nodes
        .iter_mut()
        .find(|(pos, _)| (pos[0] - xy[0]).abs() < 1e-4 && (pos[1] - xy[1]).abs() < 1e-4)
    {
        ids.push(pid);
    } else {
        nodes.push((xy, vec![pid]));
    }
}

fn weld_coincident_nodes(client: &Client<&WireCaller>, si: i64, nodes: &[([f64; 2], Vec<u64>)]) {
    for (_, ids) in nodes {
        weld_node_group(client, si, ids);
    }
}

fn weld_node_group(client: &Client<&WireCaller>, si: i64, ids: &[u64]) {
    for &other in ids.iter().skip(1) {
        add_constraint(client, si, "coincident", &[ids[0], other]);
    }
}

fn measure_four_unused_sketch_lines(client: &Client<&WireCaller>) -> f64 {
    let unused_si = create_xy_sketch(client);
    let mut max_s = 0.0_f64;
    for i in 0..4 {
        let end = [((i + 1) * 10) as f64, 10.0];
        let started = Instant::now();
        let _ = add_line_mm(client, unused_si, [0.0, 0.0], end);
        max_s = max_s.max(started.elapsed().as_secs_f64());
    }
    max_s
}

fn primary_solid_snapshot(client: &Client<&WireCaller>) -> (String, (i64, i64), f64) {
    let bodies = list_bodies(client);
    assert_eq!(bodies.len(), 1, "expected 1 merged boolean solid");
    assert!(bodies[0].solid);
    (
        bodies[0].key.clone(),
        (bodies[0].faces, bodies[0].edges),
        body_volume_mm3(client),
    )
}

fn assert_within_latency_budget(max_s: f64) {
    let budget = if cfg!(debug_assertions) { 0.5 } else { 0.2 };
    assert!(
        max_s < budget,
        "unrelated sketch line edit took {max_s:.3}s, exceeding {budget:.3}s budget"
    );
}
