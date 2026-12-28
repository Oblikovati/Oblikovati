// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for exact `sketch.transform` operations (`move`, `rotate`, `copy`, `mirror`) and
//! `dragPreview` preview preservation (#4171).

use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost, workspace_state::CertifiedMoveScope};
use oblikovati_api::{
    client::Caller,
    wire::{
        AddConstraintArgs, AddSketchEntityArgs, AddSketchEntityResult, CreateDocumentArgs,
        CreateSketchArgs, CreateSketchResult, METHOD_DOCUMENTS_CREATE,
        METHOD_SKETCH_ADD_CONSTRAINT, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
        METHOD_SKETCH_TRANSFORM, TransformSketchArgs, TransformSketchResult,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_sketch::SketchEntityId;
use serde::{Serialize, de::DeserializeOwned};

struct TransformTestGuids(u64);
impl GuidSource for TransformTestGuids {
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
    guids: &mut TransformTestGuids,
    method: &str,
    args: &A,
) -> Result<R, oblikovati_api::Error> {
    let host = WorkspaceHost::new(ws, guids, "0.170.0");
    let req = serde_json::to_vec(args).unwrap();
    let bytes = host.call(method, &req)?;
    Ok(serde_json::from_slice(&bytes).unwrap())
}

fn setup_sketch_with_line(
    ws: &mut Workspace<MemoryDocumentFiles>,
    guids: &mut TransformTestGuids,
) -> (i64, u64, Vec<u64>) {
    let _: serde_json::Value = call_wire(
        ws,
        guids,
        METHOD_DOCUMENTS_CREATE,
        &CreateDocumentArgs {
            type_: "part".into(),
            name: "TransformPart".into(),
            ..Default::default()
        },
    )
    .unwrap();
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
    let line: AddSketchEntityResult = call_wire(
        ws,
        guids,
        METHOD_SKETCH_ADD_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![1.0, 0.0]), Some(vec![3.0, 0.0])]),
            ..Default::default()
        },
    )
    .unwrap();
    (sk.sketch_index, line.entity_id, line.point_i_ds.unwrap())
}

fn read_point_cm(ws: &Workspace<MemoryDocumentFiles>, sketch_idx: i64, point_id: u64) -> [f64; 2] {
    let part = ws.active_document().unwrap().as_part().unwrap().document();
    let sk = part.sketches().at_wire_index(sketch_idx).unwrap();
    sk.geometry()
        .point(SketchEntityId(point_id))
        .unwrap()
        .position
}

#[test]
fn sketch_transform_preserves_exact_move_rotate_copy_and_mirror() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TransformTestGuids(1);
    let (sk, line_id, pts) = setup_sketch_with_line(&mut ws, &mut guids);

    // Exact "move" translates rigidly by [10 mm, 20 mm] = [1 cm, 2 cm].
    let _: TransformSketchResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "move".into(),
            entities: Some(vec![line_id]),
            vector: Some(vec![1.0, 2.0]),
            ..Default::default()
        },
    )
    .unwrap();
    let p0 = read_point_cm(&ws, sk, pts[0]);
    let p1 = read_point_cm(&ws, sk, pts[1]);
    assert!((p0[0] - 2.0).abs() < 1e-9 && (p0[1] - 2.0).abs() < 1e-9);
    assert!((p1[0] - 4.0).abs() < 1e-9 && (p1[1] - 2.0).abs() < 1e-9);

    // Exact "rotate" rotates 90 deg CCW around [20 mm, 20 mm] (= p0).
    let _: TransformSketchResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "rotate".into(),
            entities: Some(vec![line_id]),
            center: Some(vec![2.0, 2.0]),
            angle: "90 deg".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let p1_rot = read_point_cm(&ws, sk, pts[1]);
    assert!((p1_rot[0] - 2.0).abs() < 1e-9 && (p1_rot[1] - 4.0).abs() < 1e-9);

    // Exact "copy" duplicates the line and returns created ids without moving the original.
    let copied: TransformSketchResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "copy".into(),
            entities: Some(vec![line_id]),
            vector: Some(vec![5.0, 0.0]),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!copied.created.unwrap_or_default().is_empty());
    assert_eq!(read_point_cm(&ws, sk, pts[1]), p1_rot);

    // Exact "mirror" reflects across a vertical mirror axis line.
    let axis: AddSketchEntityResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![0.0, 5.0])]),
            ..Default::default()
        },
    )
    .unwrap();
    let mirrored: TransformSketchResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "mirror".into(),
            entities: Some(vec![line_id]),
            mirror_line: axis.entity_id,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(!mirrored.created.unwrap_or_default().is_empty());

    // Unsupported op is rejected clearly.
    let err = call_wire::<_, TransformSketchResult>(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "shear".into(),
            entities: Some(vec![line_id]),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert!(
        err.0
            .contains("move, rotate, copy, mirror, stretch, or scale"),
        "{err:?}"
    );
}

