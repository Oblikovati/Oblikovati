// SPDX-License-Identifier: GPL-2.0-only
//! Host integration tests for 6-sided `fillSurface` exact `G0` + multi-edge `G1` continuity
//! and associative parent-edit replay on `fillSurface` (#4251).

use super::{
    add_ok, call, closest_pt_dist, dome_wall_network, dome_z, eval_last_surface_center_z, fill_dto,
    last_body_key, net_u, normal_angle_at_point_deg, pt_row, with_part_host,
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use serde_json::json;

#[test]
fn surfacing_f04_six_sided_fill_and_associative_replay() {
    with_part_host("FillSixSidedAndReplay", |host| {
        let specs = [
            (0.0, 3.0, -6.0, 0.0, [1.5, 0.0, dome_z(1.5, 0.0)]),
            (3.0, 6.0, -6.0, 0.0, [4.5, 0.0, dome_z(4.5, 0.0)]),
            (6.0, 12.0, 0.0, 6.0, [6.0, 3.0, dome_z(6.0, 3.0)]),
            (3.0, 6.0, 6.0, 12.0, [4.5, 6.0, dome_z(4.5, 6.0)]),
            (0.0, 3.0, 6.0, 12.0, [1.5, 6.0, dome_z(1.5, 6.0)]),
            (-6.0, 0.0, 0.0, 6.0, [0.0, 3.0, dome_z(0.0, 3.0)]),
        ];
        let walls: Vec<_> = specs
            .into_iter()
            .map(|(x0, x1, y0, y1, pt)| {
                add_ok(host, &dome_wall_network(x0, x1, y0, y1));
                (last_body_key(host), pt)
            })
            .collect();
        add_ok(host, &fill_dto("g1", 6));
        let fill_key = last_body_key(host);
        for (wk, pt) in &walls {
            let gap = closest_pt_dist(host, &fill_key, *pt);
            assert!(gap < 1e-4, "G0 miss at {pt:?}: gap={gap}");
            let ang = normal_angle_at_point_deg(host, wk, &fill_key, *pt);
            assert!(ang < 1.0, "6-sided G1 failed at {pt:?}: {ang} deg");
        }
        for corner in [[3.0, 0.0, dome_z(3.0, 0.0)], [3.0, 6.0, dome_z(3.0, 6.0)]] {
            let gap = closest_pt_dist(host, &fill_key, corner);
            assert!(gap < 1e-4, "corner G0 miss at {corner:?}: gap={gap}");
        }
    });
    with_part_host("FillAssociativeReplay", |host| {
        let wall2 = |x0, x1, y0, y1| {
            net_u(vec![
                pt_row(&[[x0, y0, 0.0], [x1, y0, 0.0]]),
                pt_row(&[[x0, y1, 0.0], [x1, y1, 0.0]]),
            ])
        };
        let w0 = add_ok(host, &wall2(0.0, 6.0, -4.0, 0.0));
        let (w0_id, w0_key) = (w0["id"].as_u64().unwrap(), last_body_key(host));
        add_ok(host, &wall2(6.0, 10.0, 0.0, 6.0));
        add_ok(host, &wall2(0.0, 6.0, 6.0, 10.0));
        add_ok(host, &wall2(-4.0, 0.0, 0.0, 6.0));
        add_ok(host, &fill_dto("g1", 4));
        let z0 = eval_last_surface_center_z(host);
        call(
            host,
            METHOD_FEATURES_EDIT,
            json!({ "id": w0_id, "scalars": [{ "index": 0, "value": "5.0" }] }),
        );
        let z1 = eval_last_surface_center_z(host);
        let fill_key = last_body_key(host);
        let ang = normal_angle_at_point_deg(host, &w0_key, &fill_key, [3.0, 0.0, 0.0]);
        assert!(
            (z1 - z0).abs() > 0.1 && ang < 5.0,
            "fillSurface must replay on parent edit: z0={z0}, z1={z1}, ang={ang}"
        );
    });
}
