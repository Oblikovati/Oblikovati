// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `#4171` prompt-policy dimension and geometric approval enforcement in `sketch.commitMove`.

use super::{DragTestGuids, call_wire, read_point_cm, setup_fixed_horizontal_line, setup_part};
use crate::{MemoryDocumentFiles, Workspace};
use oblikovati_api::{
    types::{
        SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_DIMENSION_PROMPT, SKETCH_MOVE_GEOMETRIC_ALWAYS,
        SKETCH_MOVE_GEOMETRIC_NEVER, SKETCH_MOVE_GEOMETRIC_PROMPT, SketchMoveGeometricPolicy,
    },
    wire::{
        AddDimensionArgs, AddSketchEntityArgs, AddSketchEntityResult, CommitSketchMoveArgs,
        CommitSketchMoveResult, CreateSketchArgs, CreateSketchResult, METHOD_SKETCH_ADD_DIMENSION,
        METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_COMMIT_MOVE, METHOD_SKETCH_CREATE,
        METHOD_SKETCH_PLAN_MOVE, PlanSketchMoveArgs, PlanSketchMoveResult,
    },
};

#[test]
fn plan_and_commit_move_enforce_prompt_policy_dimension_and_geometric_approvals() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DragTestGuids(300);
    let (sketch_index, pts) =
        setup_fixed_horizontal_line(&mut ws, &mut guids, [1.0, 0.0], [5.0, 0.0]);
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
            vector: Some(vec![2.0, 0.0]),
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
            vector: Some(vec![0.0, 1.0]),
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

/// Drag the free end of a horizontal line to a place that the relation does not permit.
fn plan_diagonal_drag(geometric_policy: SketchMoveGeometricPolicy) -> (usize, [f64; 2]) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DragTestGuids(300);
    let (sketch_index, pts) =
        setup_fixed_horizontal_line(&mut ws, &mut guids, [1.0, 0.0], [5.0, 0.0]);
    let args = PlanSketchMoveArgs {
        sketch_index,
        entities: Some(vec![pts[1]]),
        vector: Some(vec![1.0, 2.0]),
        dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
        geometric_policy,
    };
    let plan: PlanSketchMoveResult =
        call_wire(&mut ws, &mut guids, METHOD_SKETCH_PLAN_MOVE, &args).unwrap();
    let removed = plan.geometric.unwrap().len();
    let preview = ws.preview_pending_sketch_move(&plan.token).unwrap();
    let end = preview.preview_points.iter().find(|at| at.id.0 == pts[1]);
    (removed, end.unwrap().position)
}

/// Move-24: the nearest permitted place is not the target, thus the policy decides (#4430).
#[test]
fn a_drag_that_cannot_reach_its_target_uses_the_policy() {
    let (removed, end) = plan_diagonal_drag(SKETCH_MOVE_GEOMETRIC_ALWAYS);
    assert_eq!(removed, 1);
    assert!((end[0] - 6.0).hypot(end[1] - 2.0) < 1.0e-6, "{end:?}");
    let (removed, end) = plan_diagonal_drag(SKETCH_MOVE_GEOMETRIC_NEVER);
    assert_eq!(removed, 0);
    assert!((end[0] - 6.0).hypot(end[1]) < 1.0e-6, "{end:?}");
}

#[test]
fn plan_move_supports_ellipse_and_spline_entities() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DragTestGuids(300);
    setup_part(&mut ws, &mut guids);
    let sk: CreateSketchResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_CREATE,
        &CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    )
    .unwrap();

    let ellipse: AddSketchEntityResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "ellipse".into(),
            points: Some(vec![Some(vec![1.0, 2.0])]),
            major_radius: "30 mm".into(),
            minor_radius: "15 mm".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let ellipse_center = ellipse.point_i_ds.unwrap()[0];
    let plan: PlanSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index: sk.sketch_index,
            entities: Some(vec![ellipse.entity_id]),
            vector: Some(vec![2.0, -1.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap();
    let committed: CommitSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: plan.token,
            approve_dimensions: false,
            approve_geometric: false,
        },
    )
    .unwrap();
    assert!(committed.committed);
    let moved_center = read_point_cm(&ws, sk.sketch_index, ellipse_center);
    assert!((moved_center[0] - 3.0).abs() < 1e-6 && (moved_center[1] - 1.0).abs() < 1e-6);

    let spline: AddSketchEntityResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "spline".into(),
            points: Some(vec![
                Some(vec![0.0, 0.0]),
                Some(vec![2.0, 1.0]),
                Some(vec![4.0, 0.0]),
            ]),
            ..Default::default()
        },
    )
    .unwrap();
    let spline_pts = spline.point_i_ds.unwrap();
    let plan: PlanSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index: sk.sketch_index,
            entities: Some(vec![spline.entity_id]),
            vector: Some(vec![1.5, 2.5]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap();
    let committed: CommitSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: plan.token,
            approve_dimensions: false,
            approve_geometric: false,
        },
    )
    .unwrap();
    assert!(committed.committed);
    let p0 = read_point_cm(&ws, sk.sketch_index, spline_pts[0]);
    let p2 = read_point_cm(&ws, sk.sketch_index, spline_pts[2]);
    assert!((p0[0] - 1.5).abs() < 1e-6 && (p0[1] - 2.5).abs() < 1e-6);
    assert!((p2[0] - 5.5).abs() < 1e-6 && (p2[1] - 2.5).abs() < 1e-6);
}
