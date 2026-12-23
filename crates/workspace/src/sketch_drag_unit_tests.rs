// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `#4171` certified affine & nonlinear drag via `sketch.planMove` / `sketch.commitMove`.

use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost, workspace_state::CertifiedMoveScope};
use oblikovati_api::{
    client::Caller,
    types::{SKETCH_MOVE_DIMENSION_NEVER, SKETCH_MOVE_GEOMETRIC_NEVER, SketchMoveDimensionPolicy},
    wire::{
        AddConstraintArgs, AddSketchEntityArgs, AddSketchEntityResult, CommitSketchMoveArgs,
        CommitSketchMoveResult, CreateDocumentArgs, CreateSketchArgs, CreateSketchResult,
        METHOD_DOCUMENTS_CREATE, METHOD_PARAMETERS_ADD, METHOD_SKETCH_ADD_CONSTRAINT,
        METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_COMMIT_MOVE, METHOD_SKETCH_CREATE,
        METHOD_SKETCH_ENTITIES, METHOD_SKETCH_PLAN_MOVE, METHOD_TRANSACTION_REDO,
        METHOD_TRANSACTION_UNDO, ParameterSetArgs, PlanSketchMoveArgs, PlanSketchMoveResult,
        SketchArgs,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_sketch::SketchEntityId;
use serde::{Serialize, de::DeserializeOwned};

#[path = "sketch_drag_policy_tests.rs"]
mod policy_tests;

struct DragTestGuids(u64);
impl GuidSource for DragTestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        format!("4f424c4b-5654-4000-8000-{:012x}", self.0)
            .parse()
            .map_err(|e: oblikovati_foundation::DocumentGuidError| {
                IdentityTransitionError::Randomness(e.to_string())
            })
    }
}

fn call_wire<A: Serialize, R: DeserializeOwned>(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut DragTestGuids,
    method: &str,
    args: &A,
) -> Result<R, oblikovati_api::Error> {
    let host = WorkspaceHost::new(ws, guids, "0.170.0");
    let req = serde_json::to_vec(args).unwrap();
    let bytes = host.call(method, &req)?;
    Ok(serde_json::from_slice(&bytes).unwrap())
}

fn read_point_cm(ws: &Workspace<MemoryDocumentFiles>, sketch_idx: i64, point_id: u64) -> [f64; 2] {
    let part = ws.active_document().unwrap().as_part().unwrap().document();
    let sk = part
        .sketches()
        .sketches()
        .iter()
        .find(|s| s.id().0 == sketch_idx as u64)
        .unwrap();
    sk.geometry()
        .point(SketchEntityId(point_id))
        .unwrap()
        .position
}

fn setup_part(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut DragTestGuids) {
    let _: serde_json::Value = call_wire(
        ws,
        guids,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: "DragCertPart".into(),
            ..Default::default()
        },
    )
    .unwrap();
}

