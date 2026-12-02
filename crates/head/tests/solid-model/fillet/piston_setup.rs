// SPDX-License-Identifier: GPL-2.0-only
//! Geometry and picking helpers for Fillet piston requirements (fillet-15..19, #4228).

use super::super::super::*;
use super::setup::pan_clear_of_panel;
use oblikovati_api::{
    client::Client,
    wire::{AddConstraintArgs, AddSketchEntityArgs, CreateSketchArgs, featureargs::Extrude},
};

pub(super) fn extrude_rect_block(
    world: &mut ApplicationWorld,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    h: &str,
) {
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("create sketch");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "rectangle".into(),
            points: Some(vec![Some(vec![x0, y0]), Some(vec![x1, y1])]),
            ..Default::default()
        })
        .expect("add rectangle");
    client
        .features()
        .add_feature(&Extrude {
            sketch_index: sk.sketch_index,
            distance: h.into(),
            ..Default::default()
        })
        .expect("extrude block");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn add_rounded_pocket_cut(world: &mut ApplicationWorld) {
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("create pocket sketch");
    let si = sk.sketch_index;
    let add_line = |p0: [f64; 2], p1: [f64; 2]| {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: si,
                kind: "line".into(),
                points: Some(vec![Some(p0.to_vec()), Some(p1.to_vec())]),
                ..Default::default()
            })
            .expect("add pocket line")
            .entity_id
    };
    let add_arc = |c: [f64; 2], s: [f64; 2], e: [f64; 2]| {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: si,
                kind: "arc".into(),
                variant: "centerStartEnd".into(),
                points: Some(vec![Some(c.to_vec()), Some(s.to_vec()), Some(e.to_vec())]),
                ccw: true,
                ..Default::default()
            })
            .expect("add pocket arc")
            .entity_id
    };
    let l_bot = add_line([-20.0, -15.0], [20.0, -15.0]);
    let a_br = add_arc([20.0, -10.0], [20.0, -15.0], [25.0, -10.0]);
    let l_right = add_line([25.0, -10.0], [25.0, 10.0]);
    let a_tr = add_arc([20.0, 10.0], [25.0, 10.0], [20.0, 15.0]);
    let l_top = add_line([20.0, 15.0], [-20.0, 15.0]);
    let a_tl = add_arc([-20.0, 10.0], [-20.0, 15.0], [-25.0, 10.0]);
    let l_left = add_line([-25.0, 10.0], [-25.0, -10.0]);
    let a_bl = add_arc([-20.0, -10.0], [-25.0, -10.0], [-20.0, -15.0]);

    let endpoints = {
        let doc = world.active_id();
        let app = world.app();
        let session = app.owner.documents().workspace().session(doc).unwrap();
        let sketch = &session.snapshot().sketches.sketches()[si as usize];
        let geom = sketch.geometry();
        let index = geom.read_index();
        let line_pts = |id: u64| -> [u64; 2] {
            let oblikovati_model::sketch::OwnedSketchGeometry::Line(l) = index
                .entity(oblikovati_model::sketch::SketchEntityId(id))
                .unwrap()
            else {
                panic!("expected line");
            };
            [l.endpoints[0].0, l.endpoints[1].0]
        };
        let arc_pts = |id: u64| -> [u64; 2] {
            let oblikovati_model::sketch::OwnedSketchGeometry::Arc(a) = index
                .entity(oblikovati_model::sketch::SketchEntityId(id))
                .unwrap()
            else {
                panic!("expected arc");
            };
            [a.start.0, a.end.0]
        };
        let seq = [
            line_pts(l_bot),
            arc_pts(a_br),
            line_pts(l_right),
            arc_pts(a_tr),
            line_pts(l_top),
            arc_pts(a_tl),
            line_pts(l_left),
            arc_pts(a_bl),
        ];
        (0..8)
            .map(|i| [seq[i][1], seq[(i + 1) % 8][0]])
            .collect::<Vec<_>>()
    };
    let client = Client::new(world.app().owner.document_host());
    for pair in endpoints {
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: si,
                kind: "coincident".into(),
                entities: Some(pair.to_vec()),
                ..Default::default()
            })
            .expect("coincident pocket corner");
    }
    client
        .features()
        .add_feature(&Extrude {
            sketch_index: si,
            distance: "3 cm".into(),
            operation: "cut".into(),
            ..Default::default()
        })
        .expect("cut rounded pocket");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

