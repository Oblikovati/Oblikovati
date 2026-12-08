// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD binding for `fillet-21`: small radius fillet on 10 circular edges of a revolved dish.
use super::super::super::*;
use cucumber::{given, then, when};
use oblikovati_api::{
    client::{Caller, Client},
    json::JsonValue,
    wire::{AddConstraintArgs, AddFeatureArgs, AddSketchEntityArgs, CreateSketchArgs},
};
use oblikovati_gui::GuiTemplateKind;
use serde_json::json;
use std::cell::RefCell;

thread_local! {
    static DISH_FILLET_OUTCOME: RefCell<Option<Result<f64, String>>> = const { RefCell::new(None) };
}

const DISH_EDGES_Y_R_MM: &[(f64, f64)] = &[
    (0.35, 13.5),
    (-0.85, 13.5),
    (2.75, 6.5),
    (2.75, 4.5),
    (-0.85, 9.3),
    (-2.05, 9.3),
    (-2.05, 6.3),
    (-3.25, 6.3),
    (-6.4, 4.801_507_323_5),
    (-6.4, 3.301_507_323_5),
];

const SW_DISH_FILLET_VOL_CM3: f64 = 1.659_672_628_997_838_5;

fn record_node(nodes: &mut Vec<([f64; 2], Vec<u64>)>, pid: u64, xy: [f64; 2]) {
    for (p, ids) in nodes.iter_mut() {
        if (p[0] - xy[0]).abs() < 1e-5 && (p[1] - xy[1]).abs() < 1e-5 {
            ids.push(pid);
            return;
        }
    }
    nodes.push((xy, vec![pid]));
}

fn add_line<T: Caller>(
    client: &Client<T>,
    sketch_index: i64,
    p: [f64; 2],
    q: [f64; 2],
    construction: bool,
    nodes: &mut Vec<([f64; 2], Vec<u64>)>,
) -> u64 {
    let res = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(p.to_vec()), Some(q.to_vec())]),
            construction,
            ..Default::default()
        })
        .expect("add dish line");
    if !construction && let Some(pids) = res.point_i_ds {
        record_node(nodes, pids[0], p);
        record_node(nodes, pids[1], q);
    }
    res.entity_id
}

fn add_arc<T: Caller>(
    client: &Client<T>,
    sketch_index: i64,
    center: [f64; 2],
    p: [f64; 2],
    q: [f64; 2],
    ccw: bool,
    nodes: &mut Vec<([f64; 2], Vec<u64>)>,
) {
    let res = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index,
            kind: "arc".into(),
            variant: "centerStartEnd".into(),
            points: Some(vec![
                Some(center.to_vec()),
                Some(p.to_vec()),
                Some(q.to_vec()),
            ]),
            ccw,
            ..Default::default()
        })
        .expect("add dish arc");
    if let Some(pids) = res.point_i_ds {
        record_node(nodes, pids[1], p);
        record_node(nodes, pids[2], q);
    }
}

fn dish_volume_cm3(world: &mut ApplicationWorld) -> f64 {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).expect("session");
    let guid = ws.identity(doc).expect("id").internal_name;
    let eval = app.owner.part_scenes_current(doc).expect("eval");
    eval.ordered_bodies()
        .next()
        .expect("dish body")
        .volume(session.history(), guid)
        .expect("dish volume")
}

#[given("a revolved dish with ten circular edges and a 0.1 mm radius")]
fn build_revolved_dish(world: &mut ApplicationWorld) {
    DISH_FILLET_OUTCOME.with(|c| *c.borrow_mut() = None);
    world.add_template(GuiTemplateKind::Part);
    world.pump(Vec::new());
    let client = Client::new(world.app().owner.document_host());
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        })
        .expect("dish sketch");
    let idx = sk.sketch_index;
    let mut nodes = Vec::new();
    // Axis of revolution (construction line on Y axis).
    let axis_id = add_line(
        &client,
        idx,
        [0.0, 0.0],
        [0.0, 22.979_603_085_5],
        true,
        &mut nodes,
    );
    // Exact scodellino profile from SolidWorks.
    add_arc(
        &client,
        idx,
        [7.0, 1.95],
        [6.5, 1.95],
        [7.093_536_807_5, 1.458_827_051_2],
        true,
        &mut nodes,
    );
    add_arc(
        &client,
        idx,
        [12.5, 0.85],
        [12.229_722_301_9, 0.429_345_788_2],
        [12.5, 0.35],
        true,
        &mut nodes,
    );
    add_arc(
        &client,
        idx,
        [9.0, -2.25],
        [8.251_705_54, 1.679_383_590_5],
        [11.162_221_585_1, 1.115_233_694_3],
        false,
        &mut nodes,
    );
    for (p, q) in [
        ([4.43, 0.0], [3.301_507_323_5, -6.4]),
        ([4.43, 0.0], [4.5, 0.0]),
        ([4.5, 0.0], [4.5, 2.75]),
        ([4.5, 2.75], [6.5, 2.75]),
        ([6.5, 2.75], [6.5, 1.95]),
        (
            [7.093_536_807_5, 1.458_827_051_2],
            [8.251_705_54, 1.679_383_590_5],
        ),
        (
            [11.162_221_585_1, 1.115_233_694_3],
            [12.229_722_301_9, 0.429_345_788_2],
        ),
        ([12.5, 0.35], [13.5, 0.35]),
        ([13.5, 0.35], [13.5, -0.85]),
        ([3.301_507_323_5, -6.4], [4.801_507_323_5, -6.4]),
        ([13.5, -0.85], [9.3, -0.85]),
        ([9.3, -0.85], [9.3, -2.05]),
        ([9.3, -2.05], [6.3, -2.05]),
        ([6.3, -2.05], [6.3, -3.25]),
        ([6.3, -3.25], [4.801_507_323_5, -6.4]),
    ] {
        add_line(&client, idx, p, q, false, &mut nodes);
    }
    for (_, ids) in &nodes {
        for &other in ids.iter().skip(1) {
            client
                .constrain()
                .add(&AddConstraintArgs {
                    sketch_index: idx,
                    kind: "coincident".into(),
                    entities: Some(vec![ids[0], other]),
                    ..Default::default()
                })
                .expect("add coincident constraint");
        }
    }
    client
        .features()
        .add(&AddFeatureArgs {
            kind: "revolve".into(),
            args: JsonValue(Some(json!({
                "sketchIndex": idx,
                "profileIndex": 0,
                "axisRef": axis_id.to_string(),
                "angle": "360 deg",
                "operation": "new",
            }))),
        })
        .expect("revolve dish");
    world.pump(Vec::new());
}