#[test]
fn sketch_transform_supports_stretch_and_scale_with_validation_and_undo() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TransformTestGuids(100);
    let (sk, line_id, pts) = setup_sketch_with_line(&mut ws, &mut guids);
    let circle: AddSketchEntityResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_ENTITY,
        &AddSketchEntityArgs {
            sketch_index: sk,
            kind: "circle".into(),
            points: Some(vec![Some(vec![2.0, 0.0])]),
            radius: "15 mm".into(),
            ..Default::default()
        },
    )
    .unwrap();
    let doc_id = ws.active_document_id().unwrap();

    // Stretch moves only the selected endpoint while leaving the other endpoint anchored.
    let stretched: TransformSketchResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "stretch".into(),
            entities: Some(vec![pts[1]]),
            vector: Some(vec![2.0, 0.0]),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(stretched.created.is_none());
    assert_eq!(read_point_cm(&ws, sk, pts[0]), [1.0, 0.0]);
    assert_eq!(read_point_cm(&ws, sk, pts[1]), [5.0, 0.0]);

    // Undo restores the pre-stretch endpoint.
    ws.undo(doc_id).unwrap();
    assert_eq!(read_point_cm(&ws, sk, pts[1]), [3.0, 0.0]);

    // Scale uniformly scales line endpoints and circle radius about center [1.0, 0.0] by 2x.
    let scaled: TransformSketchResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "scale".into(),
            entities: Some(vec![line_id, circle.entity_id]),
            center: Some(vec![1.0, 0.0]),
            vector: Some(vec![2.0, 2.0]),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(scaled.created.is_none());
    assert_eq!(read_point_cm(&ws, sk, pts[0]), [1.0, 0.0]);
    assert_eq!(read_point_cm(&ws, sk, pts[1]), [5.0, 0.0]);
    let radius = ws
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .sketches()
        .at_wire_index(sk)
        .unwrap()
        .geometry()
        .circles()
        .iter()
        .find(|c| c.id == SketchEntityId(circle.entity_id))
        .unwrap()
        .radius;
    assert!((radius - 3.0).abs() < 1e-9);

    // Undo restores the pre-scale geometry.
    ws.undo(doc_id).unwrap();
    assert_eq!(read_point_cm(&ws, sk, pts[1]), [3.0, 0.0]);

    // Scale also accepts a scalar factor in `angle` with default origin base.
    let _: TransformSketchResult = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_TRANSFORM,
        &TransformSketchArgs {
            sketch_index: sk,
            op: "scale".into(),
            entities: Some(vec![line_id]),
            angle: "2".into(),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(read_point_cm(&ws, sk, pts[0]), [2.0, 0.0]);
    assert_eq!(read_point_cm(&ws, sk, pts[1]), [6.0, 0.0]);

    // Validation rejects non-positive, non-uniform, and missing scale factors.
    for bad in [
        TransformSketchArgs {
            sketch_index: sk,
            op: "scale".into(),
            entities: Some(vec![line_id]),
            vector: Some(vec![0.0, 0.0]),
            ..Default::default()
        },
        TransformSketchArgs {
            sketch_index: sk,
            op: "scale".into(),
            entities: Some(vec![line_id]),
            vector: Some(vec![2.0, 3.0]),
            ..Default::default()
        },
        TransformSketchArgs {
            sketch_index: sk,
            op: "scale".into(),
            entities: Some(vec![line_id]),
            ..Default::default()
        },
        TransformSketchArgs {
            sketch_index: sk,
            op: "stretch".into(),
            entities: Some(vec![pts[1]]),
            ..Default::default()
        },
    ] {
        assert!(
            call_wire::<_, TransformSketchResult>(
                &mut ws,
                &mut guids,
                METHOD_SKETCH_TRANSFORM,
                &bad
            )
            .is_err()
        );
    }
}

#[test]
fn sketch_transform_rejects_non_contract_drag_ops_and_plan_move_preserves_preview() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TransformTestGuids(200);
    let (sk, line_id, pts) = setup_sketch_with_line(&mut ws, &mut guids);
    let _: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_CONSTRAINT,
        &AddConstraintArgs {
            sketch_index: sk,
            kind: "fix".into(),
            entities: Some(vec![pts[0]]),
            ..Default::default()
        },
    )
    .unwrap();
    let _: serde_json::Value = call_wire(
        &mut ws,
        &mut guids,
        METHOD_SKETCH_ADD_CONSTRAINT,
        &AddConstraintArgs {
            sketch_index: sk,
            kind: "horizontal".into(),
            entities: Some(vec![line_id]),
            ..Default::default()
        },
    )
    .unwrap();
    let before = read_point_cm(&ws, sk, pts[1]);
    for non_contract in ["drag", "dragPreview"] {
        let err = call_wire::<_, TransformSketchResult>(
            &mut ws,
            &mut guids,
            METHOD_SKETCH_TRANSFORM,
            &TransformSketchArgs {
                sketch_index: sk,
                op: non_contract.into(),
                entities: Some(vec![pts[1]]),
                vector: Some(vec![2.0, 1.5]),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(
            err.0
                .contains("expected move, rotate, copy, mirror, stretch, or scale"),
            "{err:?}"
        );
    }
    let plan: oblikovati_api::wire::PlanSketchMoveResult = call_wire(
        &mut ws,
        &mut guids,
        oblikovati_api::wire::METHOD_SKETCH_PLAN_MOVE,
        &oblikovati_api::wire::PlanSketchMoveArgs {
            sketch_index: sk,
            entities: Some(vec![pts[1]]),
            vector: Some(vec![2.0, 1.5]),
            dimension_policy: oblikovati_api::types::SKETCH_MOVE_DIMENSION_NEVER,
            geometric_policy: oblikovati_api::types::SKETCH_MOVE_GEOMETRIC_NEVER,
        },
    )
    .unwrap();
    assert_eq!(read_point_cm(&ws, sk, pts[1]), before);
    let preview = ws
        .preview_pending_sketch_move(&plan.token)
        .expect("preserved preview");
    assert_eq!(preview.scope, CertifiedMoveScope::GlobalAffine);
    let solved_end = preview
        .preview_points
        .iter()
        .find(|p| p.id == SketchEntityId(pts[1]))
        .unwrap()
        .position;
    assert!((solved_end[0] - 5.0).abs() < 1e-6 && solved_end[1].abs() < 1e-6);
}
