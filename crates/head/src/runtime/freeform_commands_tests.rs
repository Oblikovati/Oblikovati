// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for contextual Freeform ribbon mode, display toggles, and command panels (#4432).

use super::super::tests::{call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    FreeformGetCageResult, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_FREEFORM_GET_CAGE,
    METHOD_MODEL_SELECT,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiAuthoringContext, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

fn panel_valid(rt: &DesktopRuntime<MemoryDocumentFiles>) -> bool {
    rt.shell()
        .property_panel()
        .active_spec()
        .unwrap()
        .is_valid()
}

fn add_freeform_box(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> u64 {
    let args = json!({
        "kind": "freeformBox",
        "args": { "sizeX": "4 cm", "sizeY": "3 cm", "sizeZ": "2 cm" }
    });
    let reply = call_wire(rt, METHOD_FEATURES_ADD, args);
    reply["id"].as_u64().unwrap()
}

fn get_cage(rt: &mut DesktopRuntime<MemoryDocumentFiles>, id: u64) -> FreeformGetCageResult {
    let reply = call_wire(rt, METHOD_FREEFORM_GET_CAGE, json!({"id": id}));
    serde_json::from_value(reply).unwrap()
}

#[test]
fn freeform_ribbon_mode_toggles_and_unimplemented_refusal() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Freeform.EditForm").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Freeform
    );
    rt.start_command("Freeform.ToggleSmooth").unwrap();
    assert!(!rt.build_frame_commands().freeform_smooth_display());
    rt.start_command("Freeform.ToggleTranslucent").unwrap();
    assert!(rt.build_frame_commands().freeform_display.translucent);
    rt.start_command("Freeform.SelectThrough").unwrap();
    assert!(!rt.build_frame_commands().freeform_display.select_through);
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.shell().property_panel().is_open());
    assert!(rt.status_message().contains("Freeform.EditForm"));
    assert!(rt.status_message().contains("not yet implemented"));
    rt.start_command("Freeform.Finish").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Part
    );
}

#[test]
fn freeform_flatten_and_thicken_dynamic_selectors_and_validation() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Freeform.Flatten").unwrap();
    assert!(!panel_valid(&rt));
    let verts = json!({"refs": [
        "freeform/0/vertex/0",
        "freeform/0/vertex/1",
        "freeform/0/vertex/2",
        "freeform/0/vertex/3"
    ]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, verts);
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "direction".into(),
        value: PanelValue::Choice("Parallel Plane".into()),
    });
    assert!(!panel_valid(&rt));
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["origin/plane/xy"]}),
    );
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.status_message().contains("Freeform.Flatten"));
    assert!(rt.status_message().contains("not yet implemented"));

    rt.start_command("Freeform.Thicken").unwrap();
    assert!(!panel_valid(&rt));
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["freeform/0"]}),
    );
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "direction".into(),
        value: PanelValue::Choice("Axis".into()),
    });
    assert!(!panel_valid(&rt));
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["origin/axis/x"]}),
    );
    assert!(panel_valid(&rt));
}

#[test]
fn freeform_subdivide_crease_add_distance_and_convert_dispatch_real_workspace_ops() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let ff_id = add_freeform_box(&mut rt);
    let doc_id = rt.workspace().active_document_id().unwrap();
    assert_eq!(get_cage(&mut rt, ff_id).level, 0);

    // Subdivide dispatches real freeform.setLevel transaction and participates in undo.
    rt.start_command("Freeform.Subdivide").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}/face/0")]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    assert_eq!(get_cage(&mut rt, ff_id).level, 1);
    rt.workspace_mut().undo(doc_id).unwrap();
    assert_eq!(get_cage(&mut rt, ff_id).level, 0);

    // Crease & Uncrease dispatch real freeform.creaseEdges transactions.
    rt.start_command("Freeform.Crease").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}/edge/0")]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    let creased = get_cage(&mut rt, ff_id).creased_edges.unwrap_or_default();
    assert_eq!(creased.len(), 1);
    assert!((creased[0].sharpness - 1.0).abs() < 1e-9);

    // AddDistance computes real distance from cage vertex to XY plane (not hardcoded 50.000 mm).
    let cage = get_cage(&mut rt, ff_id);
    let verts = cage.vertices.unwrap();
    let (v_idx, v_pt) = verts
        .iter()
        .enumerate()
        .find(|(_, p)| p[2].abs() > 0.1)
        .expect("vertex off XY plane");
    let expected_mm = format!("{:.3} mm", v_pt[2].abs() * 10.0);
    rt.start_command("Freeform.AddDistance").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}/vertex/{v_idx}")]}),
    );
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": ["origin/plane/xy"]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(
        rt.status_message().contains(&expected_mm),
        "expected real distance {expected_mm}, got: {}",
        rt.status_message()
    );
    assert!(!rt.status_message().contains("50.000 mm"));

    // ConvertToNurbs dispatches real freeform.convertToNurbs transaction.
    let before_count = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .features()
        .features()
        .len();
    rt.start_command("Freeform.ConvertToNurbs").unwrap();
    call_wire(
        &mut rt,
        METHOD_MODEL_SELECT,
        json!({"refs": [format!("freeform/{ff_id}")]}),
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    let after_count = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .features()
        .features()
        .len();
    assert_eq!(after_count, before_count + 1);
}

#[test]
fn freeform_match_edge_checks_real_geometry_without_hardcoded_position_branch() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    // Even with Tangent continuity (not Position), missing freeform feature is refused.
    let edges = json!({"refs": ["freeform/99/edge/0", "body/0/edge/0"]});
    call_wire(&mut rt, METHOD_MODEL_SELECT, edges);
    rt.start_command("Freeform.MatchEdge").unwrap();
    assert!(panel_valid(&rt));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.shell().property_panel().is_open());
    assert!(
        !rt.status_message().contains("Applied"),
        "must not claim Applied: {}",
        rt.status_message()
    );
}