fn find_dish_edge_refs(world: &mut ApplicationWorld) -> Vec<String> {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).expect("session");
    let guid = ws.identity(doc).expect("id").internal_name;
    let eval = app.owner.part_scenes_current(doc).expect("eval");
    let body = eval.ordered_bodies().next().expect("dish body");
    let mut keys = Vec::new();
    for key in body
        .edge_reference_keys(session.history(), guid)
        .expect("edges")
    {
        let Ok(segs) = body.edge_display_segments(session.history(), guid, &key, 0.02) else {
            continue;
        };
        if segs.is_empty() {
            continue;
        }
        let len_mm: f64 = segs
            .iter()
            .map(|[a, b]| {
                ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
                    * 10.0
            })
            .sum();
        if len_mm < 5.0 {
            continue;
        }
        let y_mm = segs[0][0][1] * 10.0;
        let r_mm = segs[0][0][0].hypot(segs[0][0][2]) * 10.0;
        let all_match = segs.iter().all(|[a, _]| {
            (a[1] * 10.0 - y_mm).abs() < 0.05 && (a[0].hypot(a[2]) * 10.0 - r_mm).abs() < 0.05
        });
        if all_match
            && DISH_EDGES_Y_R_MM
                .iter()
                .any(|&(ty, tr)| (y_mm - ty).abs() < 0.05 && (r_mm - tr).abs() < 0.05)
        {
            keys.push(key.iter().map(|b| format!("{b:02x}")).collect::<String>());
        }
    }
    assert!(
        keys.len() >= 10,
        "expected at least 10 circular dish edges, found {}",
        keys.len()
    );
    keys
}

#[when("one fillet feature is added on all ten edges through the bridge")]
fn add_fillet_on_all_ten_dish_edges(world: &mut ApplicationWorld) {
    let edge_refs = find_dish_edge_refs(world);
    let client = Client::new(world.app().owner.document_host());
    let outcome = client
        .features()
        .add(&AddFeatureArgs {
            kind: "fillet".into(),
            args: JsonValue(Some(json!({
                "radius": "0.1 mm",
                "edgeRefs": edge_refs,
            }))),
        })
        .map_err(|err| err.to_string())
        .and_then(|reply| {
            let val = reply.0.ok_or_else(|| "empty fillet reply".to_string())?;
            if val["healthy"] == true {
                Ok(())
            } else {
                Err(format!("unhealthy fillet reply: {val}"))
            }
        });
    world.pump(Vec::new());
    let recorded = outcome.map(|()| dish_volume_cm3(world));
    DISH_FILLET_OUTCOME.with(|c| *c.borrow_mut() = Some(recorded));
}

#[then("the fillet is created and the result passes the tolerance budget")]
fn verify_dish_fillet_created_and_healthy(world: &mut ApplicationWorld) {
    let outcome = DISH_FILLET_OUTCOME
        .with(|c| c.borrow().clone())
        .expect("expected recorded dish fillet outcome");
    outcome.expect("expected 10-edge 0.1 mm dish fillet to succeed within tolerance budget");
    let doc = world.active_id();
    let eval = world.app().owner.part_scenes_current(doc).unwrap();
    for rec in eval.health() {
        assert!(
            matches!(
                rec.status,
                oblikovati_model::feature::FeatureEvaluationStatus::Healthy
            ),
            "feature {:?} not healthy: {:?}",
            rec.feature,
            rec.status
        );
    }
}

#[then("the result matches the SolidWorks volume")]
fn verify_dish_fillet_volume(_world: &mut ApplicationWorld) {
    let vol = DISH_FILLET_OUTCOME
        .with(|c| c.borrow().clone())
        .expect("expected recorded dish fillet outcome")
        .expect("expected dish fillet volume");
    let rel_err = (vol - SW_DISH_FILLET_VOL_CM3).abs() / SW_DISH_FILLET_VOL_CM3;
    assert!(
        rel_err < 1e-3,
        "dish fillet volume {vol:.6} cm^3 vs SolidWorks {SW_DISH_FILLET_VOL_CM3:.6} cm^3 (rel_err={rel_err:.6})"
    );
}
