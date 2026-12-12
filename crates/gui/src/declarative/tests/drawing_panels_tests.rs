// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for live Drawing view panels and sheet-canvas interaction hooks (#4301).

use super::*;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::FeatureId;

#[test]
fn all_9_drawing_view_panel_kinds_round_trip_command_ids_and_render_in_generic_panel() {
    assert_eq!(DrawingPanelKind::ALL.len(), 9);
    let mut panel = GenericPropertyPanel::default();
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024.0, 768.0];
    ctx.fonts().build_rgba32_texture();

    let edit_mode = ToolLaunchMode::Edit {
        target_id: FeatureId::new(1).unwrap(),
    };
    for &kind in DrawingPanelKind::ALL {
        assert_eq!(
            DrawingPanelKind::from_command_id(kind.command_id()),
            Some(kind)
        );
        assert!(!kind.title().is_empty());
        assert!(!kind.canvas_prompt().is_empty());
        let create_spec = kind.panel_spec(ToolLaunchMode::Create);
        assert_eq!(create_spec.command_id, kind.command_id());
        assert_eq!(create_spec.title, kind.title());
        assert!(!create_spec.sections.is_empty());

        let edit_spec = kind.panel_spec(edit_mode);
        assert_eq!(edit_spec.title, format!("Edit {}", kind.title()));

        panel.open(create_spec);
        assert!(panel.is_open());

        let mut events = Vec::new();
        {
            let ui = ctx.frame();
            panel.draw(ui, None, &mut events);
        }
        let _ = ctx.render();
    }
    assert_eq!(DrawingPanelKind::from_command_id("Drawing.Unknown"), None);
}

#[test]
fn drawing_canvas_interaction_handles_view_hit_test_placement_double_click_and_cancel() {
    let mut hook = DrawingCanvasInteraction::default();
    hook.set_view_hitboxes(vec![DrawingViewHitBox {
        name: "Front".into(),
        min_mm: [80.0, 100.0],
        max_mm: [160.0, 180.0],
    }]);

    // Idle click on empty sheet produces no action; click on Front selects it.
    assert_eq!(hook.handle_click([10.0, 10.0], false), None);
    assert_eq!(
        hook.handle_click([120.0, 140.0], false),
        Some(DrawingCanvasAction::SelectView {
            view_name: "Front".into(),
            sheet_mm: [120.0, 140.0],
        })
    );
    assert_eq!(hook.selected_view(), Some("Front"));

    // Double-click on Front emits EditView.
    assert_eq!(
        hook.handle_click([120.0, 140.0], true),
        Some(DrawingCanvasAction::EditView {
            view_name: "Front".into(),
        })
    );

    // Active SliceView panel records sheet picks and selects hit views.
    hook.activate(DrawingPanelKind::SliceView);
    assert_eq!(hook.active_panel(), Some(DrawingPanelKind::SliceView));
    assert_eq!(hook.active_prompt(), Some("Select the view to slice"));
    assert_eq!(
        hook.handle_click([250.0, 140.0], false),
        Some(DrawingCanvasAction::PlacePoint {
            kind: DrawingPanelKind::SliceView,
            sheet_mm: [250.0, 140.0],
        })
    );
    assert_eq!(
        hook.handle_click([120.0, 140.0], false),
        Some(DrawingCanvasAction::SelectView {
            view_name: "Front".into(),
            sheet_mm: [120.0, 140.0],
        })
    );
    assert_eq!(hook.picks_mm().len(), 2);

    assert_eq!(hook.cancel(), DrawingCanvasAction::Cancel);
    assert_eq!(hook.active_panel(), None);
    assert_eq!(hook.active_prompt(), None);
    assert!(hook.picks_mm().is_empty());
}
