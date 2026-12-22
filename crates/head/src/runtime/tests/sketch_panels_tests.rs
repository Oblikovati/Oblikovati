// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` 2D Sketch panel lifecycle, HUD fields, picks,
//! glyph visibility toggles, and Escape cancellation (#4306).

use super::super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{SketchPanelKind, SketchViewportAction};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_opens_sketch_panels_routes_picks_hud_glyphs_and_cancels() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    assert_eq!(rt.active_sketch_panel(), None);

    rt.start_command("Sketch.Line").expect("start Sketch.Line");
    assert_eq!(rt.active_sketch_panel(), Some(SketchPanelKind::Line));
    assert_eq!(rt.status_message(), SketchPanelKind::Line.viewport_prompt());

    assert_eq!(
        rt.record_sketch_viewport_pick([3.0, 4.0]),
        Some(SketchViewportAction::PlacePoint {
            kind: SketchPanelKind::Line,
            point_cm: [3.0, 4.0],
        })
    );
    assert_eq!(
        rt.commit_sketch_hud_field("length", "50 mm"),
        Some(SketchViewportAction::CommitHudField {
            kind: SketchPanelKind::Line,
            field_id: "length".into(),
            value: "50 mm".into(),
        })
    );

    assert_eq!(
        rt.set_sketch_constraint_glyphs_visible(false),
        SketchViewportAction::ToggleConstraintGlyphs(false)
    );
    assert!(!rt.sketch_panel_interaction().constraint_glyphs_visible());
    assert_eq!(
        rt.set_sketch_dof_glyphs_visible(true),
        SketchViewportAction::ToggleDofGlyphs(true)
    );
    assert!(rt.sketch_panel_interaction().dof_glyphs_visible());

    assert_eq!(rt.cancel_sketch_panel(), SketchViewportAction::Cancel);
    assert_eq!(rt.active_sketch_panel(), None);
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn desktop_runtime_opens_sketch_panel_in_edit_mode_and_emits_accesskit_nodes() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    rt.open_sketch_panel(SketchPanelKind::Offset, ToolLaunchMode::Create);
    assert_eq!(rt.active_sketch_panel(), Some(SketchPanelKind::Offset));
    let mut tree = accesskit::TreeUpdate {
        nodes: vec![(
            accesskit::NodeId(0),
            accesskit::Node::new(accesskit::Role::Window),
        )],
        tree: None,
        tree_id: accesskit::TreeId::ROOT,
        focus: accesskit::NodeId(0),
    };
    rt.append_sketch_accessibility_nodes(&mut tree, [1280, 720]);
    assert!(tree.nodes.len() >= 3);
}

#[test]
fn desktop_runtime_routes_sketch_events_and_commits_all_31_panel_kinds() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let _ = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part", "name": "SketchPanelsPart"}),
    );
    let _ = rt.start_sketch_on_plane("XY").expect("start XY sketch");
    verify_event_driven_line_panel_commit(&mut rt);
    for &kind in SketchPanelKind::ALL {
        rt.open_sketch_panel(kind, ToolLaunchMode::Create);
        let _ = rt.record_sketch_viewport_pick([1.5, 2.5]);
        assert_eq!(
            rt.commit_sketch_panel(),
            Ok(true),
            "failed commit for {kind:?}"
        );
        assert_eq!(rt.active_sketch_panel(), None);
    }
}

fn verify_event_driven_line_panel_commit(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    use oblikovati_command_core::PanelValue;
    use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
    use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

    rt.open_sketch_panel(SketchPanelKind::Line, ToolLaunchMode::Create);
    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: [500, 400],
        modifiers: ViewportModifiers::default(),
    }));
    let _ = rt
        .step_frame([1024, 768], [1.0, 1.0], 1.0 / 60.0)
        .expect("frame");
    assert_eq!(rt.sketch_panel_interaction().picks_cm().len(), 1);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "length".into(),
            value: PanelValue::Expression("35 mm".into()),
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Apply,
    ));
    assert_eq!(rt.active_sketch_panel(), Some(SketchPanelKind::Line));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_sketch_panel(), None);
}

fn part_runtime(name: &str) -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let _ = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part", "name": name}),
    );
    rt
}

#[test]
fn domain_panels_and_repl_tools_symmetrically_cancel_sketch2d_panel() {
    use oblikovati_gui::{AssemblyPanelKind, Sketch3DPanelKind};
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SymSketch2dPart");
    let mode = ToolLaunchMode::Create;
    rt.open_sketch_panel(SketchPanelKind::Line, mode);
    rt.open_assembly_panel(AssemblyPanelKind::Constraint, mode);
    assert_eq!(rt.active_sketch_panel(), None);
    assert_eq!(rt.shell().sketch_panels().active_panel(), None);
    rt.open_sketch_panel(SketchPanelKind::Line, mode);
    assert_eq!(rt.active_assembly_panel(), None);
    rt.open_sketch3d_panel(Sketch3DPanelKind::Transform, mode);
    assert_eq!(rt.active_sketch_panel(), None);
    rt.open_sketch_panel(SketchPanelKind::Line, mode);
    assert_eq!(rt.active_sketch3d_panel(), None);
    rt.start_command("Create.Revolve").expect("start repl tool");
    assert_eq!(rt.active_sketch_panel(), None);
    assert!(rt.workspace().repl().active_tool().is_some());
}

#[test]
fn open_surfacing_panel_after_sketch2d_cancels_sketch_panels_cleanly() {
    use oblikovati_gui::SurfacingPanelKind;
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SurfacingCancelsSketch2d");
    let mode = ToolLaunchMode::Create;
    rt.open_sketch_panel(SketchPanelKind::Line, mode);
    assert_eq!(rt.active_sketch_panel(), Some(SketchPanelKind::Line));
    rt.open_surfacing_panel(SurfacingPanelKind::ZebraAnalysis, mode)
        .expect("open zebra panel");
    assert_eq!(rt.active_sketch_panel(), None);
    assert_eq!(rt.shell().sketch_panels().active_panel(), None);
    assert_eq!(
        rt.active_surfacing_panel(),
        Some(SurfacingPanelKind::ZebraAnalysis)
    );
}

#[test]
fn open_surfacing_panel_error_preserves_prior_sketch_panel_and_property_panel() {
    use oblikovati_gui::SurfacingPanelKind;
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let mode = ToolLaunchMode::Create;
    rt.open_sketch_panel(SketchPanelKind::Line, mode);
    let err = rt.open_surfacing_panel_for_command(
        SurfacingPanelKind::BoundaryPatch,
        "Surface.MissingCommand",
        mode,
    );
    assert!(err.is_err(), "expected error for missing surfacing slice");
    assert_eq!(rt.active_sketch_panel(), Some(SketchPanelKind::Line));
    assert_eq!(
        rt.shell().sketch_panels().active_panel(),
        Some(SketchPanelKind::Line)
    );
    assert!(rt.shell().property_panel().is_open());
    assert_eq!(rt.active_surfacing_panel(), None);
}
