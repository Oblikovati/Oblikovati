// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry Format window without a host.
use super::*;

fn dashed() -> GuiCurveFormatWindow {
    GuiCurveFormatWindow {
        style: GuiSketchLineStyle {
            line_type: Some("Dashed".into()),
            ..Default::default()
        },
        shows_formats: true,
        file: "Standard line types".into(),
        available: vec![GuiLineTypeRow {
            name: "CENTER".into(),
            description: "Center ____ _ ____".into(),
        }],
        ..Default::default()
    }
}

/// Draw some frames of the window, and collect what it asks for.
fn draw(ui_state: &mut CurveFormatUi, shown: Option<GuiCurveFormatWindow>) -> Vec<GuiShellAction> {
    let mut ctx = crate::test_context::create();
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let state = GuiCommandState {
        curve_format: shown,
        ..Default::default()
    };
    let mut actions = Vec::new();
    ui_state.sync_before_docking(&state);
    for _ in 0..3 {
        ui_state.draw(ctx.frame(), &state, &mut actions);
        ctx.render();
    }
    actions
}

#[test]
fn an_unused_window_and_its_dialogs_change_nothing() {
    let mut window = CurveFormatUi::default();
    assert!(draw(&mut window, None).is_empty());
    assert!(!window.dock.is_requested());
    window.line_types.open_all();
    assert!(draw(&mut window, Some(dashed())).is_empty());
    assert!(window.dock.is_requested());
}

#[test]
fn each_choice_is_one_change() {
    let shown = dashed();
    let mut lists = StyleLists::new(shown.style.clone(), shown.varies);
    assert!(changes(&shown, &lists).is_empty());
    lists.style.color = Some([255, 0, 0]);
    let red = GuiCurveFormatAction::SetColor(Some([255, 0, 0]));
    assert_eq!(changes(&shown, &lists), [red]);
}

#[test]
fn the_default_of_lines_with_different_values_is_a_change() {
    let mut shown = dashed();
    shown.style.line_type = None;
    shown.varies.line_type = true;
    let lists = StyleLists::new(shown.style.clone(), GuiStyleVaries::default());
    let default = GuiCurveFormatAction::SetLineType(None);
    assert_eq!(changes(&shown, &lists), [default]);
}
