// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D Sketch Line, Arc, and Silhouette Curve panel interactions (#4431).

use super::*;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DPanelKind};
use oblikovati_workspace::MemoryDocumentFiles;

fn part_runtime(name: &str) -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let _ = call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": name}),
    );
    rt
}

#[test]
fn silhouette_curve_stays_open_on_escape_and_closes_on_cancel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SilhouetteEscPart");
    rt.start_command("Sketch3D.SilhouetteCurve")
        .expect("open Silhouette Curve");
    rt.start_command("Tool.Cancel").expect("Escape key");
    assert_eq!(
        rt.active_sketch3d_panel(),
        Some(Sketch3DPanelKind::SilhouetteCurve)
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Cancel,
    ));
    assert_eq!(rt.active_sketch3d_panel(), None);
}

#[test]
fn arc_first_escape_clears_pick_cue_and_second_closes_tool() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ArcEscCuePart");
    rt.start_command("Sketch3D.Arc").expect("open 3D Arc");
    rt.set_spatial_arc_center_mode(true);
    let _ = rt.handle_sketch3d_viewport_pick("0,0,0", [0.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("2,0,0", [2.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("0,2,0", [0.0, 2.0, 0.0]);
    assert!(rt.spatial_pick_cue().is_some(), "expected arc pick cue");
    rt.escape_active_interaction();
    assert!(rt.spatial_pick_cue().is_none(), "pick cue cleared");
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Arc));
    assert_eq!(rt.status_message(), "Select center");
    rt.escape_active_interaction();
    assert_eq!(rt.active_sketch3d_panel(), None);
}

#[test]
fn coincident_line_endpoints_open_create_line_notice() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("CoincidentLinePart");
    rt.start_command("Sketch3D.Line").expect("open 3D Line");
    let _ = rt.handle_sketch3d_viewport_pick("0,0,0", [0.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("0,0,0", [0.0, 0.0, 0.0]);
    let notice = rt.frame.sheet_notice.as_ref().expect("Create Line notice");
    assert_eq!(notice.title, "Create Line");
    assert!(notice.text.contains("coincident"));
    assert_eq!(notice.answer, "Cancel");
}

#[test]
fn line_dynamic_length_and_chained_segments_commit() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("LineDynChainPart");
    rt.start_command("Sketch3D.Line").expect("open 3D Line");
    let _ = rt.handle_sketch3d_viewport_pick("0,0,0", [0.0, 0.0, 0.0]);
    let edit = PropertyPanelEvent::FieldChanged {
        field_id: "length".into(),
        value: PanelValue::Text("20.000 mm".into()),
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(edit));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Confirm,
    ));
    let count = |rt: &DesktopRuntime<_>| {
        rt.workspace()
            .active_document()
            .unwrap()
            .as_part()
            .unwrap()
            .document()
            .sketches()
            .spatial_sketches()[0]
            .recipe()
            .lines
            .len()
    };
    assert_eq!(count(&rt), 1, "typed length should commit 1 line");
    let _ = rt.handle_sketch3d_viewport_pick("0,0,0", [0.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("2,0,0", [2.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("2,2,0", [2.0, 2.0, 0.0]);
    assert_eq!(count(&rt), 3, "chained 3-point clicks should add 2 lines");
}
