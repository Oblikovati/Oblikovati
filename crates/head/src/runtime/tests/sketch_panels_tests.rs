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
