// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative 2D Sketch panels, HUD placement fields, and glyph toggles (#4306).

use super::*;

#[test]
fn all_sketch_panel_kinds_round_trip_command_ids_and_expose_prompts() {
    assert_eq!(SketchPanelKind::ALL.len(), 31);
    for &kind in SketchPanelKind::ALL {
        assert_eq!(
            SketchPanelKind::from_command_id(kind.command_id()),
            Some(kind)
        );
        assert!(!kind.title().is_empty());
        assert!(!kind.viewport_prompt().is_empty());
    }
    assert_eq!(SketchPanelKind::from_command_id("Sketch.Unknown"), None);
}

#[test]
fn sketch_panel_interaction_handles_hud_fields_picks_glyphs_and_cancel() {
    let mut hook = SketchPanelInteraction::default();
    assert_eq!(hook.active_panel(), None);
    assert!(hook.constraint_glyphs_visible());
    assert!(!hook.dof_glyphs_visible());

    hook.activate(SketchPanelKind::Line);
    assert_eq!(hook.active_panel(), Some(SketchPanelKind::Line));
    assert_eq!(hook.active_prompt(), Some("Click start point for line"));
    assert_eq!(hook.hud_fields().len(), 2);

    assert_eq!(
        hook.record_pick([2.5, 4.0]),
        Some(SketchViewportAction::PlacePoint {
            kind: SketchPanelKind::Line,
            point_cm: [2.5, 4.0],
        })
    );
    assert_eq!(hook.picks_cm(), &[[2.5, 4.0]]);

    assert_eq!(
        hook.commit_hud_field("length", "25 mm"),
        Some(SketchViewportAction::CommitHudField {
            kind: SketchPanelKind::Line,
            field_id: "length".into(),
            value: "25 mm".into(),
        })
    );
    assert!(hook.hud_fields()[0].locked);
    assert_eq!(hook.hud_fields()[0].value, "25 mm");

    assert_eq!(
        hook.set_constraint_glyphs_visible(false),
        SketchViewportAction::ToggleConstraintGlyphs(false)
    );
    assert!(!hook.constraint_glyphs_visible());
    assert_eq!(
        hook.set_dof_glyphs_visible(true),
        SketchViewportAction::ToggleDofGlyphs(true)
    );
    assert!(hook.dof_glyphs_visible());

    assert_eq!(hook.cancel(), SketchViewportAction::Cancel);
    assert_eq!(hook.active_panel(), None);
    assert!(hook.picks_cm().is_empty());
    assert!(hook.hud_fields().is_empty());
}

#[test]
fn sketch_panel_commit_and_format_panel_value_preserve_clean_values() {
    use crate::sketch_panels::format_panel_value;
    use oblikovati_command_core::PanelValue;

    assert_eq!(
        format_panel_value(&PanelValue::Expression("25 mm".into())),
        "25 mm"
    );
    assert_eq!(
        format_panel_value(&PanelValue::Text("BlockA".into())),
        "BlockA"
    );
    assert_eq!(
        format_panel_value(&PanelValue::Choice("Circumscribed".into())),
        "Circumscribed"
    );
    assert_eq!(format_panel_value(&PanelValue::Toggle(true)), "true");
    assert_eq!(
        format_panel_value(&PanelValue::Selection(vec![
            "edge/0".into(),
            "edge/1".into()
        ])),
        "edge/0,edge/1"
    );

    let mut hook = SketchPanelInteraction::default();
    hook.activate(SketchPanelKind::Circle);
    let _ = hook.record_pick([1.0, 2.0]);
    assert_eq!(
        hook.commit(true),
        Some(SketchViewportAction::Commit {
            kind: SketchPanelKind::Circle,
            keep_open: true,
        })
    );
    assert_eq!(hook.active_panel(), Some(SketchPanelKind::Circle));
    assert!(hook.picks_cm().is_empty());
    assert_eq!(
        hook.commit(false),
        Some(SketchViewportAction::Commit {
            kind: SketchPanelKind::Circle,
            keep_open: false,
        })
    );
    assert_eq!(hook.active_panel(), None);
}

