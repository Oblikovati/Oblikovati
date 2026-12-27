// SPDX-License-Identifier: GPL-2.0-only
//! Acceptance test (#4272): editing a parameter on an open `PartDocument` propagates
//! immutable generation-stamped `Arc<EvaluatedPart>` snapshots to BOTH a consuming
//! `AssemblyDocument` and a consuming `DrawingDocument` with full Undo/Redo consistency.

use oblikovati_api::client::Caller;
use oblikovati_api::types::BASE_VIEW_FRONT;
use oblikovati_assembly::identity_transform;
use oblikovati_drawing::DrawingBaseViewDefinition;
use oblikovati_foundation::{
    DocumentGuid, DocumentId, DocumentKind, GuidSource, IdentityTransitionError,
};
use oblikovati_part::PartFeatureSlice;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{DomainEvent, Workspace, WorkspaceHost};
use serde_json::json;

#[derive(Default)]
struct TestGuids(u64);

impl GuidSource for TestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn rect_sketch_4x3() -> Sketch2D {
    let mut sk = Sketch2D::default();
    let (p1, p2, p3, p4) = (
        SketchEntityId(101),
        SketchEntityId(102),
        SketchEntityId(103),
        SketchEntityId(104),
    );
    sk.add_point(p1, [0.0, 0.0]).unwrap();
    sk.add_point(p2, [4.0, 0.0]).unwrap();
    sk.add_point(p3, [4.0, 3.0]).unwrap();
    sk.add_point(p4, [0.0, 3.0]).unwrap();
    sk.add_line(SketchEntityId(111), [p1, p2]).unwrap();
    sk.add_line(SketchEntityId(112), [p2, p3]).unwrap();
    sk.add_line(SketchEntityId(113), [p3, p4]).unwrap();
    sk.add_line(SketchEntityId(114), [p4, p1]).unwrap();
    sk
}

fn total_part_volume(ws: &Workspace<MemoryDocumentFiles>, part_id: DocumentId) -> f64 {
    ws.dependencies()
        .part_snapshot(part_id)
        .expect("evaluated part snapshot")
        .all_body_volumes()
        .unwrap()
        .iter()
        .map(|(_, _, v)| *v)
        .sum()
}

fn total_assembly_volume(ws: &Workspace<MemoryDocumentFiles>, asm_id: DocumentId) -> f64 {
    ws.dependencies()
        .assembly_snapshot(asm_id)
        .expect("evaluated assembly snapshot")
        .occurrences()
        .iter()
        .flat_map(|o| o.bodies.iter())
        .map(|b| b.properties.geometry.volume)
        .sum()
}