fn setup_fixed_horizontal_line(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut DragTestGuids,
    p0: [f64; 2],
    p1: [f64; 2],
) -> (i64, Vec<u64>) {
    setup_part(ws, guids);
    let sk: CreateSketchResult = call_wire(
        ws,
        guids,
        METHOD_SKETCH_CREATE,
        &CreateSketchArgs {
            plane: "XY".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let line = add_line(ws, guids, sk.sketch_index, [p0, p1]);
    let pts = line.point_i_ds.unwrap();
    for (kind, entities) in [("fix", vec![pts[0]]), ("horizontal", vec![line.entity_id])] {
        let _: serde_json::Value = call_wire(
            ws,
            guids,
            METHOD_SKETCH_ADD_CONSTRAINT,
            &AddConstraintArgs {
                sketch_index: sk.sketch_index,
                kind: kind.into(),
                entities: Some(entities),
                ..Default::default()
            },
        )
        .unwrap();
    }
    (sk.sketch_index, pts)
}

fn add_line(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut DragTestGuids,
    sketch_index: i64,
    ends: [[f64; 2]; 2],
) -> AddSketchEntityResult {
    let args = AddSketchEntityArgs {
        sketch_index,
        kind: "line".into(),
        points: Some(ends.map(|end| Some(end.to_vec())).to_vec()),
        ..Default::default()
    };
    call_wire(ws, guids, METHOD_SKETCH_ADD_ENTITY, &args).unwrap()
}

/// A line from `start` with an inferred horizontal relation, and the same relation of its ends.
fn add_level_line_twice(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut DragTestGuids,
    sketch_index: i64,
    start: [f64; 2],
) {
    let end = [start[0] + 5.0, start[1]];
    let line = add_line(ws, guids, sketch_index, [start, end]);
    let _: serde_json::Value = call_wire(
        ws,
        guids,
        METHOD_SKETCH_ADD_CONSTRAINT,
        &AddConstraintArgs {
            sketch_index,
            kind: "horizontal".into(),
            entities: line.point_i_ds,
            ..Default::default()
        },
    )
    .unwrap();
}

#[test]
fn plan_move_and_commit_move_certify_affine_drag_with_preview_commit_parity_and_undo() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DragTestGuids(1);
    let (sketch_index, pts) =
        setup_fixed_horizontal_line(&mut ws, &mut guids, [0.0, 0.0], [4.0, 0.0]);

    let before = read_point_cm(&ws, sketch_index, pts[1]);
    let plan: PlanSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index,
            entities: Some(vec![pts[1]]),
            vector: Some(vec![2.0, 3.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap();
    assert!(!plan.token.is_empty());
    assert!(plan.dimensions.unwrap_or_default().is_empty());
    assert!(plan.geometric.unwrap_or_default().is_empty());

    // Planning is strictly read-only.
    assert_eq!(read_point_cm(&ws, sketch_index, pts[1]), before);

    // Certified preview exposes exact scope, solved coordinates, and residual bounds.
    let preview = ws.preview_pending_sketch_move(&plan.token).unwrap();
    assert_eq!(preview.scope, CertifiedMoveScope::GlobalAffine);
    assert!(preview.max_constraint_residual <= preview.tolerance);
    assert_eq!(preview.kkt_residual, 0.0);
    let preview_end = preview
        .preview_points
        .iter()
        .find(|p| p.id == SketchEntityId(pts[1]))
        .unwrap()
        .position;

    // Commit applies the exact planned geometry (bit-for-bit preview/commit parity).
    let committed: CommitSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: plan.token.clone(),
            approve_dimensions: false,
            approve_geometric: false,
        },
    )
    .unwrap();
    assert!(committed.committed);
    let after = read_point_cm(&ws, sketch_index, pts[1]);
    assert_eq!(after, preview_end);
    assert!((after[0] - 6.0).abs() < 1e-6 && after[1].abs() < 1e-6);

    // One-use token cannot be replayed.
    let replay = call_wire::<_, CommitSketchMoveResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: plan.token,
            approve_dimensions: false,
            approve_geometric: false,
        },
    )
    .unwrap_err();
    assert!(replay.0.contains("unused token"), "{replay:?}");

    // Undo and Redo restore pre/post move atomically.
    let _: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_TRANSACTION_UNDO,
        &serde_json::json!({}),
    )
    .unwrap();
    assert_eq!(read_point_cm(&ws, sketch_index, pts[1]), before);
    let _: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_TRANSACTION_REDO,
        &serde_json::json!({}),
    )
    .unwrap();
    assert_eq!(read_point_cm(&ws, sketch_index, pts[1]), after);
}