fn focused(hook: &SketchPanelInteraction) -> Option<&str> {
    hook.focused_hud_field().map(|f| f.id.as_str())
}

#[test]
fn hud_focus_arms_on_first_pick_and_edits_the_buffer() {
    let mut hook = SketchPanelInteraction::default();
    hook.activate(SketchPanelKind::Line);
    assert!(hook.focused_hud_field().is_none());
    assert!(!hook.push_hud_char('1'));
    let _ = hook.record_pick([0.0, 0.0]);
    assert_eq!(focused(&hook), Some("length"));
    for ch in "12.5".chars() {
        assert!(hook.push_hud_char(ch));
    }
    assert!(hook.pop_hud_char());
    assert_eq!(hook.hud_edit_buffer(), "12.");
    assert_eq!(hook.take_hud_edit(), Some(("length".into(), "12.".into())));
}

#[test]
fn hud_focus_cycles_fields_and_clears_on_commit() {
    let mut hook = SketchPanelInteraction::default();
    hook.activate(SketchPanelKind::Line);
    let _ = hook.record_pick([0.0, 0.0]);
    assert!(hook.push_hud_char('3'));
    hook.cycle_hud_focus();
    assert_eq!(focused(&hook), Some("angle"));
    assert_eq!(hook.hud_edit_buffer(), "");
    hook.cycle_hud_focus();
    assert_eq!(focused(&hook), Some("length"));
    let _ = hook.commit(true);
    assert!(hook.focused_hud_field().is_none());
    assert_eq!(hook.hud_edit_buffer(), "");
}

#[test]
fn pick_only_panels_have_no_hud_fields_and_never_take_focus() {
    for kind in [
        SketchPanelKind::Trim,
        SketchPanelKind::Extend,
        SketchPanelKind::Split,
        SketchPanelKind::Mirror,
    ] {
        let mut hook = SketchPanelInteraction::default();
        hook.activate(kind);
        let _ = hook.record_pick([1.0, 1.0]);
        assert!(hook.hud_fields().is_empty(), "{kind:?} must be HUD-less");
        assert!(hook.focused_hud_field().is_none());
        assert!(!hook.focus_hud_field("x"));
        hook.cycle_hud_focus();
        assert_eq!(hook.take_hud_edit(), None);
    }
}

#[test]
fn hud_focus_is_cleared_by_cancel_and_reactivation() {
    let mut hook = SketchPanelInteraction::default();
    hook.activate(SketchPanelKind::Circle);
    assert!(hook.focus_hud_field("diameter"));
    assert!(hook.push_hud_char('9'));
    let _ = hook.cancel();
    assert!(hook.focused_hud_field().is_none());
    assert!(!hook.pop_hud_char());
    hook.activate(SketchPanelKind::Circle);
    assert!(hook.focus_hud_field("diameter"));
    hook.activate(SketchPanelKind::Rectangle);
    assert!(hook.focused_hud_field().is_none());
}

#[test]
fn clear_active_domain_panels_cancels_sketch2d_panels() {
    use crate::GuiFrameEngine;
    use oblikovati_command_core::ToolLaunchMode;
    let mut engine = GuiFrameEngine::new().expect("gui frame engine");
    engine.open_sketch_panel(SketchPanelKind::Line, ToolLaunchMode::Create);
    assert_eq!(
        engine.sketch_panels().active_panel(),
        Some(SketchPanelKind::Line)
    );
    engine.clear_active_domain_panels();
    assert_eq!(engine.sketch_panels().active_panel(), None);
    let spec = SurfacingPanelKind::ZebraAnalysis
        .diagnostic_panel_spec()
        .expect("zebra spec");
    engine.open_sketch_panel(SketchPanelKind::Circle, ToolLaunchMode::Create);
    engine.open_surfacing_panel(SurfacingPanelKind::ZebraAnalysis, spec);
    assert_eq!(engine.sketch_panels().active_panel(), None);
}
