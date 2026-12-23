// SPDX-License-Identifier: GPL-2.0-only
//! A drawing window shows its sheet, takes the shared controls, and has the menu of its tab.

use super::*;
use crate::{GuiDrawingSheet, GuiFrameEngine, GuiFrameRequest, GuiPointerButton, GuiSheetStroke};
use oblikovati_api::wire::CloseDocumentArgs;
use std::sync::Arc;

const DRAWING: u64 = 7;
const PART: u64 = 3;
const WINDOW: GuiDrawingWindowFrame = GuiDrawingWindowFrame {
    extent: [900, 600],
    backing_scale: 1.,
    delta_seconds: 1. / 60.,
};

fn document(id: u64, kind: &str) -> DocumentInfo {
    DocumentInfo {
        id,
        name: format!("{kind}{id}"),
        type_: kind.into(),
        visible: true,
        ..DocumentInfo::default()
    }
}

fn state(active: u64) -> GuiCommandState {
    let sheet = GuiDrawingSheet {
        size_mm: [420., 297.],
        strokes: vec![GuiSheetStroke {
            points_mm: vec![[100., 100.], [300., 200.]],
            hidden: false,
        }],
        ..GuiDrawingSheet::default()
    };
    GuiCommandState {
        documents: vec![document(PART, "part"), document(DRAWING, "drawing")],
        document: Some(active),
        drawing_sheets: [(DRAWING, Arc::new(sheet))].into(),
        ..GuiCommandState::default()
    }
}

/// Move to `at`, press, and let go, each in its own frame as a real mouse does.
fn click(
    drawing: &mut GuiDetachedDrawing,
    state: &GuiCommandState,
    at: [f32; 2],
    button: GuiPointerButton,
) -> Vec<GuiShellAction> {
    let press = |pressed| GuiInputEvent::PointerButton { button, pressed };
    let steps = [GuiInputEvent::PointerMoved(at), press(true), press(false)];
    let mut actions = Vec::new();
    for step in steps {
        actions.extend(drawing.frame(WINDOW, state, &[step]).unwrap().actions);
        actions.extend(drawing.frame(WINDOW, state, &[]).unwrap().actions);
    }
    actions
}

#[test]
fn the_first_click_takes_the_shared_controls_and_the_next_picks_on_the_sheet() {
    let mut drawing = GuiDetachedDrawing::new(DRAWING).unwrap();
    let middle = [450., 310.];
    let taken = click(&mut drawing, &state(PART), middle, GuiPointerButton::Left);
    let activate = GuiShellAction::ActivateDocument(ActivateDocumentArgs { id: DRAWING });
    assert_eq!(taken, [activate]);
    let mut drawing = GuiDetachedDrawing::new(DRAWING).unwrap();
    let picked = click(
        &mut drawing,
        &state(DRAWING),
        middle,
        GuiPointerButton::Left,
    );
    let [GuiShellAction::PickSheet(pick)] = picked[..] else {
        panic!("{picked:?}: expected one pick on the sheet");
    };
    assert_eq!((pick.drawing, pick.double_click), (DRAWING, false));
    assert!((pick.sheet_mm[0] - 210.).abs() < 1., "{pick:?}");
    assert!((pick.sheet_mm[1] - 148.5).abs() < 12., "{pick:?}");
}

#[test]
fn the_tab_has_its_menu() {
    let mut drawing = GuiDetachedDrawing::new(DRAWING).unwrap();
    let state = state(PART);
    let tab = [30., 16.];
    assert!(click(&mut drawing, &state, tab, GuiPointerButton::Right).is_empty());
    let first_row = [tab[0] + 20., tab[1] + 16.];
    let chosen = click(&mut drawing, &state, first_row, GuiPointerButton::Left);
    let close = GuiShellAction::CloseDocument(CloseDocumentArgs {
        id: DRAWING,
        force: false,
    });
    assert!(chosen.contains(&close), "{chosen:?}");
}

#[test]
fn a_drawing_window_and_the_main_window_draw_in_turn() {
    let mut main = GuiFrameEngine::new().unwrap();
    let mut drawing = GuiDetachedDrawing::new(DRAWING).unwrap();
    let request = GuiFrameRequest {
        extent: [1280, 800],
        events: Vec::new(),
        commands: state(PART),
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
    };
    for _ in 0..2 {
        assert_eq!(main.frame(&request).unwrap().draws.extent, [1280, 800]);
        let frame = drawing.frame(WINDOW, &request.commands, &[]).unwrap();
        assert_eq!(frame.draws.extent, WINDOW.extent);
        assert!(!frame.draws.batches.is_empty());
    }
}

#[test]
fn the_text_follows_the_pixel_density_of_the_monitor() {
    let mut drawing = GuiDetachedDrawing::new(DRAWING).unwrap();
    let state = state(DRAWING);
    let normal = drawing.frame(WINDOW, &state, &[]).unwrap().draws.resources;
    let dense = GuiDrawingWindowFrame {
        backing_scale: 1.5,
        ..WINDOW
    };
    let sharp = drawing.frame(dense, &state, &[]).unwrap().draws.resources;
    assert_ne!(normal, sharp);
    let again = drawing.frame(WINDOW, &state, &[]).unwrap().draws.resources;
    assert_eq!(normal, again);
    let refused = GuiDrawingWindowFrame {
        backing_scale: f32::NAN,
        ..WINDOW
    };
    assert!(drawing.frame(refused, &state, &[]).is_err());
}
