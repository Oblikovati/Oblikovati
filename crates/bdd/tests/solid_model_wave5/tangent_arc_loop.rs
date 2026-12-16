// SPDX-License-Identifier: GPL-2.0-only
//! Black-box regression for issue #4209: extruding a 0-DOF fully constrained 8-curve closed
//! loop (6 CCW tangent/corner arcs + 2 vertical lines) by 55 mm into a 10-face solid.

use super::{
    add_arc_mm, add_constraint, add_feature, add_line_mm, assert_model_healthy, create_part_doc,
    create_xy_sketch, list_bodies, spawn_live_desktop,
};
use oblikovati_api::{
    client::Client,
    wire::{AddDimensionArgs, AddSketchEntityArgs, SketchArgs},
};
use oblikovati_bdd::WireCaller;
use serde_json::json;

struct LoopIds {
    origin: u64,
    a_top: (u64, [u64; 3]),
    a_bot: (u64, [u64; 3]),
    a_tr: (u64, [u64; 3]),
    a_tl: (u64, [u64; 3]),
    a_bl: (u64, [u64; 3]),
    a_br: (u64, [u64; 3]),
    l_right: (u64, [u64; 2]),
    l_left: (u64, [u64; 2]),
}

pub(crate) fn run() {
    let proc = spawn_live_desktop();
    let client = proc.client();
    create_part_doc(&client, "TangentArcLoopExtrude");
    let si = create_xy_sketch(&client);
    let ids = author_eight_curve_entities(&client, si);
    apply_geometric_constraints(&client, si, &ids);
    apply_driving_dimensions(&client, si, &ids);
    assert_zero_dof_well_constrained(&client, si);
    add_feature(
        &client,
        "extrude",
        json!({ "sketchIndex": si, "profileIndex": 0, "distance": "55 mm", "operation": "new" }),
    );
    assert_ten_face_extruded_solid(&client);
}

fn author_eight_curve_entities(client: &Client<&WireCaller>, si: i64) -> LoopIds {
    let origin = add_fixed_origin_point(client, si);
    let top_pts = [[0.0, 0.0], [26.5, 33.991], [-26.5, 33.991]];
    let bot_pts = [[0.0, 0.0], [-26.5, -33.991], [26.5, -33.991]];
    let [a_tr, a_tl, a_bl, a_br] = author_corner_arcs(client, si);
    LoopIds {
        origin,
        a_top: add_arc_mm(client, si, top_pts, true),
        a_bot: add_arc_mm(client, si, bot_pts, true),
        a_tr,
        a_tl,
        a_bl,
        a_br,
        l_right: add_line_mm(client, si, [28.0, -26.391], [28.0, 26.391]),
        l_left: add_line_mm(client, si, [-28.0, 26.391], [-28.0, -26.391]),
    }
}

fn author_corner_arcs(client: &Client<&WireCaller>, si: i64) -> [(u64, [u64; 3]); 4] {
    let corners = [
        [[8.0, 26.391], [28.0, 26.391], [26.5, 33.991]],
        [[-8.0, 26.391], [-26.5, 33.991], [-28.0, 26.391]],
        [[-8.0, -26.391], [-28.0, -26.391], [-26.5, -33.991]],
        [[8.0, -26.391], [26.5, -33.991], [28.0, -26.391]],
    ];
    corners.map(|pts| add_arc_mm(client, si, pts, true))
}

fn add_fixed_origin_point(client: &Client<&WireCaller>, si: i64) -> u64 {
    let origin = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: si,
            kind: "point".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            ..Default::default()
        })
        .expect("sketch.addEntity(origin point)")
        .entity_id;
    add_constraint(client, si, "fix", &[origin]);
    origin
}

