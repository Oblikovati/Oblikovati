// SPDX-License-Identifier: GPL-2.0-only
//! Extended unit tests for multi-selector 3D Sketch pick routing and REPL sync (#4303).

use super::sketch3d_panels_tests::{active_selector_count, all_selector_counts, part_runtime};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DPanelKind};

fn assert_multi_selector_panel_picks(kind: Sketch3DPanelKind, pick_n: usize, expected: &[usize]) {
    let mut rt = part_runtime("MultiSelPart");
    rt.open_sketch3d_panel(kind, ToolLaunchMode::Create);
    for i in 0..pick_n {
        let _ = rt.handle_sketch3d_viewport_pick(&format!("ent:{i}"), [i as f64, 0.0, 0.0]);
    }
    assert_eq!(all_selector_counts(&rt), expected, "{kind:?} counts");
    let panel = rt.shell_mut().property_panel_mut();
    assert!(panel.active_spec().expect("spec").is_valid(), "{kind:?}");
    assert!(panel.trigger_ok().is_some(), "{kind:?} OK enabled");
    assert!(panel.trigger_apply().is_some(), "{kind:?} Apply enabled");
}

#[test]
fn multi_selector_sketch3d_panels_route_picks_and_enable_ok_apply() {
    let _guard = super::lock_gui_runtime();
    assert_multi_selector_panel_picks(Sketch3DPanelKind::SmoothG2, 2, &[1, 1]);
    assert_multi_selector_panel_picks(Sketch3DPanelKind::CurveOnFace, 3, &[1, 2]);
    assert_multi_selector_panel_picks(Sketch3DPanelKind::SilhouetteCurve, 2, &[1, 1]);
    assert_multi_selector_panel_picks(Sketch3DPanelKind::IntersectionCurve, 2, &[1, 1]);
    assert_multi_selector_panel_picks(Sketch3DPanelKind::ProjectToSurface, 2, &[1, 1]);
}

#[test]
fn apply_resets_sketch3d_selector_counts_and_rearms_first_selector() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ApplyResetPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Line, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("v:1", [0.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("v:2", [2.0, 0.0, 0.0]);
    assert_eq!(active_selector_count(&rt), 2);
    assert!(rt.commit_sketch3d_panel(true).is_some());
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Line));
    assert_eq!(active_selector_count(&rt), 0);
    assert_eq!(
        rt.shell().property_panel().active_selector(),
        Some("points")
    );
}

#[test]
fn repl_sync_clears_sketch3d_shell_tag_on_command() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ReplSyncCmdPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Transform, ToolLaunchMode::Create);
    assert_eq!(
        rt.shell().active_sketch3d_panel(),
        Some(Sketch3DPanelKind::Transform)
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "Create.Revolve".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(rt.shell().active_sketch3d_panel(), None);
    assert!(rt.shell().property_panel().is_open());
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Cancel,
    ));
    assert!(!rt.shell().property_panel().is_open());
}

#[test]
fn repl_sync_dismisses_sketch3d_panel_on_none_tool() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ReplSyncNonePart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Transform, ToolLaunchMode::Create);
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "NotACommand".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(rt.shell().active_sketch3d_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
}
