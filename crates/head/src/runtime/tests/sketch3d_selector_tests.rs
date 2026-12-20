// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for per-selector pick routing, `SelectorActivated`, `CurveOnFace`, and
//! `SmoothG2`/`Bend` pick capping on declarative 3D Sketch panels (#4303).

use super::super::{
    DesktopRuntime,
    sketch3d_panels_helpers::{
        Sketch3DPicks, build_bend_entity_args, build_surface_curve_requests,
    },
};
use oblikovati_command_core::{PanelValue, SelectorKind, ToolLaunchMode};
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DPanelKind};
use oblikovati_workspace::MemoryDocumentFiles;

fn part_runtime(name: &str) -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let _ = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part", "name": name}),
    );
    rt
}

fn activate_selector(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    field_id: &str,
    kind: SelectorKind,
) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::SelectorActivated {
            field_id: field_id.into(),
            kind,
        },
    ));
}

#[test]
fn selector_activated_routes_intersection_picks_without_swapping_or_dropping() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("IntersectSelPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::IntersectionCurve, ToolLaunchMode::Create);
    activate_selector(&mut rt, "secondSet", SelectorKind::Face);
    let _ = rt.handle_sketch3d_viewport_pick("yz", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick("xy", [1.0, 0.0, 0.0]);
    activate_selector(&mut rt, "firstSet", SelectorKind::Face);
    let _ = rt.handle_sketch3d_viewport_pick("xz", [2.0, 0.0, 0.0]);
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks {
        all: rt.sketch3d_panels.picks(),
        by_selector: rt.sketch3d_panels.all_selector_picks(),
    };
    let reqs = build_surface_curve_requests(0, Sketch3DPanelKind::IntersectionCurve, spec, &picks)
        .expect("intersection args");
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].face_refs, Some(vec!["xy".into()]));
    assert_eq!(reqs[0].work_refs, Some(vec!["yz".into()]));
    assert_eq!(reqs[1].face_refs, Some(vec!["xz".into()]));
    assert_eq!(reqs[1].work_refs, Some(vec!["yz".into()]));
    assert_eq!(rt.sketch3d_panels.selector_picks("firstSet").len(), 2);
}

#[test]
fn curve_on_face_uses_points_selector_uv_not_face_pick() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("CurveOnFacePart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::CurveOnFace, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("xy", [99.0, 88.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("pt:1", [0.25, 0.5, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("pt:2", [0.75, 0.9, 0.0]);
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks {
        all: rt.sketch3d_panels.picks(),
        by_selector: rt.sketch3d_panels.all_selector_picks(),
    };
    let reqs = build_surface_curve_requests(0, Sketch3DPanelKind::CurveOnFace, spec, &picks)
        .expect("on-face args");
    assert_eq!(reqs[0].face_refs, Some(vec!["xy".into()]));
    assert_eq!(reqs[0].uv, Some(vec![0.25, 0.5, 0.75, 0.9]));
}

#[test]
fn smooth_g2_replaces_capped_selector_picks_without_overflow() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SmoothCapPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::SmoothG2, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("spline:10", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick("line:20", [1.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("line:21", [2.0, 0.0, 0.0]);
    activate_selector(&mut rt, "spline", SelectorKind::Edge);
    let _ = rt.handle_sketch3d_viewport_pick("spline:11", [0.0; 3]);
    assert_eq!(
        rt.sketch3d_panels.selector_picks("spline")[0].1,
        "spline:11"
    );
    assert_eq!(rt.sketch3d_panels.selector_picks("curve")[0].1, "line:21");
    assert_eq!(rt.sketch3d_panels.selector_picks("spline").len(), 1);
    assert_eq!(rt.sketch3d_panels.selector_picks("curve").len(), 1);
}

#[test]
fn bend_caps_lines_selector_to_two_most_recent_picks() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("BendCapPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    for id in ["line:1", "line:2", "line:3"] {
        let _ = rt.handle_sketch3d_viewport_pick(id, [0.0; 3]);
    }
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks {
        all: rt.sketch3d_panels.picks(),
        by_selector: rt.sketch3d_panels.all_selector_picks(),
    };
    let bend = build_bend_entity_args(0, spec, &picks).expect("bend args");
    assert_eq!(bend.lines, Some(vec![2, 3]));
}

#[test]
fn curve_on_face_preserves_full_face_slot_and_stays_on_points_multi_selector() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("FullSlotPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::CurveOnFace, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("xy", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick("pt:1", [0.1, 0.2, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("pt:2", [0.3, 0.4, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("pt:3", [0.5, 0.6, 0.0]);
    assert_eq!(rt.sketch3d_panels.selector_picks("face").len(), 1);
    assert_eq!(rt.sketch3d_panels.selector_picks("face")[0].1, "xy");
    assert_eq!(rt.sketch3d_panels.selector_picks("points").len(), 3);
    assert_eq!(
        rt.shell().property_panel().active_selector(),
        Some("points")
    );
}

#[test]
fn selector_activated_replaces_full_single_slot_even_with_unbounded_sibling() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ReplaceSingleSlotPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::SilhouetteCurve, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("face:1", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick("origin/axis/z", [0.0; 3]);
    activate_selector(&mut rt, "direction", SelectorKind::Axis);
    let _ = rt.handle_sketch3d_viewport_pick("origin/axis/x", [0.0; 3]);
    assert_eq!(rt.sketch3d_panels.selector_picks("faces").len(), 1);
    assert_eq!(
        rt.sketch3d_panels.selector_picks("direction")[0].1,
        "origin/axis/x"
    );
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks::new(
        rt.sketch3d_panels.picks(),
        rt.sketch3d_panels.all_selector_picks(),
    );
    let reqs = build_surface_curve_requests(0, Sketch3DPanelKind::SilhouetteCurve, spec, &picks)
        .expect("silhouette args");
    assert_eq!(reqs[0].view_dir, Some(vec![1.0, 0.0, 0.0]));
}

fn send_selection_edit(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    field_id: &str,
    refs: &[&str],
) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: field_id.into(),
            value: PanelValue::Selection(refs.iter().map(|s| (*s).to_owned()).collect()),
        },
    ));
}

