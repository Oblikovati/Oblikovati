// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `#4171` prompt-policy dimension and geometric approval enforcement in `sketch.commitMove`.

use super::{DragTestGuids, call_wire, read_point_cm, setup_fixed_horizontal_line};
use crate::{MemoryDocumentFiles, Workspace};
use oblikovati_api::{
    types::{
        SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SKETCH_MOVE_GEOMETRIC_NEVER,
        SKETCH_MOVE_GEOMETRIC_PROMPT,
    },
    wire::{
        AddDimensionArgs, CommitSketchMoveArgs, CommitSketchMoveResult,
        METHOD_SKETCH_ADD_DIMENSION, METHOD_SKETCH_COMMIT_MOVE, METHOD_SKETCH_PLAN_MOVE,
        PlanSketchMoveArgs, PlanSketchMoveResult,
    },
};

#[test]
fn plan_and_commit_move_enforce_prompt_policy_dimension_and_geometric_approvals() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DragTestGuids(300);
    let (sketch_index, pts) =
        setup_fixed_horizontal_line(&mut ws, &mut guids, [10.0, 0.0], [50.0, 0.0]);
    let _: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_DIMENSION,
        &AddDimensionArgs {
            sketch_index,
            kind: "distance".into(),
            entities: Some(vec![pts[0], pts[1]]),
            expression: "40 mm".into(),
            ..Default::default()
        },
    )
    .unwrap();

    // 1. Dimension prompt policy: reports proposed dimension change with approvalRequired = true.
    let before = read_point_cm(&ws, sketch_index, pts[1]);
    let dim_plan: PlanSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index,
            entities: Some(vec![pts[1]]),
            vector: Some(vec![20.0, 0.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_PROMPT,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap();
    let dims = dim_plan.dimensions.unwrap();
    assert_eq!(dims.len(), 1);
    assert!(dims[0].approval_required);
    assert!(dims[0].after_expression.starts_with("60."));

    // Unapproved commit declines with named error and leaves sketch unchanged.
    let unapproved = call_wire::<_, CommitSketchMoveResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: dim_plan.token.clone(),
            approve_dimensions: false,
            approve_geometric: false,
        },
    )
    .unwrap_err();
    assert!(
        unapproved.0.contains("DimensionApprovalRequired"),
        "{unapproved:?}"
    );
    assert_eq!(read_point_cm(&ws, sketch_index, pts[1]), before);

    // Approved commit applies the exact relaxed dimension + geometry atomically.
    let committed: CommitSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: dim_plan.token,
            approve_dimensions: true,
            approve_geometric: false,
        },
    )
    .unwrap();
    assert!(committed.committed);
    let after_dim = read_point_cm(&ws, sketch_index, pts[1]);
    assert!((after_dim[0] - 7.0).abs() < 1e-6 && after_dim[1].abs() < 1e-6);

    // 2. Geometric prompt policy: dragging a fixed point proposes removing `fix`.
    let before_geom = read_point_cm(&ws, sketch_index, pts[0]);
    let geom_plan: PlanSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index,
            entities: Some(vec![pts[0]]),
            vector: Some(vec![0.0, 10.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_PROMPT,
        },
    )
    .unwrap();
    let geoms = geom_plan.geometric.unwrap();
    assert_eq!(geoms.len(), 1);
    assert_eq!(geoms[0].kind, "fix");
    assert!(geoms[0].approval_required);

    let unapproved_geom = call_wire::<_, CommitSketchMoveResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: geom_plan.token.clone(),
            approve_dimensions: false,
            approve_geometric: false,
        },
    )
    .unwrap_err();
    assert!(
        unapproved_geom.0.contains("GeometricApprovalRequired"),
        "{unapproved_geom:?}"
    );
    assert_eq!(read_point_cm(&ws, sketch_index, pts[0]), before_geom);

    let committed_geom: CommitSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: geom_plan.token,
            approve_dimensions: false,
            approve_geometric: true,
        },
    )
    .unwrap();
    assert!(committed_geom.committed);
    assert!((read_point_cm(&ws, sketch_index, pts[0])[1] - 1.0).abs() < 1e-6);
}
