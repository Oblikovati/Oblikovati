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

fn panel_surface_reqs(
    rt: &DesktopRuntime<MemoryDocumentFiles>,
    kind: Sketch3DPanelKind,
) -> Result<Vec<oblikovati_api::wire::AddSketch3DSurfaceCurveArgs>, String> {
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks::new(
        rt.sketch3d_panels.picks(),
        rt.sketch3d_panels.all_selector_picks(),
    );
    build_surface_curve_requests(0, kind, spec, &picks)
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
    let reqs = panel_surface_reqs(&rt, Sketch3DPanelKind::IntersectionCurve).expect("args");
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
    let missing_dir = panel_surface_reqs(&rt, Sketch3DPanelKind::ProjectToSurface);
    assert!(missing_dir.is_err());
    activate_selector(&mut rt, "direction", SelectorKind::Axis);
    let _ = rt.handle_sketch3d_viewport_pick("origin/axis/z", [0.0; 3]);
    let reqs = panel_surface_reqs(&rt, Sketch3DPanelKind::ProjectToSurface).expect("reqs");
    assert_eq!(reqs.len(), 4);
    assert_eq!(reqs[0].project_direction, Some(vec![0.0, 0.0, 1.0]));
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
    assert_eq!(
        rt.workspace().repl().scrollback().last_command(),
        Some("Sketch3D.Line")
    );
    rt.cancel_sketch3d_panel();
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "LINE3D 0,0,0 10,0,5".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(sketch3d_entity_count(&mut rt), 3);
}

#[test]
fn sketch3d_catalog_line3d_inline_and_enter_to_repeat_work_via_repl() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("RepeatLine3dPart");
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "LINE3D 0,0,0 10,0,5".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(sketch3d_entity_count(&mut rt), 3);
    assert_eq!(
        rt.workspace().repl().scrollback().last_command(),
        Some("Sketch3D.Line")
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(String::new()));
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Line));
    assert!(rt.shell().property_panel().is_open());
}

#[test]
fn partial_inline_repl_args_open_seeded_sketch3d_panel_without_escaping_repl() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("PartialInlinePart");
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "LINE3D 0,0,0".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Line));
    assert_eq!(rt.sketch3d_panels.selector_picks("points").len(), 1);
    assert!(rt.workspace().repl().active_tool().is_some());
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("10,0,5".into()));
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(sketch3d_entity_count(&mut rt), 3);
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "SPLINE3D 0,0,0 1,1,1".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Spline));
    assert_eq!(rt.sketch3d_panels.selector_picks("points").len(), 2);
}

#[test]
fn empty_enter_after_prior_repl_command_preserves_open_sketch3d_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("EmptyEnterPriorReplPart");
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "Create.Revolve".into(),
    ));
    let _ = rt.workspace_mut().escape_command_line();
    rt.open_sketch3d_panel(Sketch3DPanelKind::Transform, ToolLaunchMode::Create);
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(String::new()));
    assert_eq!(
        rt.active_sketch3d_panel(),
        Some(Sketch3DPanelKind::Transform)
    );
    assert!(rt.shell().property_panel().is_open());
}

#[test]
fn sketch3d_repl_and_start_command_enforce_requires_part_document() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    assert!(rt.start_command("LINE3D").is_err());
    assert_eq!(rt.active_sketch3d_panel(), None);
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine("LINE3D".into()));
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert!(rt.status_message().contains("disabled"));
    let _ = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "drawing", "name": "D1"}),
    );
    assert!(rt.start_command("LINE3D").is_err());
    assert_eq!(rt.active_sketch3d_panel(), None);
}

#[test]
fn silhouette_direction_accepts_custom_axis_at_origin_and_rejects_vertex() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("CustomSilDirPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::SilhouetteCurve, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("face:0", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick("Work Axis1", [0.0; 3]);
    let reqs = panel_surface_reqs(&rt, Sketch3DPanelKind::SilhouetteCurve).expect("custom axis");
    assert_eq!(reqs[0].view_dir, None);
    assert_eq!(reqs[0].work_refs, Some(vec!["Work Axis1".into()]));
    activate_selector(&mut rt, "direction", SelectorKind::Axis);
    let _ = rt.handle_sketch3d_viewport_pick("vertex:1", [1.0, 2.0, 3.0]);
    let err = panel_surface_reqs(&rt, Sketch3DPanelKind::SilhouetteCurve)
        .expect_err("raw vertex click must be rejected");
    assert!(err.contains("vertex:1"));
}

