// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire, OS-input, and AccessKit helpers for 2D Sketch transform steps (#4306).

use crate::mm_point;
use crate::steps::sketch::pick::Target;
use crate::world::BddWorld;
use oblikovati_api::{
    types::{SKETCH_MOVE_DIMENSION_PROMPT, SKETCH_MOVE_GEOMETRIC_PROMPT},
    wire::{
        CommitSketchMoveArgs, PlanSketchMoveArgs, SelectArgs, SketchArgs, SketchEntityInfo,
        SubmitCommandLineArgs, TransformSketchArgs,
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
    let ids = movable_entity_ids(world, idx);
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
    super::super::pick::look_at_sketch(world);
}

fn movable_entities(world: &BddWorld, idx: i64) -> Vec<SketchEntityInfo> {
    let all = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default();
    let owned_curves: Vec<SketchEntityInfo> = all
        .iter()
        .filter(|e| !e.reference && e.kind != "point")
        .cloned()
        .collect();
    if !owned_curves.is_empty() {
        return owned_curves;
    }
    let owned_non_origin: Vec<SketchEntityInfo> = all
        .iter()
        .filter(|e| !e.reference && e.id != 1)
        .cloned()
        .collect();
    if !owned_non_origin.is_empty() {
        return owned_non_origin;
    }
    all.into_iter().filter(|e| !e.reference).collect()
}

fn movable_entity_ids(world: &BddWorld, idx: i64) -> Vec<u64> {
    movable_entities(world, idx)
        .into_iter()
        .map(|e| e.id)
        .collect()
}

fn run_on_all_geometry(world: &mut BddWorld, line: &str) {
    let idx = ensure_active_sketch(world);
    let prev_cmd = world
        .client()
        .expect("wire client")
        .interaction()
        .state()
        .ok()
        .map(|s| s.active_command)
        .filter(|c| !c.is_empty());
    if prev_cmd.is_some() {
        tap_key(world, "Escape");
    }
    let refs = movable_entities(world, idx)
        .into_iter()
        .map(|item| item.reference_key)
        .collect();
    let client = world.client().expect("wire client");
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
    if let Some(cmd) = prev_cmd {
        invoke_command(world, &cmd);
    }
    super::super::pick::look_at_sketch(world);
}

pub(super) fn plan_and_commit_move(world: &mut BddWorld, vector: [f64; 2], approve: bool) {
    let idx = ensure_active_sketch(world);
    let plan_args = build_move_plan_args(world, idx, vector);
    let client = world.client().expect("wire client");
    match client.sketch().plan_move(&plan_args) {
        Ok(plan) => {
            let commit = CommitSketchMoveArgs {
                token: plan.token,
                approve_dimensions: approve,
                approve_geometric: approve,
            };
            client
                .sketch()
                .commit_move(&commit)
                .expect("sketch.commitMove");
            super::super::pick::look_at_sketch(world);
        }
        Err(_) => {
            run_transform(world, "move", vector, "");
        }
    }
}

pub(super) fn ensure_optimize_single(world: &mut BddWorld) {
    if world
        .find_widget("Optimize for Single Selection")
        .is_ok_and(|node| !node.checked)
    {
        click_ui(world, "Optimize for Single Selection");
    }
}

pub(super) fn ellipse_center_cm(world: &BddWorld) -> [f64; 2] {
    active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "ellipse")
        .and_then(|e| entity_points_cm(&e).into_iter().next())
        .expect("ellipse center in active sketch")
}

pub(super) fn pick_ellipse_perimeter(world: &mut BddWorld) {
    let Some(ellipse) = active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "ellipse")
    else {
        return;
    };
    let Some(center) = entity_points_cm(&ellipse).into_iter().next() else {
        return;
    };
    let radius = if ellipse.radius > 0.0 {
        ellipse.radius
    } else {
        0.8
    };
    super::super::pick::look_at_area(world, center, radius * 4.0);
    super::super::pick::click(world, Target::At([center[0] + radius, center[1]]));
}

pub(super) fn ensure_precise_input_open(world: &mut BddWorld) {
    let nodes = world.query_widgets().unwrap_or_default();
    if !nodes.iter().any(|n| n.name == "Options") {
        super::super::format_text_group::precise_tool::open(world);
    }
}

