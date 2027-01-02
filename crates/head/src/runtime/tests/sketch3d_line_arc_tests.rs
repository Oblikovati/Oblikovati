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

#[test]
fn spline_right_click_commits_when_two_or_more_points_picked() {
    use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SplineRightClickPart");
    rt.start_command("Sketch3D.Spline").expect("open 3D Spline");
    let _ = rt.handle_sketch3d_viewport_pick("0,0,0", [0.0, 0.0, 0.0]);
    let rclick = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: true,
        position: [300, 300],
        modifiers: ViewportModifiers::default(),
    });
    assert!(
        !rt.try_route_sketch3d_pointer_event(&rclick),
        "right-click with only 1 point must not commit"
    );
    let _ = rt.handle_sketch3d_viewport_pick("1,1,0", [1.0, 1.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("2,0,0", [2.0, 0.0, 0.0]);
    assert!(rt.try_route_sketch3d_pointer_event(&rclick));
    assert_eq!(rt.active_sketch3d_panel(), None);
    let splines = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .sketches()
        .spatial_sketches()[0]
        .splines()
        .len();
    assert_eq!(splines, 1, "right-click with 3 points should commit spline");
}

#[test]
fn spline_snapped_planar_points_infer_external_coincident_constraints() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SplinePlanarCoincidentPart");
    rt.start_command("Sketch3D.Spline").expect("open 3D Spline");
    let _ = rt.handle_sketch3d_viewport_pick("planar_point:1:10", [-1.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("planar_point:2:20", [-0.8, 0.0, 1.5]);
    let _ = rt.handle_sketch3d_viewport_pick("planar_point:3:30", [-0.6, 0.0, 3.0]);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    let constraints = rt
        .workspace()
        .active_document()
        .unwrap()
        .as_part()
        .unwrap()
        .document()
        .sketches()
        .spatial_sketches()[0]
        .constraints()
        .to_vec();
    assert_eq!(constraints.len(), 3);
    assert_eq!(constraints[0].curve.0, 10);
    assert_eq!(constraints[0].external_sketch.map(|s| s.0), Some(1));
    assert_eq!(constraints[1].curve.0, 20);
    assert_eq!(constraints[1].external_sketch.map(|s| s.0), Some(2));
    assert_eq!(constraints[2].curve.0, 30);
    assert_eq!(constraints[2].external_sketch.map(|s| s.0), Some(3));
}

/// The choices were global, thus a second runtime started with those of the first one (review of
/// #4453). The process can have only one window context, so the runtimes come one after the other.
#[test]
fn a_second_runtime_does_not_take_the_choices_of_the_first_one() {
    let _guard = super::lock_gui_runtime();
    let choices = |rt: &DesktopRuntime<MemoryDocumentFiles>| {
        [
            rt.spatial_snap_object(),
            rt.spatial_infer_constraints(),
            rt.spatial_arc_center_mode(),
        ]
    };
    let mut first = part_runtime("FirstPart");
    first.toggle_spatial_snap_object();
    first.toggle_spatial_infer_constraints();
    first.set_spatial_arc_center_mode(true);
    first.set_last_point_vertex_id(7);
    assert_eq!(choices(&first), [false, false, true]);
    drop(first);
    let mut second = part_runtime("SecondPart");
    assert_eq!(choices(&second), [true, true, false]);
    assert_eq!(second.take_last_point_vertex_id(), None);
    second.set_last_point_vertex_id(9);
    assert_eq!(second.take_last_point_vertex_id(), Some(9));
    assert_eq!(second.take_last_point_vertex_id(), None);
}
