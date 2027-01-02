// SPDX-License-Identifier: GPL-2.0-only
//! Connecting-rod 3-feature solid fixture and 60-degree flank draft via the automation bridge
//! (`solid-model/draft` scenario `draft-13`, #4232, #4432).

use crate::{
    mm_point,
    steps::part::{
        patterns_work_group::{
            ops::{body_volume_cm3, face_keys, planar_faces},
            pattern_extended::create_sketch,
        },
        shared::add_feature_wire,
        shared_fixtures::new_part,
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::GEO_CONSTRAINT_COINCIDENT,
    wire::{AddConstraintArgs, AddSketchEntityArgs, FaceFacetsArgs},
};
use serde_json::json;

enum Seg {
    Line([f64; 2], [f64; 2]),
    Arc([f64; 2], [f64; 2], [f64; 2], bool),
}

fn ln(p: [f64; 2], q: [f64; 2]) -> Seg {
    Seg::Line(p, q)
}

fn arc(center: [f64; 2], start: [f64; 2], end: [f64; 2]) -> Seg {
    Seg::Arc(center, start, end, true)
}

fn arc_cw(center: [f64; 2], start: [f64; 2], end: [f64; 2]) -> Seg {
    Seg::Arc(center, start, end, false)
}

fn snap_arc_end(c: [f64; 2], p: [f64; 2], q: [f64; 2]) -> [f64; 2] {
    let r = (p[0] - c[0]).hypot(p[1] - c[1]);
    let (dx, dy) = (q[0] - c[0], q[1] - c[1]);
    let len = dx.hypot(dy);
    if len < 1e-12 {
        return q;
    }
    [c[0] + r * dx / len, c[1] + r * dy / len]
}

fn add_segments(world: &BddWorld, sid: i64, segs: &[Seg]) {
    let snapped: Vec<([f64; 2], [f64; 2])> = segs
        .iter()
        .filter_map(|seg| match *seg {
            Seg::Arc(c, p, q, _) => Some((q, snap_arc_end(c, p, q))),
            Seg::Line(..) => None,
        })
        .collect();
    let resolve = |pt: [f64; 2]| -> [f64; 2] {
        snapped
            .iter()
            .find(|(orig, _)| (orig[0] - pt[0]).hypot(orig[1] - pt[1]) < 1e-4)
            .map_or(pt, |(_, s)| *s)
    };
    let client = world.client().expect("wire client");
    let mut seen_pts: Vec<([f64; 2], u64)> = Vec::new();
    for seg in segs {
        let (args, end_coords) = match *seg {
            Seg::Line(p, q) => {
                let (p, q) = (resolve(p), resolve(q));
                (
                    AddSketchEntityArgs {
                        sketch_index: sid,
                        kind: "line".into(),
                        points: Some(vec![mm_point(p), mm_point(q)]),
                        ..Default::default()
                    },
                    vec![(0usize, p), (1usize, q)],
                )
            }
            Seg::Arc(c, p, q, ccw) => {
                let p = resolve(p);
                let q = snap_arc_end(c, p, q);
                (
                    AddSketchEntityArgs {
                        sketch_index: sid,
                        kind: "arc".into(),
                        points: Some(vec![mm_point(c), mm_point(p), mm_point(q)]),
                        ccw,
                        ..Default::default()
                    },
                    vec![(1usize, p), (2usize, q)],
                )
            }
        };
        let res = client
            .sketch()
            .add_entity(&args)
            .expect("sketch.add_entity");
        let ids = res.point_i_ds.unwrap_or_default();
        for (idx, coord) in end_coords {
            let Some(&pid) = ids.get(idx) else {
                continue;
            };
            if let Some(&(_, prev)) = seen_pts
                .iter()
                .find(|(c, _)| (c[0] - coord[0]).hypot(c[1] - coord[1]) < 1e-4)
            {
                if prev != pid {
                    client
                        .constrain()
                        .add(&AddConstraintArgs {
                            sketch_index: sid,
                            kind: GEO_CONSTRAINT_COINCIDENT.0.into(),
                            entities: Some(vec![prev, pid]),
                            ..Default::default()
                        })
                        .expect("constrain.add(coincident)");
                }
            } else {
                seen_pts.push((coord, pid));
            }
        }
    }
}

fn add_sym_extrude(
    world: &mut BddWorld,
    sid: i64,
    distance: &str,
    join: bool,
    taper: Option<&str>,
) {
    let mut args = json!({
        "sketchIndex": sid,
        "distance": distance,
        "direction": "symmetric",
    });
    if join {
        args["operation"] = json!("join");
    }
    if let Some(t) = taper {
        args["taper"] = json!(t);
    }
    add_feature_wire(world, "extrude", args);
}

/// Build the 3-feature connecting rod solid (`Estrusione1`, `Estrusione2`, `Estrusione3`) on the
/// YZ origin plane with -4 degree tapered flanks (`volume ≈ 95.776 cm3`).
pub(super) fn build_connecting_rod_solid(world: &mut BddWorld) {
    new_part(world);
    let s1 = create_sketch(world, "yz");
    add_segments(
        world,
        s1,
        &[
            arc(
                [62.391293, 113.039673],
                [15.834015, 132.411642],
                [12.0, 111.15],
            ),
            ln([12.0, 111.15], [13.5, 71.15]),
            arc([80.027701, 73.644789], [13.5, 71.15], [42.0, 19.0]),
            ln([42.0, -28.0], [42.0, 19.0]),
            ln([27.5, -28.0], [42.0, -28.0]),
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            ln([-27.5, -28.0], [-42.0, -28.0]),
            ln([-42.0, -28.0], [-42.0, 19.0]),
            arc([-80.027701, 73.644789], [-42.0, 19.0], [-13.5, 71.15]),
            ln([-12.0, 111.15], [-13.5, 71.15]),
            arc_cw(
                [-62.391293, 113.039673],
                [-15.834015, 132.411642],
                [-12.0, 111.15],
            ),
            arc(
                [0.0, 139.0],
                [15.834015, 132.411642],
                [-15.834015, 132.411642],
            ),
        ],
    );
    add_sym_extrude(world, s1, "3.5 mm", false, None);

    let s2 = create_sketch(world, "yz");
    add_segments(
        world,
        s2,
        &[
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            ln([27.5, -28.0], [42.0, -28.0]),
            ln([42.0, -28.0], [42.0, 19.0]),
            arc([80.027701, 73.644789], [36.815847, 23.0], [42.0, 19.0]),
            ln([-36.815847, 23.0], [36.815847, 23.0]),
            arc([-80.027701, 73.644789], [-42.0, 19.0], [-36.815847, 23.0]),
            ln([-42.0, 19.0], [-42.0, -28.0]),
            ln([-27.5, -28.0], [-42.0, -28.0]),
        ],
    );
    add_sym_extrude(world, s2, "8 mm", true, None);

    let s3 = create_sketch(world, "yz");
    add_segments(
        world,
        s3,
        &[
            arc([80.027701, 73.644789], [29.869298, 29.869298], [42.0, 19.0]),
            ln([42.0, -28.0], [42.0, 19.0]),
            ln([27.5, -28.0], [42.0, -28.0]),
            arc([0.0, 32.020833], [-27.5, -28.0], [27.5, -28.0]),
            ln([-27.5, -28.0], [-42.0, -28.0]),
            ln([-42.0, -28.0], [-42.0, 19.0]),
            arc(
                [-80.027701, 73.644789],
                [-42.0, 19.0],
                [-29.869298, 29.869298],
            ),
            ln([0.0, 0.0], [-29.869298, 29.869298]),
            ln([0.0, 0.0], [29.869298, 29.869298]),
        ],
    );
    add_sym_extrude(world, s3, "19.4 mm", true, Some("-4 deg"));
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

fn face_x_bounds_center(world: &BddWorld, key: &str) -> f64 {
    let client = world.client().expect("wire client");
    let facets = client
        .body()
        .face_calculate_facets(&FaceFacetsArgs {
            body_index: 0,
            face_key: key.to_owned(),
            tolerance: 0.05,
        })
        .expect("body.faceCalculateFacets");
    let verts = facets.vertex_coordinates.unwrap_or_default();
    let (min_x, max_x) = verts
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| p[0])
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x), hi.max(x))
        });
    0.5 * (min_x + max_x)
}

/// Draft both positive-side tapered planar flanks by 60 degrees about the outer planar face.
pub(super) fn draft_positive_flanks_60_deg(world: &mut BddWorld) {
    let _ = face_keys(world, 0);
    let faces = planar_faces(world, 0);
    let mut pull = None;
    let mut flanks = Vec::new();
    for face in faces {
        let cx = face_x_bounds_center(world, &face.key);
        let n = face.normal;
        if n[0].abs() > 0.999 && (cx - 0.97).abs() < 0.05 {
            pull = Some(face.key.clone());
        }
        // Tapered flanks from the V-notch ([0,0] -> [±29.87, 29.87]) on the +X side.
        if cx > 0.0 && n[2].abs() > 0.5 && n[1].abs() > 0.5 && n[0].abs() < 0.2 {
            flanks.push(face.key);
        }
    }
    let pull = pull.expect("outer planar pull face at x ≈ +0.97 cm");
    assert_eq!(flanks.len(), 2, "expected 2 positive-side tapered flanks");
    add_feature_wire(
        world,
        "draft",
        json!({
            "faceRefs": flanks,
            "neutralPlane": pull,
            "angle": "60 deg",
        }),
    );
}