#[test]
fn plan_move_certifies_nonlinear_circle_drag_and_declines_singular_and_stale_tokens() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = DragTestGuids(100);
    setup_part(&mut ws, &mut guids);

    let _: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_PARAMETERS_ADD,
        &ParameterSetArgs {
            name: "r_cert".into(),
            expression: "10 mm".into(),
            ..Default::default()
        },
    )
    .unwrap();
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
    let circle: AddSketchEntityResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "r_cert".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let center_id = circle.point_i_ds.unwrap()[0];
    let _: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_CONSTRAINT,
        &AddConstraintArgs {
            sketch_index: sk.sketch_index,
            kind: "fix".into(),
            entities: Some(vec![center_id]),
            ..Default::default()
        },
    )
    .unwrap();
    let pt: AddSketchEntityResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "point".into(),
            points: Some(vec![Some(vec![1.0, 0.0])]),
            ..Default::default()
        },
    )
    .unwrap();
    let _: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_CONSTRAINT,
        &AddConstraintArgs {
            sketch_index: sk.sketch_index,
            kind: "pointOnCircle".into(),
            entities: Some(vec![pt.entity_id, circle.entity_id]),
            ..Default::default()
        },
    )
    .unwrap();

    // Unreachable target (10, 0) + (-10, 20) = (0, 20 mm) certifies LocalStrictMinimum at (0, 10 mm).
    let plan: PlanSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index: sk.sketch_index,
            entities: Some(vec![pt.entity_id]),
            vector: Some(vec![-1.0, 2.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap();
    let preview = ws.preview_pending_sketch_move(&plan.token).unwrap();
    assert!(
        matches!(
            preview.scope,
            CertifiedMoveScope::LocalStrictMinimum { min_reduced_eigenvalue }
                if min_reduced_eigenvalue > 0.0
        ),
        "expected LocalStrictMinimum with positive reduced eigenvalue, got {:?}",
        preview.scope
    );
    assert!(preview.max_constraint_residual <= preview.tolerance);
    let preview_pt = preview
        .preview_points
        .iter()
        .find(|p| p.id == SketchEntityId(pt.entity_id))
        .unwrap()
        .position;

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
    assert_eq!(
        read_point_cm(&ws, sk.sketch_index, pt.entity_id),
        preview_pt
    );

    // Invalid dimension policy returns explicit validation error.
    let bad_pol = call_wire::<_, PlanSketchMoveResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index: sk.sketch_index,
            entities: Some(vec![pt.entity_id]),
            vector: Some(vec![0.5, 0.0]),
            dimension_policy: SketchMoveDimensionPolicy("bogus".into()),
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap_err();
    assert!(bad_pol.0.contains("dimensionPolicy"), "{bad_pol:?}");

    // Dragging the fixed circle center leaves the circle point's angle indeterminate: named decline without mutation.
    let fixed_decline = call_wire::<_, PlanSketchMoveResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index: sk.sketch_index,
            entities: Some(vec![center_id]),
            vector: Some(vec![0.5, 0.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap_err();
    assert!(
        fixed_decline.0.contains("IndeterminateCurvature"),
        "expected IndeterminateCurvature decline, got {fixed_decline:?}"
    );

    // Dragging the grounded origin point returns named UnavailableCoordinate without mutation.
    let origin_id = ws
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .sketches()
        .sketches()
        .iter()
        .find(|s| s.id().0 == sk.sketch_index as u64)
        .unwrap()
        .geometry()
        .points()[0]
        .id
        .0;
    let grounded_decline = call_wire::<_, PlanSketchMoveResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index: sk.sketch_index,
            entities: Some(vec![origin_id]),
            vector: Some(vec![0.5, 0.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap_err();
    assert!(
        grounded_decline.0.contains("UnavailableCoordinate"),
        "expected UnavailableCoordinate decline, got {grounded_decline:?}"
    );

    // Plan a valid move, then mutate the document so the token becomes stale.
    let stale_plan: PlanSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index: sk.sketch_index,
            entities: Some(vec![pt.entity_id]),
            vector: Some(vec![1.0, -1.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap();
    let start = read_point_cm(&ws, sk.sketch_index, pt.entity_id);
    add_level_line_twice(&mut ws, &mut guids, sk.sketch_index, start);
    let stale_err = call_wire::<_, CommitSketchMoveResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_COMMIT_MOVE,
        &CommitSketchMoveArgs {
            token: stale_plan.token,
            approve_dimensions: false,
            approve_geometric: false,
        },
    )
    .unwrap_err();
    assert!(stale_err.0.contains("stale token"), "{stale_err:?}");

    // The second horizontal relation of the same two points now makes Jacobian singular: planMove declines with SingularConstraint.
    let before_singular = read_point_cm(&ws, sk.sketch_index, pt.entity_id);
    let singular = call_wire::<_, PlanSketchMoveResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_PLAN_MOVE,
        &PlanSketchMoveArgs {
            sketch_index: sk.sketch_index,
            entities: Some(vec![pt.entity_id]),
            vector: Some(vec![1.0, -1.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap_err();
    assert!(
        singular.0.contains("SingularConstraint"),
        "expected SingularConstraint decline, got {singular:?}"
    );
    assert_eq!(
        read_point_cm(&ws, sk.sketch_index, pt.entity_id),
        before_singular
    );
    let entities: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ENTITIES,
        &SketchArgs {
            sketch_index: sk.sketch_index,
        },
    )
    .unwrap();
    assert!(!entities["entities"].as_array().unwrap().is_empty());
}
