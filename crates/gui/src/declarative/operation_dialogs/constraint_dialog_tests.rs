// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the Help toggle on the Create Constraint modal dialog (#4429).

use super::*;
use crate::{GuiInputEvent, GuiPointerButton};

fn render(
    ctx: &mut crate::test_context::TestContext,
    dialog: &mut ConstraintDialogUi,
    state: &GuiCommandState,
    events: &[GuiInputEvent],
    actions: &mut Vec<GuiShellAction>,
) -> Vec<crate::GuiAccessibleWidget> {
    ctx.io_mut().delta_time = 1. / 60.;
    for event in events {
        crate::input::apply_input(ctx.io_mut(), event, [1.; 2]);
    }
    let guard = crate::accessibility::begin_frame_capture();
    let ui = ctx.frame();
    dialog.draw(ui, state, actions);
    ctx.render();
    crate::accessibility::finish_frame_capture(guard, [1., 1.])
}

#[test]
fn constraint_notice_exposes_help_and_toggles_explanation() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 720.];
    ctx.fonts().build_rgba32_texture();
    let state = GuiCommandState {
        constraint_dialog: Some(GuiConstraintDialogState {
            kind: GuiConstraintDialogKind::AlreadyExists,
        }),
        ..Default::default()
    };
    let mut dialog = ConstraintDialogUi::default();
    let mut actions = Vec::new();
    let mut widgets = Vec::new();
    for _ in 0..3 {
        widgets = render(&mut ctx, &mut dialog, &state, &[], &mut actions);
    }
    let help = widgets
        .iter()
        .find(|w| w.label == "Help")
        .expect("expected Help button on constraint notice");
    let center = [
        (help.bounds[0] + help.bounds[2]) * 0.5,
        (help.bounds[1] + help.bounds[3]) * 0.5,
    ];
    assert!(!dialog.show_help);
    let move_ev = [GuiInputEvent::PointerMoved(center)];
    let press_ev = [GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed: true,
    }];
    let release_ev = [GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed: false,
    }];
    render(&mut ctx, &mut dialog, &state, &move_ev, &mut actions);
    render(&mut ctx, &mut dialog, &state, &press_ev, &mut actions);
    render(&mut ctx, &mut dialog, &state, &release_ev, &mut actions);
    assert!(actions.is_empty(), "Help should not dismiss: {actions:?}");
    assert!(dialog.show_help);
    let after = render(&mut ctx, &mut dialog, &state, &[], &mut actions);
    assert!(
        after
            .iter()
            .any(|w| w.label.contains("already has this constraint")),
        "expected inline help explanation after clicking Help"
    );
}

#[test]
fn the_notice_of_the_cut_edges_tells_the_sketch_and_the_cause() {
    let state = GuiCommandState::default();
    let kind = GuiConstraintDialogKind::NoCutEdges(DocumentSketchId(4));
    let (label, cause) = failure_tree(kind, &state).expect("a cause");
    assert_eq!(label, "Problems while building the sketch");
    assert!(cause.contains("did not produce any output geometry"));
}

fn click(
    ctx: &mut crate::test_context::TestContext,
    dialog: &mut ConstraintDialogUi,
    state: &GuiCommandState,
    [left, top, right, bottom]: [f32; 4],
) {
    let place = [(left + right) * 0.5, (top + bottom) * 0.5];
    let button = |pressed| GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed,
    };
    for event in [
        GuiInputEvent::PointerMoved(place),
        button(true),
        button(false),
    ] {
        render(ctx, dialog, state, &[event], &mut Vec::new());
    }
}

#[test]
fn a_new_notice_starts_with_its_cause_closed() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 720.];
    ctx.fonts().build_rgba32_texture();
    let kind = GuiConstraintDialogKind::NoCutEdges(DocumentSketchId(4));
    let shown = GuiCommandState {
        constraint_dialog: Some(GuiConstraintDialogState { kind }),
        ..Default::default()
    };
    let mut dialog = ConstraintDialogUi::default();
    let has_cause = |widgets: &[crate::GuiAccessibleWidget]| {
        let mut labels = widgets.iter().map(|widget| &widget.label);
        labels.any(|label| label.contains("did not produce"))
    };
    for _ in 0..2 {
        let mut widgets = Vec::new();
        for _ in 0..3 {
            widgets = render(&mut ctx, &mut dialog, &shown, &[], &mut Vec::new());
        }
        assert!(!has_cause(&widgets));
        let row = widgets.iter().find(|it| it.label.starts_with("Problems"));
        click(&mut ctx, &mut dialog, &shown, row.expect("a row").bounds);
        let opened = render(&mut ctx, &mut dialog, &shown, &[], &mut Vec::new());
        assert!(has_cause(&opened));
        let closed = GuiCommandState::default();
        for _ in 0..2 {
            render(&mut ctx, &mut dialog, &closed, &[], &mut Vec::new());
        }
    }
}