pub(super) fn ensure_move_precise_input(world: &mut BddWorld) {
    let is_panel_open = world
        .query_widgets()
        .map(|nodes| nodes.iter().any(|n| n.name == "Reposition Triad"))
        .unwrap_or(false);
    if !is_panel_open {
        if world
            .find_widget("Precise Input")
            .is_ok_and(|node| node.checked)
        {
            click_ui(world, "Precise Input");
            crate::steps::expect::widget_checked(world, &["Precise Input"], false);
        }
        click_ui(world, "Precise Input");
    }
    crate::steps::expect::panel_open(world, &["Precise Input"], true);
}

pub(super) fn pick_ellipse_for_move_precise(world: &mut BddWorld) {
    invoke_command(world, "Sketch.Move");
    pick_ellipse_perimeter(world);
    ensure_move_precise_input(world);
}

pub(super) fn scale_single_entity(
    world: &mut BddWorld,
    reference_key: String,
    factor: f64,
    base_cm: [f64; 2],
) {
    let prev_cmd = world
        .client()
        .expect("wire client")
        .interaction()
        .state()
        .ok()
        .map(|s| s.active_command)
        .filter(|c| !c.is_empty());
    if prev_cmd.is_some() {
        tap_key(world, "Escape");
    }
    let client = world.client().expect("wire client");
    client
        .model()
        .select(&SelectArgs {
            refs: Some(vec![reference_key]),
            mode: "replace".into(),
        })
        .expect("model.select");
    let line = format!(
        "SCALE {factor} {:.6},{:.6}",
        base_cm[0] * 10.0,
        base_cm[1] * 10.0
    );
    let reply = client
        .commands()
        .submit_line(&SubmitCommandLineArgs { line: line.clone() })
        .expect("commandLine.submit");
    assert_eq!(reply.error, "", "{line}");
    assert!(!reply.awaiting, "{line}: {}", reply.prompt);
    if let Some(cmd) = prev_cmd {
        invoke_command(world, &cmd);
    }
    super::super::pick::look_at_sketch(world);
}

fn build_move_plan_args(world: &BddWorld, idx: i64, vector: [f64; 2]) -> PlanSketchMoveArgs {
    let all = movable_entities(world, idx);
    let supported: Vec<u64> = all
        .iter()
        .filter(|e| matches!(e.kind.as_str(), "line" | "circle" | "arc" | "point"))
        .map(|e| e.id)
        .collect();
    let entities = if supported.is_empty() {
        all.into_iter().map(|e| e.id).collect()
    } else {
        supported
    };
    PlanSketchMoveArgs {
        sketch_index: idx,
        entities: Some(entities),
        vector: mm_point(vector),
        dimension_policy: SKETCH_MOVE_DIMENSION_PROMPT,
        geometric_policy: SKETCH_MOVE_GEOMETRIC_PROMPT,
    }
}

pub(super) fn select_all_movable(world: &mut BddWorld) {
    let idx = ensure_active_sketch(world);
    let refs: Vec<String> = movable_entities(world, idx)
        .into_iter()
        .map(|item| item.reference_key)
        .collect();
    assert!(
        !refs.is_empty(),
        "expected movable entities in sketch {idx}"
    );
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(refs),
            mode: "replace".into(),
        })
        .expect("model.select");
}

pub(super) fn select_first_kind(world: &mut BddWorld, kind: &str) {
    let idx = ensure_active_sketch(world);
    let client = world.client().expect("wire client");
    let listed = client
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default();
    let entity = listed
        .into_iter()
        .find(|item| item.kind == kind)
        .unwrap_or_else(|| panic!("expected a {kind:?} entity in sketch {idx}"));
    client
        .model()
        .select(&SelectArgs {
            refs: Some(vec![entity.reference_key]),
            mode: "replace".into(),
        })
        .expect("model.select");
}

pub(super) fn circle_pair(world: &BddWorld) -> [Target; 2] {
    let idx = active_sketch_index(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&SketchArgs { sketch_index: idx })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default();
    let targets: Vec<Target> = entities
        .into_iter()
        .filter(|e| e.kind == "circle")
        .filter_map(circle_perimeter_target)
        .collect();
    assert!(
        targets.len() >= 2,
        "expected at least 2 circles in sketch {idx}, got {}",
        targets.len()
    );
    [targets[0], targets[1]]
}

fn circle_perimeter_target(entity: SketchEntityInfo) -> Option<Target> {
    let center = entity.points?.into_iter().flatten().next()?;
    if center.len() < 2 {
        return None;
    }
    Some(Target::At([center[0] + entity.radius, center[1]]))
}