fn open_project_along_vector(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    line_id: u64,
    faces: &[&str],
) {
    rt.open_sketch3d_panel(Sketch3DPanelKind::ProjectToSurface, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("xy", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick(&format!("line:{line_id}"), [1.0, 0.0, 2.0]);
    activate_selector(rt, "direction", SelectorKind::Axis);
    let _ = rt.handle_sketch3d_viewport_pick("0,1,1", [0.0; 3]);
    send_selection_edit(rt, "faces", faces);
}

#[test]
fn multi_face_project_along_vector_is_single_undo_and_atomic_on_error() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("AlongVectorMultiFacePart");
    let line_id = create_test_line3d(&mut rt);
    let initial = sketch3d_entity_count(&mut rt);
    open_project_along_vector(&mut rt, line_id, &["xy", "xz"]);
    assert!(rt.commit_sketch3d_panel(false).is_some());
    assert_eq!(sketch3d_entity_count(&mut rt), initial + 2);
    let doc_id = rt.workspace().active_document().expect("doc").id();
    open_project_along_vector(&mut rt, line_id, &["xy", "missing_face"]);
    assert!(rt.commit_sketch3d_panel(false).is_none());
    assert_eq!(sketch3d_entity_count(&mut rt), initial + 2);
    assert!(rt.workspace_mut().redo(doc_id).is_err());
    let _ = rt.workspace_mut().undo(doc_id).expect("single undo");
    assert_eq!(sketch3d_entity_count(&mut rt), initial);
}

fn sketch3d_entity_count(rt: &mut DesktopRuntime<MemoryDocumentFiles>) -> usize {
    let listed = super::call_wire(
        rt,
        oblikovati_api::wire::METHOD_SKETCH3_D_LIST,
        serde_json::json!({}),
    );
    listed["sketches"][0]["entityCount"]
        .as_u64()
        .expect("entityCount") as usize
}

fn submit_repl_lines(rt: &mut DesktopRuntime<MemoryDocumentFiles>, lines: &[&str]) {
    for line in lines {
        let ev = DeclarativeGuiEvent::SubmitCommandLine((*line).into());
        rt.handle_gui_event(&ev);
    }
}

fn wire_submit_repl(rt: &mut DesktopRuntime<MemoryDocumentFiles>, line: &str) -> serde_json::Value {
    super::call_wire(
        rt,
        oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT,
        serde_json::json!({"line": line}),
    )
}

fn edit_panel_field(rt: &mut DesktopRuntime<MemoryDocumentFiles>, id: &str, value: PanelValue) {
    let ev = PropertyPanelEvent::FieldChanged {
        field_id: id.into(),
        value,
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(ev));
}

#[test]
fn promoted_spline3d_and_cvspline3d_commit_on_enter_and_circle3d_commits_inline() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("PromotedSplineEnterPart");
    submit_repl_lines(&mut rt, &["SPLINE3D 0,0,0 1,1,1"]);
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Spline));
    submit_repl_lines(&mut rt, &[""]);
    assert!(rt.status_message().contains("expected >= 3"));
    submit_repl_lines(&mut rt, &["2,0,2", ""]);
    assert_eq!(rt.active_sketch3d_panel(), None);
    let after_spline = sketch3d_entity_count(&mut rt);
    assert_eq!(after_spline, 4);
    submit_repl_lines(&mut rt, &["CVSPLINE3D 0,0,0 1,2,0 2,0,1", ""]);
    assert_eq!(sketch3d_entity_count(&mut rt), after_spline + 4);
    submit_repl_lines(&mut rt, &["CIRCLE3D 0,0,0 5"]);
    assert_eq!(sketch3d_entity_count(&mut rt), after_spline + 5);
}

#[test]
fn dispatch_wire_command_line_submit_promotes_and_commits_spline3d() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("WireDispatchReplPart");
    let open = wire_submit_repl(&mut rt, "SPLINE3D 0,0,0 1,1,1");
    assert!(open["error"].as_str().unwrap_or("").is_empty());
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Spline));
    let _ = wire_submit_repl(&mut rt, "2,0,2");
    let done = wire_submit_repl(&mut rt, "");
    assert!(done["error"].as_str().unwrap_or("").is_empty());
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(sketch3d_entity_count(&mut rt), 4);
}

#[test]
fn promoted_spline3d_viewport_pick_commits_on_enter_and_preserves_panel_state() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("PromotedPickEnterPart");
    submit_repl_lines(&mut rt, &["SPLINE3D 0,0,0 1,1,1"]);
    let _ = rt.handle_sketch3d_viewport_pick("vertex:3", [2.0, 0.0, 2.0]);
    edit_panel_field(&mut rt, "construction", PanelValue::Toggle(true));
    submit_repl_lines(&mut rt, &["3,1,0"]);
    assert_eq!(rt.sketch3d_panels.picks().len(), 4);
    assert_eq!(rt.sketch3d_panels.field("construction"), Some("true"));
    submit_repl_lines(&mut rt, &[""]);
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(sketch3d_entity_count(&mut rt), 5);
}

#[test]
fn circle_panel_ok_commits_real_spatial_sketch_circle() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("CirclePanelOkPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Circle, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("vertex:1", [1.0, 2.0, 3.0]);
    edit_panel_field(&mut rt, "radius", PanelValue::Expression("25 mm".into()));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_sketch3d_panel(), None);
    let ents = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_SKETCH3_D_ENTITIES,
        serde_json::json!({"sketchIndex": 0}),
    );
    let list = ents["entities"].as_array().expect("entities");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["kind"], "circle");
    assert_eq!(list[0]["radius"].as_f64(), Some(2.5));
}
