// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` declarative drawing panels, canvas interaction hooks, and
//! AccessKit drawing panel semantics (#4301).

use super::*;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DrawingCanvasAction, DrawingPanelKind, DrawingViewHitBox};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_opens_drawing_panels_routes_canvas_clicks_and_emits_accesskit_prompt() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.set_drawing_view_hitboxes(vec![DrawingViewHitBox {
        name: "Front".into(),
        min_mm: [80.0, 100.0],
        max_mm: [160.0, 180.0],
    }]);

    rt.open_drawing_panel(DrawingPanelKind::SliceView, ToolLaunchMode::Create);
    assert_eq!(rt.active_drawing_panel(), Some(DrawingPanelKind::SliceView));
    assert_eq!(rt.active_drawing_prompt(), Some("Select the view to slice"));
    assert!(rt.shell().property_panel().is_open());

    let tree = rt.accessibility_tree([1280, 800]);
    assert!(
        tree.nodes.iter().any(|(_, n)| n.label() == Some("Slice")),
        "expected AccessKit Dialog node labeled Slice"
    );
    assert!(
        tree.nodes
            .iter()
            .any(|(_, n)| n.value() == Some("Select the view to slice")),
        "expected AccessKit Label node with drawing prompt"
    );

    assert_eq!(
        rt.handle_drawing_canvas_click([120.0, 140.0], false),
        Some(DrawingCanvasAction::SelectView {
            view_name: "Front".into(),
            sheet_mm: [120.0, 140.0],
        })
    );
    assert_eq!(
        rt.handle_drawing_canvas_click([120.0, 140.0], true),
        Some(DrawingCanvasAction::EditView {
            view_name: "Front".into(),
        })
    );
    assert_eq!(rt.active_drawing_panel(), Some(DrawingPanelKind::BaseView));

    assert_eq!(rt.cancel_drawing_panel(), DrawingCanvasAction::Cancel);
    assert_eq!(rt.active_drawing_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
}
