// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for contextual Shape Generator (Analysis) persistence, real mass, and STL export (#4432).

use super::super::tests::{call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_MODEL_SELECT, METHOD_SKETCH_CREATE,
    METHOD_SKETCH_RECTANGLE,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiAuthoringContext, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;
use std::path::Path;

fn create_solid_box_part(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    call_wire(rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let sk = call_wire(rt, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    let sk_idx = sk["sketchIndex"].as_i64().unwrap();
    call_wire(
        rt,
        METHOD_SKETCH_RECTANGLE,
        json!({ "sketchIndex": sk_idx, "width": "10 cm", "height": "5 cm" }),
    );
    call_wire(
        rt,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "extrude",
            "args": { "sketchIndex": sk_idx, "distance": "4 cm" }
        }),
    );
}

#[test]
fn shape_generator_study_persists_in_part_document_and_participates_in_undo() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    create_solid_box_part(&mut rt);
    let doc_id = rt.workspace().active_document_id().unwrap();

    rt.start_command("Analysis.Fixed").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["body/0/face/0"]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());

    let persisted = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .shape_generator_study()
        .expect("study must be persisted on PartDocument");
    assert_eq!(persisted.constraints.len(), 1);

    // Undo reverts the study edit in Workspace transaction history.
    rt.workspace_mut().undo(doc_id).unwrap();
    let after_undo = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .shape_generator_study();
    assert!(after_undo.is_none());

    // Redo restores the persisted constraint.
    rt.workspace_mut().redo(doc_id).unwrap();
    let after_redo = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .shape_generator_study()
        .unwrap();
    assert_eq!(after_redo.constraints.len(), 1);
}

#[test]
fn shape_generator_computes_real_mass_refuses_empty_part_and_exports_real_stl() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    // Empty part (no solid mass) -> refused rather than fabricating 1.0 -> 0.4 kg.
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Analysis.Fixed").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["body/0/face/0"]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    rt.start_command("Analysis.Force").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["body/0/face/1"]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    rt.start_command("Analysis.GenerateShape").unwrap();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "run".into(),
        value: PanelValue::Toggle(true),
    });
    assert!(
        rt.status_message().contains("positive solid mass"),
        "expected refusal on empty part, got: {}",
        rt.status_message()
    );
    drop(rt);

    // Real solid box (10 x 5 x 4 cm = 200 cm^3) -> real mass (not hardcoded 1.000 kg -> 0.400 kg).
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    create_solid_box_part(&mut rt);
    let doc_id = rt.workspace().active_document_id().unwrap();
    let real_mass_kg = rt.workspace_mut().document_mass(doc_id).unwrap().mass_g / 1000.0;
    assert!(real_mass_kg > 0.0);

    rt.start_command("Analysis.Fixed").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["body/0/face/0"]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    rt.start_command("Analysis.Force").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["body/0/face/1"]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    rt.start_command("Analysis.GenerateShape").unwrap();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "run".into(),
        value: PanelValue::Toggle(true),
    });
    let expected_orig = format!("{real_mass_kg:.3} kg");
    assert!(
        rt.status_message().contains(&expected_orig),
        "expected real original mass {expected_orig}, got: {}",
        rt.status_message()
    );
    assert!(
        !rt.status_message().contains("1.000 kg"),
        "must not hardcode 1.000 kg: {}",
        rt.status_message()
    );

    // Promote to STL writes a real STL file into DocumentFiles.
    rt.start_command("Analysis.PromoteShape").unwrap();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "dest".into(),
        value: PanelValue::Choice("STL File".into()),
    });
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "filename".into(),
        value: PanelValue::Text("optimized.stl".into()),
    });
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.status_message().contains("optimized.stl"));
    let exported = rt
        .workspace()
        .files()
        .get(Path::new("optimized.stl"))
        .expect("STL file must be written");
    assert!(!exported.is_empty());

    // Promote to Current Part File persists promotedToPart on PartDocument.
    rt.start_command("Analysis.PromoteShape").unwrap();
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Part
    );
    let study = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .shape_generator_study()
        .unwrap();
    assert!(study.result.as_ref().unwrap().promoted_to_part);
}