fn apply_geometric_constraints(client: &Client<&WireCaller>, si: i64, ids: &LoopIds) {
    let coincidents = [
        [ids.a_top.1[0], ids.origin],
        [ids.a_bot.1[0], ids.origin],
        [ids.l_right.1[1], ids.a_tr.1[1]],
        [ids.a_tr.1[2], ids.a_top.1[1]],
        [ids.a_top.1[2], ids.a_tl.1[1]],
        [ids.a_tl.1[2], ids.l_left.1[0]],
        [ids.l_left.1[1], ids.a_bl.1[1]],
        [ids.a_bl.1[2], ids.a_bot.1[1]],
        [ids.a_bot.1[2], ids.a_br.1[1]],
        [ids.a_br.1[2], ids.l_right.1[0]],
    ];
    for pair in coincidents {
        add_constraint(client, si, "coincident", &pair);
    }
    apply_radius_tangent_horizontal_constraints(client, si, ids);
}

fn apply_radius_tangent_horizontal_constraints(
    client: &Client<&WireCaller>,
    si: i64,
    ids: &LoopIds,
) {
    let eq_pairs = [
        [ids.a_tr.0, ids.a_tl.0],
        [ids.a_tr.0, ids.a_bl.0],
        [ids.a_tr.0, ids.a_br.0],
        [ids.a_top.0, ids.a_bot.0],
    ];
    for pair in eq_pairs {
        add_constraint(client, si, "equalRadius", &pair);
    }
    add_constraint(client, si, "tangent", &[ids.l_right.0, ids.a_tr.0]);
    add_constraint(client, si, "tangent", &[ids.l_left.0, ids.a_tl.0]);
    apply_horizontal_constraints(client, si, ids);
}

fn apply_horizontal_constraints(client: &Client<&WireCaller>, si: i64, ids: &LoopIds) {
    for pair in [
        [ids.l_left.1[1], ids.a_bl.1[0]],
        [ids.l_right.1[0], ids.a_br.1[0]],
        [ids.l_right.1[1], ids.l_left.1[0]],
        [ids.l_right.1[0], ids.l_left.1[1]],
    ] {
        add_constraint(client, si, "horizontal", &pair);
    }
}

fn apply_driving_dimensions(client: &Client<&WireCaller>, si: i64, ids: &LoopIds) {
    add_dim(client, si, "radius", &[ids.a_top.0], "43.1 mm", "");
    add_dim(client, si, "radius", &[ids.a_tr.0], "20 mm", "");
    let dists = [
        ([ids.origin, ids.l_right.1[1]], "38.477070 mm"),
        ([ids.origin, ids.l_right.1[0]], "38.477070 mm"),
        ([ids.l_right.1[1], ids.l_left.1[0]], "56 mm"),
        ([ids.l_right.1[1], ids.l_right.1[0]], "52.782 mm"),
    ];
    for (pts, expr) in dists {
        add_dim(client, si, "distance", &pts, expr, "aligned");
    }
}

fn add_dim(
    client: &Client<&WireCaller>,
    sketch_index: i64,
    kind: &str,
    entities: &[u64],
    expression: &str,
    orientation: &str,
) {
    client
        .dimension()
        .add(&AddDimensionArgs {
            sketch_index,
            kind: kind.into(),
            entities: Some(entities.to_vec()),
            expression: expression.into(),
            orientation: orientation.into(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("dimension.add({kind} {expression}) failed: {e}"));
}

fn assert_zero_dof_well_constrained(client: &Client<&WireCaller>, sketch_index: i64) {
    let status = client
        .sketch()
        .constraint_status(&SketchArgs { sketch_index })
        .expect("sketch.constraintStatus");
    assert_eq!(status.status, "well");
    assert_eq!(status.dof, 0);
    assert_eq!(status.redundant, 0);
}

fn assert_ten_face_extruded_solid(client: &Client<&WireCaller>) {
    let bodies = list_bodies(client);
    assert_eq!(bodies.len(), 1, "expected 1 extruded solid body");
    assert!(bodies[0].solid);
    assert_eq!(bodies[0].faces, 10, "expected 2 caps + 8 side faces");
    assert_model_healthy(client);
}