#[test]
fn unbounded_surface_selectors_preserve_all_picks_and_sync_selection_edits() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("UnboundedSelPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::ProjectToSurface, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("face:1", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick("line:10", [1.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("line:11", [2.0, 0.0, 0.0]);
    send_selection_edit(&mut rt, "faces", &["face:1", "face:2"]);
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks::new(
        rt.sketch3d_panels.picks(),
        rt.sketch3d_panels.all_selector_picks(),
    );
    let reqs = build_surface_curve_requests(0, Sketch3DPanelKind::ProjectToSurface, spec, &picks)
        .expect("project requests");
    assert_eq!(reqs.len(), 4);
    assert_eq!(reqs[0].face_refs, Some(vec!["face:1".into()]));
    assert_eq!(reqs[1].face_refs, Some(vec!["face:2".into()]));
    assert_eq!(reqs[0].wrap_plane_ref, "");
    assert_eq!(
        (reqs[0].source_entity_id, reqs[2].source_entity_id),
        (10, 11)
    );
}

fn create_test_line3d(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> u64 {
    let _ = super::call_wire(
        rt,
        oblikovati_api::wire::METHOD_SKETCH3_D_CREATE,
        serde_json::json!({}),
    );
    let line = super::call_wire(
        rt,
        oblikovati_api::wire::METHOD_SKETCH3_D_ADD_ENTITY,
        serde_json::json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0, 2.0], [1.0, 0.0, 2.0]]}),
    );
    line["entityId"].as_u64().expect("line entityId")
}

#[test]
fn multi_face_project_to_surface_commits_cleanly_via_wire() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("MultiFaceProjPart");
    let line_id = create_test_line3d(&mut rt);
    rt.open_sketch3d_panel(Sketch3DPanelKind::ProjectToSurface, ToolLaunchMode::Create);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "output".into(),
            value: PanelValue::Choice("Project to Closest Point".into()),
        },
    ));
    let _ = rt.handle_sketch3d_viewport_pick("xy", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick(&format!("line:{line_id}"), [1.0, 0.0, 2.0]);
    send_selection_edit(&mut rt, "faces", &["xy", "xz"]);
    assert!(rt.commit_sketch3d_panel(false).is_some());
    assert!(rt.active_sketch3d_panel().is_none());
}

#[test]
fn repl_empty_enter_preserves_sketch3d_panel_and_line3d_opens_line_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ReplLine3dPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Transform, ToolLaunchMode::Create);
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(String::new()));
    assert_eq!(
        rt.active_sketch3d_panel(),
        Some(Sketch3DPanelKind::Transform)
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("LINE3D".into()));
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Line));
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "Sketch3D.Arc".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Arc));
}

#[test]
fn start_command_line3d_opens_panel_and_inline_repl_args_do_not_bypass_repl() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("StartLine3dPart");
    rt.start_command("LINE3D").expect("start LINE3D");
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Line));
    assert!(rt.shell().property_panel().is_open());
    rt.cancel_sketch3d_panel();
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "LINE3D 0,0,0 10,0,5".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), None);
}
