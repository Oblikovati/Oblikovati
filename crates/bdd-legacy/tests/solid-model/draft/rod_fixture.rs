// SPDX-License-Identifier: GPL-2.0-only
//! 3-feature connecting-rod solid builder for draft-13 native BDD verification (#4233).
use super::super::super::*;
use oblikovati_api::{
    client::Client,
    json::JsonValue,
    wire::{
        AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs,
        CreateWorkPlaneArgs,
    },
};
use serde_json::json;

enum RodSeg {
    Line([f64; 2], [f64; 2]),
    Arc([f64; 2], [f64; 2], [f64; 2]),
}

fn add_rod_sketch(world: &mut ApplicationWorld, segs: &[RodSeg]) -> i64 {
    let client = Client::new(world.app().owner.document_host());
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "fixed-frame".into(),
            origin: Some(vec![0.0, 0.0, 0.0]),
            x_axis: Some(vec![0.0, 1.0, 0.0]),
            y_axis: Some(vec![0.0, 0.0, -1.0]),
            ..Default::default()
        })
        .expect("create connecting-rod work plane");
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .expect("create connecting-rod sketch");
    let mut nodes: Vec<([f64; 2], Vec<u64>)> = Vec::new();
    let mut keep = |pid: u64, xy: [f64; 2]| {
        if let Some((_, ids)) = nodes
            .iter_mut()
            .find(|(pos, _)| (pos[0] - xy[0]).abs() < 1e-5 && (pos[1] - xy[1]).abs() < 1e-5)
        {
            ids.push(pid);
        } else {
            nodes.push((xy, vec![pid]));
        }
    };
    for seg in segs {
        match *seg {
            RodSeg::Line(p, q) => {
                let r = client
                    .sketch()
                    .add_entity(&AddSketchEntityArgs {
                        sketch_index: sk.sketch_index,
                        kind: "polyline".into(),
                        points: Some(vec![Some(p.to_vec()), Some(q.to_vec())]),
                        ..Default::default()
                    })
                    .expect("add rod line");
                if let Some(ids) = r.point_i_ds {
                    keep(ids[0], p);
                    keep(ids[1], q);
                }
            }
            RodSeg::Arc(c0, p, q) => {
                let r = client
                    .sketch()
                    .add_entity(&AddSketchEntityArgs {
                        sketch_index: sk.sketch_index,
                        kind: "arc".into(),
                        variant: "centerStartEnd".into(),
                        points: Some(vec![Some(c0.to_vec()), Some(p.to_vec()), Some(q.to_vec())]),
                        ccw: true,
                        ..Default::default()
                    })
                    .expect("add rod arc");
                if let Some(ids) = r.point_i_ds {
                    keep(ids[0], c0);
                    keep(ids[1], p);
                    keep(ids[2], q);
                }
            }
        }
    }
    for (_, ids) in nodes {
        for &other in &ids[1..] {
            client
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: sk.sketch_index,
                    kind: "coincident".into(),
                    entities: Some(vec![ids[0], other]),
                    ..Default::default()
                })
                .expect("add rod coincident constraint");
        }
    }
    sk.sketch_index
}

pub(super) fn build_connecting_rod_3_features(world: &mut ApplicationWorld) {
    use RodSeg::{Arc as A, Line as L};
    let s1 = add_rod_sketch(
        world,
        &[
            A(
                [62.391293, 113.039673],
                [15.834015, 132.411642],
                [12.0, 111.15],
            ),
            L([12.0, 111.15], [13.5, 71.15]),
            A([80.027701, 73.644789], [13.5, 71.15], [42.0, 19.0]),
            L([42.0, -28.0], [42.0, 19.0]),
            L([27.5, -28.0], [42.0, -28.0]),
            A([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            L([-27.5, -28.0], [-42.0, -28.0]),
            L([-42.0, -28.0], [-42.0, 19.0]),
            A([-80.027701, 73.644789], [-42.0, 19.0], [-13.5, 71.15]),
            L([-12.0, 111.15], [-13.5, 71.15]),
            A(
                [-62.391293, 113.039673],
                [-12.0, 111.15],
                [-15.834015, 132.411642],
            ),
            A(
                [0.0, 139.0],
                [15.834015, 132.411642],
                [-15.834015, 132.411642],
            ),
        ],
    );
    let s2 = add_rod_sketch(
        world,
        &[
            A([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            L([27.5, -28.0], [42.0, -28.0]),
            L([42.0, -28.0], [42.0, 19.0]),
            A([80.027701, 73.644789], [36.815847, 23.0], [42.0, 19.0]),
            L([-36.815847, 23.0], [36.815847, 23.0]),
            A([-80.027701, 73.644789], [-42.0, 19.0], [-36.815847, 23.0]),
            L([-42.0, 19.0], [-42.0, -28.0]),
            L([-27.5, -28.0], [-42.0, -28.0]),
        ],
    );
    let s3 = add_rod_sketch(
        world,
        &[
            A([80.027701, 73.644789], [29.869298, 29.869298], [42.0, 19.0]),
            L([42.0, -28.0], [42.0, 19.0]),
            L([27.5, -28.0], [42.0, -28.0]),
            A([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            L([-27.5, -28.0], [-42.0, -28.0]),
            L([-42.0, -28.0], [-42.0, 19.0]),
            A(
                [-80.027701, 73.644789],
                [-42.0, 19.0],
                [-29.869298, 29.869298],
            ),
            L([0.0, 0.0], [-29.869298, 29.869298]),
            L([0.0, 0.0], [29.869298, 29.869298]),
        ],
    );
    let client = Client::new(world.app().owner.document_host());
    for (sk, dist, op, taper) in [
        (s1, "3.5 mm", "new", None),
        (s2, "8.0 mm", "join", None),
        (s3, "19.4 mm", "join", Some("-4 deg")),
    ] {
        let mut args = json!({
            "sketchIndex": sk,
            "profileIndex": 0,
            "extent": "mid-plane",
            "distance": dist,
            "operation": op,
            "direction": "positive",
        });
        if let Some(t) = taper {
            args["taper"] = json!(t);
        }
        client
            .features()
            .add(&AddFeatureArgs {
                kind: "extrude".into(),
                args: JsonValue(Some(args)),
            })
            .expect("extrude connecting-rod feature");
    }
    world.pump(Vec::new());
}
