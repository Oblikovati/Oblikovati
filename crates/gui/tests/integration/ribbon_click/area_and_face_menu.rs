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

fn sketch_ribbon() -> (GuiFrameEngine, GuiFrameRequest) {
    let (engine, mut request) = part_ribbon();
    request.extent = [1440, 900];
    request.commands.authoring = GuiAuthoringContext::Sketch;
    (engine, request)
}

fn open_constrain(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest) {
    let left = GuiPointerButton::Left;
    press(engine, request, "Constrain panel", left);
    press(engine, request, "More Constrain commands", left);
    assert!(widget(engine, request, CONSTRAIN).is_some());
}

const CONSTRAIN: &str = "Constrain additional commands";

#[test]
fn the_second_escape_closes_the_command_menu_and_its_area() {
    let (mut engine, mut request) = sketch_ribbon();
    open_constrain(&mut engine, &mut request);
    let command = "Edit Coordinate System";
    press(&mut engine, &mut request, command, GuiPointerButton::Right);
    let panels = "Show Panels";
    press(&mut engine, &mut request, panels, GuiPointerButton::Left);
    press_escape(&mut engine, &mut request);
    assert!(widget(&mut engine, &mut request, panels).is_some());
    assert!(widget(&mut engine, &mut request, CONSTRAIN).is_some());
    press_escape(&mut engine, &mut request);
    assert!(widget(&mut engine, &mut request, panels).is_none());
    assert!(widget(&mut engine, &mut request, CONSTRAIN).is_none());
}

#[test]
fn the_area_closes_when_the_sketch_is_finished() {
    let (mut engine, mut request) = part_ribbon();
    let more = "More Modify commands";
    press(&mut engine, &mut request, more, GuiPointerButton::Left);
    request.commands.authoring = GuiAuthoringContext::Sketch;
    settle_ribbon(&mut engine, &mut request);
    request.commands.authoring = GuiAuthoringContext::Part;
    assert!(widget(&mut engine, &mut request, AREA).is_none());
}

/// The area of Modify has many rows. It covered the panel, and a click in a field of the panel
/// started a command of the area.
#[test]
fn the_area_does_not_cover_the_panel_of_the_command() {
    let (mut engine, mut request) = part_ribbon();
    request.extent = [1440, 900];
    let mut panel = oblikovati_command_core::PropertyPanelSpec::new("Modify.Shell", "Shell");
    panel.sections = vec![oblikovati_command_core::PanelSection {
        id: "size".into(),
        title: "Size".into(),
        collapsed: false,
        controls: vec![oblikovati_command_core::PanelControlSpec::TextInput {
            id: "thickness".into(),
            label: "Thickness".into(),
            value: "1 mm".into(),
            required: true,
        }],
    }];
    engine.open_property_panel(panel);
    let more = "More Modify commands";
    press(&mut engine, &mut request, more, GuiPointerButton::Left);
    let area = widget(&mut engine, &mut request, AREA)
        .expect("area")
        .bounds;
    let field = widget(&mut engine, &mut request, "Thickness");
    let field = field.expect("field").bounds;
    assert!(area[0] >= field[2], "area {area:?} covers {field:?}");
    let left = GuiPointerButton::Left;
    press(&mut engine, &mut request, "Thickness", left);
    assert!(widget(&mut engine, &mut request, AREA).is_none());
}
