// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for REPL/panel synchronization, non-point picks, selection clearing,
//! non-XY 3D circles, and 3D sketch scene upload (#4303).

use super::{DesktopRuntime, sketch3d_panels_tests::send_panel_field};
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_gui::{
    DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DPanelKind, Sketch3DTriadAxis,
};
use oblikovati_workspace::MemoryDocumentFiles;

fn part_runtime(name: &str) -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let mut guids = super::DesktopGuidSource::default();
    rt.workspace_mut()
        .create_document(
            oblikovati_foundation::DocumentKind::Part,
            name,
            "0.170.0",
            &mut guids,
        )
        .expect("create part");
    rt
}

#[test]
fn repl_enter_preserves_construction_and_triad_delta_and_selection_clear_syncs_tool() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SyncPanelReplPart");
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "SPLINE3D 0,0,0 1,1,0".into(),
    ));
    send_panel_field(&mut rt, "points", PanelValue::Selection(Vec::new()));
    assert!(rt.sketch3d_panels.picks().is_empty());
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("0,0,0".into()));
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("1,1,0".into()));
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("2,0,0".into()));
    send_panel_field(&mut rt, "construction", PanelValue::Toggle(true));
    assert!(rt.begin_sketch3d_triad_drag(Sketch3DTriadAxis::Z, [0.0; 3]));
    let _ = rt.update_sketch3d_triad_drag([0.0, 0.0, 2.0]);
    let _ = rt.end_sketch3d_triad_drag();
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(String::new()));
    let ents = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_SKETCH3_D_ENTITIES,
        serde_json::json!({"sketchIndex": 0}),
    );
    let list = ents["entities"].as_array().expect("entities");
    let sp = list.iter().find(|e| e["kind"] == "spline").expect("spline");
    assert_eq!(sp["construction"], true);
}

#[test]
fn non_point_picks_do_not_pollute_tool_points_or_replay_into_non_points_selectors() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("NonPointPickPart");
    rt.start_command("Sketch3D.SilhouetteCurve")
        .expect("start silhouette");
    let _ = rt.handle_sketch3d_viewport_pick("face:0", [1.0, 2.0, 3.0]);
    let _ = rt.handle_sketch3d_viewport_pick("axis:z", [0.0, 0.0, 1.0]);
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(String::new()));
    assert_eq!(rt.sketch3d_panels.selector_picks("faces").len(), 1);
    assert_eq!(rt.sketch3d_panels.selector_picks("direction").len(), 1);
}

#[test]
fn circle_panel_supports_yz_plane_and_uploads_sketch3d_ribbons_to_viewport_scene() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("CircleYzScenePart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Circle, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("vertex:1", [0.0, 0.0, 0.0]);
    send_panel_field(&mut rt, "plane", PanelValue::Choice("YZ".into()));
    send_panel_field(&mut rt, "radius", PanelValue::Expression("20 mm".into()));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    let ents = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_SKETCH3_D_ENTITIES,
        serde_json::json!({"sketchIndex": 0}),
    );
    assert_eq!(
        ents["entities"][0]["points"][1],
        serde_json::json!([1.0, 0.0, 0.0])
    );
    assert!(!rt.current_scene().triangles.is_empty());
}
