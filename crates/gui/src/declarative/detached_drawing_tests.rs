// SPDX-License-Identifier: GPL-2.0-only
//! A drawing window shows its sheet, takes the shared controls, and has the menu of its tab.

use super::*;
use crate::{GuiFrameEngine, GuiFrameRequest, GuiPointerButton};
use oblikovati_api::wire::CloseDocumentArgs;
use oblikovati_foundation::{SheetInk, SheetScene};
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
    let mut sheet = SheetScene::empty("Sheet:1", [420., 297.]);
    let line = vec![[100., 100.], [300., 200.]];
    sheet.strokes.push((SheetInk::Visible, line));
    GuiCommandState {
        documents: vec![document(PART, "part"), document(DRAWING, "drawing")],
        document: Some(active),
        drawing_sheets: [(DRAWING, Ok(Arc::new(sheet)))].into(),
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
fn a_running_tool_gets_the_pointer_and_the_reach_of_the_zoomed_sheet() {
    let mut drawing = GuiDetachedDrawing::new(DRAWING).unwrap();
    let mut state = state(DRAWING);
    let middle = [450., 310.];
    let pick = |actions: Vec<GuiShellAction>| {
        let mut picks = actions.into_iter().filter_map(|action| match action {
            GuiShellAction::PickSheet(pick) => Some(pick),
            _ => None,
        });
        picks.next().expect("a pick on the sheet")
    };
    let far = pick(click(&mut drawing, &state, middle, GuiPointerButton::Left));
    state.sheet_tool.follows_pointer = true;
    let wheel = GuiInputEvent::Wheel([0., 5.]);
    drawing.frame(WINDOW, &state, &[wheel]).unwrap();
    let actions = click(&mut drawing, &state, [460., 310.], GuiPointerButton::Left);
    let points = actions.iter();
    let points = points.filter(|action| matches!(action, GuiShellAction::PointAtSheet(..)));
    assert_eq!(points.count(), 1, "{actions:?}");
    let near = pick(actions);
    let [far_reach, near_reach] = [far, near].map(|pick| pick.mm_per_pixel);
    assert!(near_reach < 0.6 * far_reach, "{near_reach} and {far_reach}");
    let moved = near.sheet_mm[0] - far.sheet_mm[0];
    assert!((moved - 10. * near_reach).abs() < 0.01, "{moved}"); // tol:test
}

#[test]
fn a_tool_for_a_box_gets_two_corners_or_one_point() {
    let mut drawing = GuiDetachedDrawing::new(DRAWING).unwrap();
    let mut state = state(DRAWING);
    state.sheet_tool.drag = Some(crate::GuiSheetDrag::Box);
    let picked = click(&mut drawing, &state, [450., 310.], GuiPointerButton::Left);
    let [GuiShellAction::PickSheet(point)] = picked[..] else {
        panic!("{picked:?}: expected one pick on the sheet");
    };
    assert_eq!(point.from_mm, None);
    let press = |pressed| GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed,
    };
    let to = GuiInputEvent::PointerMoved([550., 390.]);
    let mut picked = Vec::new();
    for step in [press(true), to, press(false)] {
        picked.extend(drawing.frame(WINDOW, &state, &[step]).unwrap().actions);
        picked.extend(drawing.frame(WINDOW, &state, &[]).unwrap().actions);
    }
    let [GuiShellAction::PickSheet(drawn)] = picked[..] else {
        panic!("{picked:?}: expected one box on the sheet");
    };
    assert_eq!(drawn.from_mm, Some(point.sheet_mm));
    assert!(drawn.sheet_mm[0] > point.sheet_mm[0] && drawn.sheet_mm[1] < point.sheet_mm[1]);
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

/// A screen reader found no control of a drawing window, thus also no test could (#4421).
#[test]
fn a_drawing_window_tells_its_tab_and_the_rows_of_its_menu() {
    use crate::GuiAccessibleRole::{ListItem, Tab};
    let mut drawing = GuiDetachedDrawing::new(DRAWING).unwrap();
    let state = state(DRAWING);
    let names = |drawing: &mut GuiDetachedDrawing, role| {
        let shown = drawing.frame(WINDOW, &state, &[]).unwrap();
        let widgets = shown.accessible_widgets.into_iter();
        let same = widgets.filter(|widget| widget.role == role);
        same.map(|widget| widget.label).collect::<Vec<_>>()
    };
    // A tab bar has no width before its second frame.
    names(&mut drawing, Tab);
    assert_eq!(names(&mut drawing, Tab), ["drawing7"]);
    click(&mut drawing, &state, [30., 12.], GuiPointerButton::Right);
    let rows = names(&mut drawing, ListItem);
    assert_eq!(
        rows,
        ["Close", "Close Tabs", "Close All", "Save", "Properties"]
    );
}