/// Cut a stadium pocket through the block whose rim has two 3 mm straight edges tangent to two R=15 mm arcs (#4234).
pub(super) fn add_short_edge_tangent_pocket(world: &mut ApplicationWorld) {
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("create short-edge pocket sketch");
    let si = sk.sketch_index;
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
    for (p, q) in [([-1.5, -15.0], [1.5, -15.0]), ([1.5, 15.0], [-1.5, 15.0])] {
        let r = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: si,
                kind: "line".into(),
                points: Some(vec![Some(p.to_vec()), Some(q.to_vec())]),
                ..Default::default()
            })
            .expect("add pocket short line");
        let ids = r.point_i_ds.expect("line points");
        keep(ids[0], p);
        keep(ids[1], q);
    }
    for (c, p, q) in [
        ([1.5, 0.0], [1.5, -15.0], [1.5, 15.0]),
        ([-1.5, 0.0], [-1.5, 15.0], [-1.5, -15.0]),
    ] {
        let r = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: si,
                kind: "arc".into(),
                variant: "centerStartEnd".into(),
                points: Some(vec![Some(c.to_vec()), Some(p.to_vec()), Some(q.to_vec())]),
                ccw: true,
                ..Default::default()
            })
            .expect("add pocket tangent arc");
        let ids = r.point_i_ds.expect("arc points");
        keep(ids[1], p);
        keep(ids[2], q);
    }
    for (_, ids) in nodes {
        for &other in &ids[1..] {
            client
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: si,
                    kind: "coincident".into(),
                    entities: Some(vec![ids[0], other]),
                    ..Default::default()
                })
                .expect("coincident pocket corner");
        }
    }
    client
        .features()
        .add_feature(&Extrude {
            sketch_index: si,
            distance: "3 cm".into(),
            operation: "cut".into(),
            ..Default::default()
        })
        .expect("cut tangent-chain pocket");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_edge_near(world: &mut ApplicationWorld, target: [f64; 3]) {
    pan_clear_of_panel(world);
    let doc = world.active_id();
    let segs = {
        let app = world.app();
        let ws = app.owner.documents().workspace();
        let session = ws.session(doc).unwrap();
        let guid = ws.identity(doc).unwrap().internal_name;
        let eval = app.owner.part_scenes_current(doc).unwrap();
        let body = eval.ordered_bodies().next().expect("expected solid body");
        let mut best: Option<(f64, Vec<[[f64; 3]; 2]>)> = None;
        for key in body.edge_reference_keys(session.history(), guid).unwrap() {
            if let Ok(s) = body.edge_display_segments(session.history(), guid, &key, 0.02)
                && !s.is_empty()
            {
                let mid = s[s.len() / 2];
                let p = [
                    (mid[0][0] + mid[1][0]) * 0.5,
                    (mid[0][1] + mid[1][1]) * 0.5,
                    (mid[0][2] + mid[1][2]) * 0.5,
                ];
                let d = (p[0] - target[0]).powi(2)
                    + (p[1] - target[1]).powi(2)
                    + (p[2] - target[2]).powi(2);
                if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, s));
                }
            }
        }
        best.expect("expected at least one solid edge").1
    };
    let before = world.state().selected_edge_count;
    let first = segs[0][0];
    let last = segs[segs.len() - 1][1];
    for t in [0.5_f64, 0.35, 0.65, 0.2, 0.8] {
        let pt = [
            first[0] + (last[0] - first[0]) * t,
            first[1] + (last[1] - first[1]) * t,
            first[2] + (last[2] - first[2]) * t,
        ];
        let Ok(pixel) = crate::HeadWindow::model_pixel(&world.app().window.native, pt) else {
            continue;
        };
        world.click(pixel);
        world.pump(Vec::new());
        world.pump(Vec::new());
        if world.state().selected_edge_count > before {
            return;
        }
    }
    panic!(
        "expected clicking edge near {target:?} (segs {first:?}..{last:?}) to increase selected_edge_count from {before}"
    );
}
