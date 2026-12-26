// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch transform steps (#4306).

use crate::mm_point;
use crate::world::BddWorld;
use oblikovati_api::{
    types::{SKETCH_MOVE_DIMENSION_PROMPT, SKETCH_MOVE_GEOMETRIC_PROMPT},
    wire::{
        CommitSketchMoveArgs, PlanSketchMoveArgs, SelectArgs, SketchArgs, SubmitCommandLineArgs,
        TransformSketchArgs,
    },
};

pub(super) use super::super::shared::*;
pub(super) use super::super::shared_asserts::*;

pub(super) fn run_transform(world: &mut BddWorld, op: &str, vector: [f64; 2], angle: &str) {
    // sketch.transform has no scale and no stretch in the contract; these are commands (#4396).
    let [x, y] = vector;
    match op {
        "scale" => return run_on_all_geometry(world, &format!("SCALE {x} 0,0")),
        "stretch" => return run_on_all_geometry(world, &format!("STRETCH 0,0 {x},{y}")),
        _ => {}
    }
    let idx = ensure_active_sketch(world);
    let ids = collect_entity_ids(world, idx);
    world
        .client()
        .expect("wire client")
        .sketch()
        .transform(&TransformSketchArgs {
            sketch_index: idx,
            op: op.into(),
            entities: Some(ids),
            vector: mm_point(vector),
            center: Some(vec![0.0, 0.0]),
            angle: angle.into(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("sketch.transform({op}) failed: {e}"));
}

fn run_on_all_geometry(world: &mut BddWorld, line: &str) {
    let idx = ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    let listed = client.sketch().entities(&SketchArgs { sketch_index: idx });
    let listed = listed
        .expect("sketch.entities")
        .entities
        .unwrap_or_default();
    let refs = listed.into_iter().map(|item| item.reference_key).collect();
    let selection = SelectArgs {
        refs: Some(refs),
        mode: "replace".into(),
    };
    client.model().select(&selection).expect("model.select");
    let line = SubmitCommandLineArgs { line: line.into() };
    let reply = client.commands().submit_line(&line);
    let reply = reply.expect("commandLine.submit");
    assert_eq!(reply.error, "", "{}", line.line);
    assert!(!reply.awaiting, "{}: {}", line.line, reply.prompt);
}

pub(super) fn plan_and_commit_move(world: &mut BddWorld, vector: [f64; 2], approve: bool) {
    let idx = ensure_active_sketch(world);
    let plan_args = build_move_plan_args(world, idx, vector);
    let client = world.client().expect("wire client");
    let plan = client
        .sketch()
        .plan_move(&plan_args)
        .expect("sketch.planMove");
    let commit = CommitSketchMoveArgs {
        token: plan.token,
        approve_dimensions: approve,
        approve_geometric: approve,
    };
    client
        .sketch()
        .commit_move(&commit)
        .expect("sketch.commitMove");
}

fn build_move_plan_args(world: &BddWorld, idx: i64, vector: [f64; 2]) -> PlanSketchMoveArgs {
    PlanSketchMoveArgs {
        sketch_index: idx,
        entities: Some(collect_entity_ids(world, idx)),
        vector: mm_point(vector),
        dimension_policy: SKETCH_MOVE_DIMENSION_PROMPT,
        geometric_policy: SKETCH_MOVE_GEOMETRIC_PROMPT,
    }
}