#[test]
fn part_parameter_edit_propagates_to_assembly_and_drawing_with_undo_redo_consistency() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = TestGuids::default();

    let part_id = ws
        .create_document(DocumentKind::Part, "Bracket", "1.0", &mut guids)
        .unwrap();
    ws.edit_part(part_id, "Seed Parametric Extrude", |doc| {
        doc.add_user_parameter("depth", "2 cm")?;
        let sid = doc.add_sketch("Sketch1", SketchPlane::xy(), rect_sketch_4x3())?;
        let req = json!({
            "kind": "extrude",
            "args": {"name": "Extrude1", "sketchIndex": doc.sketches().wire_index(sid).unwrap(), "distance": "depth"}
        });
        let mut svc = oblikovati_part::PartEvaluationService::with_policy(
            oblikovati_drawing::modelling_policy(),
        );
        PartFeatureSlice::dispatch_wire(doc, &mut svc, "features.add", &req.to_string())?;
        Ok(())
    })
    .unwrap();

    let asm_id = ws
        .create_document(DocumentKind::Assembly, "SubAsm", "1.0", &mut guids)
        .unwrap();
    ws.edit_assembly(asm_id, "Place Two Brackets", |doc| {
        doc.place_occurrence("Bracket:1", "bracket.opd", identity_transform())?;
        let mut shifted = identity_transform();
        shifted[3] = 10.0;
        doc.place_occurrence("Bracket:2", "bracket.opd", shifted)?;
        Ok(())
    })
    .unwrap();

    let drw_id = ws
        .create_document(DocumentKind::Drawing, "BracketDrawing", "1.0", &mut guids)
        .unwrap();
    ws.edit_drawing(drw_id, "Add Front Base View", |doc| {
        doc.set_model_reference("bracket.opd").map_err(|e| {
            oblikovati_foundation::DomainError::Validation {
                subject: "drawing".into(),
                expected: e.to_string(),
            }
        })?;
        let view = DrawingBaseViewDefinition::new("Front", BASE_VIEW_FRONT, 1.0, [210.0, 148.5])
            .map_err(|e| oblikovati_foundation::DomainError::Validation {
                subject: "drawing".into(),
                expected: e.to_string(),
            })?;
        doc.add_base_view_definition(0, view).map_err(|e| {
            oblikovati_foundation::DomainError::Validation {
                subject: "drawing".into(),
                expected: e.to_string(),
            }
        })?;
        Ok(())
    })
    .unwrap();

    // Link Part -> Assembly and Part -> Drawing in WorkspaceDependencies.
    ws.link_documents(part_id, asm_id, "bracket.opd").unwrap();
    ws.link_documents(part_id, drw_id, "bracket.opd").unwrap();
    let initial_sync = ws.sync_downstream(part_id).unwrap();
    assert_eq!(initial_sync.refreshed_assemblies, vec![asm_id]);
    assert_eq!(initial_sync.refreshed_drawings, vec![drw_id]);

    let initial_part_vol = total_part_volume(&ws, part_id);
    let initial_asm_vol = total_assembly_volume(&ws, asm_id);
    let initial_drw_gen = ws.dependencies().drawing_source_generation(drw_id).unwrap();
    let initial_drw_lines = ws.dependencies().drawing_views(drw_id).unwrap()[0]
        .lines
        .clone();
    assert!(
        (initial_part_vol - 24.0).abs() < 1e-2,
        "4*3*2 = 24 cm^3, got {initial_part_vol}"
    );
    assert!(
        (initial_asm_vol - 48.0).abs() < 1e-2,
        "2*24 = 48 cm^3, got {initial_asm_vol}"
    );
    assert!(!initial_drw_lines.is_empty());

    // Edit parameter `depth` on the open Part through WorkspaceHost -> auto-propagates downstream!
    ws.set_active_document(part_id).unwrap();
    let mut sub = ws.events().subscribe();
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        let req = serde_json::to_vec(&json!({"name": "depth", "expression": "5 cm"})).unwrap();
        host.call("parameters.set", &req).unwrap();
    }

    let edited_part_vol = total_part_volume(&ws, part_id);
    let edited_asm_vol = total_assembly_volume(&ws, asm_id);
    let edited_drw_gen = ws.dependencies().drawing_source_generation(drw_id).unwrap();
    let edited_drw_lines = ws.dependencies().drawing_views(drw_id).unwrap()[0]
        .lines
        .clone();
    assert!(
        (edited_part_vol - 60.0).abs() < 1e-2,
        "4*3*5 = 60 cm^3, got {edited_part_vol}"
    );
    assert!(
        (edited_asm_vol - 120.0).abs() < 1e-2,
        "2*60 = 120 cm^3, got {edited_asm_vol}"
    );
    assert!(edited_drw_gen > initial_drw_gen);
    assert_ne!(edited_drw_lines, initial_drw_lines);

    let events = ws.events().drain_for(&mut sub);
    assert!(events.iter().any(|e| matches!(
        e,
        DomainEvent::DocumentCommitted { id, kind: DocumentKind::Part, .. } if id == &part_id
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        DomainEvent::DownstreamInvalidated { source, affected, .. }
            if source == &part_id && affected.contains(&asm_id) && affected.contains(&drw_id)
    )));

    // UNDO restores exact prior snapshots across Part, Assembly, and Drawing!
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        host.call("transaction.undo", b"{}").unwrap();
    }
    assert!((total_part_volume(&ws, part_id) - 24.0).abs() < 1e-2);
    assert!((total_assembly_volume(&ws, asm_id) - 48.0).abs() < 1e-2);
    assert_eq!(
        ws.dependencies().drawing_views(drw_id).unwrap()[0].lines,
        initial_drw_lines
    );

    // REDO re-applies exact updated snapshots across Part, Assembly, and Drawing!
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        host.call("transaction.redo", b"{}").unwrap();
    }
    assert!((total_part_volume(&ws, part_id) - 60.0).abs() < 1e-2);
    assert!((total_assembly_volume(&ws, asm_id) - 120.0).abs() < 1e-2);
    assert_eq!(
        ws.dependencies().drawing_views(drw_id).unwrap()[0].lines,
        edited_drw_lines
    );
}
