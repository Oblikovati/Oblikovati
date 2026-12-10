// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD tests for `#4171` certified affine & nonlinear sketch drag,
//! preview/commit parity, singular decline without mutation, and undo/redo in a live `oblikovati` window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    AddConstraintArgs, AddSketchEntityArgs, CreateDocumentArgs, CreateSketchArgs, ParameterSetArgs,
    SketchArgs, TransformSketchArgs,
};
use oblikovati_bdd::{AppProcess, LaunchMode};

fn read_point_pos(proc: &AppProcess, sketch_index: i64, entity_id: u64) -> [f64; 2] {
    let res = proc
        .client()
        .sketch()
        .entities(&SketchArgs { sketch_index })
        .expect("sketch.entities");
    for ent in res.entities.unwrap_or_default() {
        if ent.id == entity_id {
            let pts = ent.points.unwrap_or_default();
            let coords = pts[0].as_ref().expect("point coords");
            return [coords[0], coords[1]];
        }
    }
    panic!("point entity {entity_id} not found in sketch {sketch_index}");
}

fn read_line_end_pos(proc: &AppProcess, sketch_index: i64, line_id: u64) -> [f64; 2] {
    let res = proc
        .client()
        .sketch()
        .entities(&SketchArgs { sketch_index })
        .expect("sketch.entities");
    for ent in res.entities.unwrap_or_default() {
        if ent.id == line_id {
            let pts = ent.points.unwrap_or_default();
            let coords = pts[1].as_ref().expect("line end coords");
            return [coords[0], coords[1]];
        }
    }
    panic!("line entity {line_id} not found in sketch {sketch_index}");
}

fn add_constraint(proc: &AppProcess, sketch_index: i64, kind: &str, entities: Vec<u64>) {
    proc.client()
        .constrain()
        .add(&AddConstraintArgs {
            sketch_index,
            kind: kind.into(),
            entities: Some(entities),
            ..Default::default()
        })
        .expect("constrain.add");
}

fn drag_op(
    proc: &AppProcess,
    sketch_index: i64,
    op: &str,
    entity_id: u64,
    delta_mm: [f64; 2],
) -> Result<(), oblikovati_api::Error> {
    proc.client()
        .sketch()
        .transform(&TransformSketchArgs {
            sketch_index,
            op: op.into(),
            entities: Some(vec![entity_id]),
            vector: Some(vec![delta_mm[0], delta_mm[1]]),
            ..Default::default()
        })
        .map(|_| ())
}

#[test]
fn certified_affine_and_nonlinear_sketch_drag_live_window_roundtrip() {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");
    let client = proc.client();
    client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "LiveCertifiedSketchDrag".into(),
            ..Default::default()
        })
        .expect("documents.create(part)");

    verify_affine_horizontal_drag(&proc);
    verify_nonlinear_circle_drag_and_singular_decline(&proc);
}

fn verify_affine_horizontal_drag(proc: &AppProcess) {
    let client = proc.client();
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    let line = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![40.0, 0.0])]),
            ..Default::default()
        })
        .expect("add line");
    let pts = line.point_i_ds.expect("line points");
    add_constraint(proc, sk, "fix", vec![pts[0]]);
    add_constraint(proc, sk, "horizontal", vec![line.entity_id]);

    // Preview does not mutate sketch coordinates.
    let before = read_line_end_pos(proc, sk, line.entity_id);
    let scale = before[0] / 40.0;
    drag_op(proc, sk, "dragPreview", pts[1], [20.0, 30.0]).expect("dragPreview");
    let preview = read_line_end_pos(proc, sk, line.entity_id);
    assert!(
        (preview[0] - before[0]).abs() < 1e-4 && (preview[1] - before[1]).abs() < 1e-4,
        "preview must not mutate: before={before:?}, preview={preview:?}"
    );

    // Commit diagonal drag projects onto horizontal line at x = 60 mm, y = 0 mm.
    drag_op(proc, sk, "drag", pts[1], [20.0, 30.0]).expect("drag");
    let after = read_line_end_pos(proc, sk, line.entity_id);
    assert!(
        (after[0] - 60.0 * scale).abs() < 1e-4 && after[1].abs() < 1e-4,
        "expected x={}, y=0, got {after:?}",
        60.0 * scale
    );

    // Undo and redo restore exact pre/post-drag positions.
    client.transactions().undo().expect("undo");
    let undone = read_line_end_pos(proc, sk, line.entity_id);
    assert!(
        (undone[0] - before[0]).abs() < 1e-4,
        "undo: expected {before:?}, got {undone:?}"
    );
    client.transactions().redo().expect("redo");
    let redone = read_line_end_pos(proc, sk, line.entity_id);
    assert!(
        (redone[0] - after[0]).abs() < 1e-4,
        "redo: expected {after:?}, got {redone:?}"
    );
}

fn verify_nonlinear_circle_drag_and_singular_decline(proc: &AppProcess) {
    let client = proc.client();
    client
        .parameters()
        .add(&ParameterSetArgs {
            name: "r_unit".into(),
            expression: "10 mm".into(),
            ..Default::default()
        })
        .expect("parameters.add");
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    let circle = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "r_unit".into(),
            ..Default::default()
        })
        .expect("add circle");
    let center_id = circle.point_i_ds.expect("circle center")[0];
    add_constraint(proc, sk, "fix", vec![center_id]);
    let pt = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk,
            kind: "point".into(),
            points: Some(vec![Some(vec![10.0, 0.0])]),
            ..Default::default()
        })
        .expect("add point")
        .entity_id;
    add_constraint(proc, sk, "pointOnCircle", vec![pt, circle.entity_id]);
    let p0 = read_point_pos(proc, sk, pt);
    let r = p0[0];
    assert!(r > 0.0, "expected positive initial x, got {p0:?}");

    // Antipodal drag (r,0) -> (-r,0) escapes maximum and reaches (-r,0) on unit circle.
    drag_op(proc, sk, "drag", pt, [-20.0, 0.0]).expect("antipodal drag");
    let anti = read_point_pos(proc, sk, pt);
    assert!(
        (anti[0] + r).abs() < 1e-3 && anti[1].abs() < 1e-2,
        "expected (-{r}, 0), got {anti:?}"
    );

    // Unreachable target (-r,0) -> (0, +2r) certifies strict local minimum at (0, r).
    drag_op(proc, sk, "drag", pt, [10.0, 20.0]).expect("unreachable drag");
    let top = read_point_pos(proc, sk, pt);
    assert!(
        top[0].abs() < 1e-3 && (top[1] - r).abs() < 1e-3,
        "expected (0, {r}), got {top:?}"
    );

    // Duplicate pointOnCircle makes Jacobian singular: drag declines without mutating geometry.
    add_constraint(proc, sk, "pointOnCircle", vec![pt, circle.entity_id]);
    let err = drag_op(proc, sk, "drag", pt, [20.0, -10.0]).expect_err("must decline singular");
    assert!(
        err.0.contains("SingularConstraint"),
        "expected SingularConstraint decline, got {}",
        err.0
    );
    let unchanged = read_point_pos(proc, sk, pt);
    assert!(unchanged[0].abs() < 1e-3 && (unchanged[1] - r).abs() < 1e-3);
}
