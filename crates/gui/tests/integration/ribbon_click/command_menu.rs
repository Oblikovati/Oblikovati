// SPDX-License-Identifier: GPL-2.0-only
//! The shortcut menu of a built-in ribbon command: its size, its place, and its shortcut.

use super::*;
use oblikovati_gui::GuiAccessibleWidget;

pub(super) fn widget(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    label: &str,
) -> Option<GuiAccessibleWidget> {
    settle_ribbon(engine, request);
    let frame = engine.frame(request).unwrap();
    let mut widgets = frame.accessible_widgets.into_iter();
    widgets.find(|it| it.label == label && !it.is_scrolled_away())
}

pub(super) fn press(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    label: &str,
    button: GuiPointerButton,
) {
    let found = widget(engine, request, label);
    let [left, top, right, bottom] = found
        .unwrap_or_else(|| panic!("{label:?}: no widget"))
        .bounds;
    let middle = [(left + right) / 2., (top + bottom) / 2.];
    request.events = vec![GuiInputEvent::PointerMoved(middle)];
    engine.frame(request).unwrap();
    for pressed in [true, false] {
        request.events = vec![GuiInputEvent::PointerButton { button, pressed }];
        engine.frame(request).unwrap();
    }
    request.events.clear();
}

pub(super) fn part_ribbon() -> (GuiFrameEngine, GuiFrameRequest) {
    let mut request = ribbon_request();
    request.extent = [2200, 1200];
    enter_part(&mut request);
    (GuiFrameEngine::new().unwrap(), request)
}

#[test]
fn the_shell_menu_changes_the_size_of_its_button() {
    let (mut engine, mut request) = part_ribbon();
    let height = |it: GuiAccessibleWidget| it.bounds[3] - it.bounds[1];
    let small = height(widget(&mut engine, &mut request, "Shell").expect("Shell button"));
    press(&mut engine, &mut request, "Shell", GuiPointerButton::Right);
    press(
        &mut engine,
        &mut request,
        "Button Size",
        GuiPointerButton::Left,
    );
    let marked = widget(&mut engine, &mut request, "Standard").expect("size row");
    assert_eq!(marked.checked, Some(true));
    press(&mut engine, &mut request, "Large", GuiPointerButton::Left);
    let large = height(widget(&mut engine, &mut request, "Shell").expect("Shell button"));
    assert!(
        large > 1.5 * small,
        "expected a larger button than {small}, got {large}"
    );
}

#[test]
fn the_shell_menu_adds_its_command_to_the_quick_access_toolbar_once() {
    let (mut engine, mut request) = part_ribbon();
    let shortcut = "Add to Quick Access Toolbar";
    press(&mut engine, &mut request, "Shell", GuiPointerButton::Right);
    press(&mut engine, &mut request, shortcut, GuiPointerButton::Left);
    settle_ribbon(&mut engine, &mut request);
    let frame = engine.frame(&request).unwrap();
    let buttons = frame
        .accessible_widgets
        .iter()
        .filter(|it| it.label == "Shell");
    assert_eq!(buttons.count(), 2);
}

#[test]
fn a_command_moves_to_the_expanded_part_of_its_panel() {
    let (mut engine, mut request) = part_ribbon();
    press(&mut engine, &mut request, "Shell", GuiPointerButton::Right);
    press(
        &mut engine,
        &mut request,
        "Move to Expanded Panel",
        GuiPointerButton::Left,
    );
    assert_eq!(widget(&mut engine, &mut request, "Shell"), None);
}

/// A key went to the 3D view and to the Command Window behind the dialog (#4403).
#[test]
fn the_customize_dialog_keeps_the_keys_while_it_is_in_front() {
    let (mut engine, mut request) = part_ribbon();
    assert!(!engine.frame(&request).unwrap().capture.popup);
    press(
        &mut engine,
        &mut request,
        "Create panel",
        GuiPointerButton::Right,
    );
    press(
        &mut engine,
        &mut request,
        "Customize User Commands",
        GuiPointerButton::Left,
    );
    press(
        &mut engine,
        &mut request,
        "2D Sketches",
        GuiPointerButton::Left,
    );
    settle_ribbon(&mut engine, &mut request);
    assert!(engine.frame(&request).unwrap().capture.popup);
}

/// The window below a panel had no name, and its pin did not tell that it was on (#4404).
#[test]
fn the_additional_commands_of_a_panel_have_a_name_and_a_pin_with_a_state() {
    let (mut engine, mut request) = part_ribbon();
    press(
        &mut engine,
        &mut request,
        "More Modify commands",
        GuiPointerButton::Left,
    );
    assert!(widget(&mut engine, &mut request, "Modify additional commands").is_some());
    assert_eq!(
        widget(&mut engine, &mut request, "Pin").unwrap().checked,
        Some(false)
    );
    press(&mut engine, &mut request, "Pin", GuiPointerButton::Left);
    assert_eq!(
        widget(&mut engine, &mut request, "Pin").unwrap().checked,
        Some(true)
    );
}
