// SPDX-License-Identifier: GPL-2.0-only
//! The additional commands of a panel close with a click beside them, and with the one Escape that
//! closes the menu of a face (#4429).

use super::command_menu::{part_ribbon, press, widget};
use super::*;
use oblikovati_gui::{GuiShellAction, GuiViewportMenu, GuiViewportMenuRow};

const AREA: &str = "Modify additional commands";
const ROW: &str = "Row of the face";

fn face_menu(token: u64) -> GuiViewportMenu {
    GuiViewportMenu {
        token,
        rows: vec![GuiViewportMenuRow::new(ROW, GuiShellAction::Undo)],
        ..Default::default()
    }
}

fn press_escape(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest) {
    for pressed in [true, false] {
        request.events = vec![GuiInputEvent::Key {
            key: GuiKey::Escape,
            pressed,
        }];
        engine.frame(request).unwrap();
    }
    request.events.clear();
}

fn area_with_face_menu() -> (GuiFrameEngine, GuiFrameRequest) {
    let (mut engine, mut request) = part_ribbon();
    let more = "More Modify commands";
    press(&mut engine, &mut request, more, GuiPointerButton::Left);
    request.commands.model_face_chosen = true;
    request.commands.viewport_menu = Some(face_menu(1));
    assert!(widget(&mut engine, &mut request, ROW).is_some());
    (engine, request)
}

#[test]
fn one_escape_closes_the_menu_of_a_face_and_the_open_area() {
    let (mut engine, mut request) = area_with_face_menu();
    assert!(widget(&mut engine, &mut request, AREA).is_some());
    press_escape(&mut engine, &mut request);
    assert!(widget(&mut engine, &mut request, ROW).is_none());
    assert!(widget(&mut engine, &mut request, AREA).is_none());
}

#[test]
fn escape_without_a_menu_leaves_the_area_open() {
    let (mut engine, mut request) = part_ribbon();
    let more = "More Modify commands";
    press(&mut engine, &mut request, more, GuiPointerButton::Left);
    press_escape(&mut engine, &mut request);
    assert!(widget(&mut engine, &mut request, AREA).is_some());
}

/// The window was off in the state, but it stayed on the screen until the next event.
#[test]
fn a_click_beside_the_area_asks_for_the_frame_without_it() {
    let (mut engine, mut request) = part_ribbon();
    let more = "More Modify commands";
    press(&mut engine, &mut request, more, GuiPointerButton::Left);
    assert!(widget(&mut engine, &mut request, AREA).is_some());
    request.events = vec![GuiInputEvent::PointerMoved([1900., 900.])];
    engine.frame(&request).unwrap();
    let button = GuiPointerButton::Left;
    request.events = vec![GuiInputEvent::PointerButton {
        button,
        pressed: true,
    }];
    let frame = engine.frame(&request).unwrap();
    let mut widgets = frame.accessible_widgets.iter();
    assert!(widgets.any(|it| it.label == AREA));
    assert!(frame.activity.pending_layout);
    request.events.clear();
    assert!(widget(&mut engine, &mut request, AREA).is_none());
    assert!(!engine.frame(&request).unwrap().activity.pending_layout);
}
