// SPDX-License-Identifier: GPL-2.0-only
//! A click counts also when a slow frame receives all its events together (#4308).

use super::*;
use oblikovati_gui::GuiShellAction;
use oblikovati_viewport::ViewportButton;

const EXTENT: [u32; 2] = [1440, 900];

fn step(desktop: &mut DesktopRuntime<MemoryDocumentFiles>) {
    desktop.step_frame(EXTENT, [1.; 2], 1. / 60.).unwrap();
}

/// The middle of the control that the window reports with this name.
fn place_of(desktop: &DesktopRuntime<MemoryDocumentFiles>, label: &str) -> Option<[i32; 2]> {
    let widgets = &desktop.frame.accessible_widgets;
    let found = widgets.iter().find(|widget| widget.label == label)?;
    let [left, top, right, bottom] = found.bounds;
    Some([(left + right) as i32 / 2, (top + bottom) as i32 / 2])
}

fn button(position: [i32; 2], pressed: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn motion(position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })
}

#[test]
fn a_move_and_a_click_in_one_slow_frame_open_the_ribbon_tab() {
    let _gui = super::lock_gui_runtime();
    let files = MemoryDocumentFiles::default();
    let mut desktop = DesktopRuntime::new(files, "0.171.0").expect("runtime");
    desktop.run_action(&GuiShellAction::NewPart).unwrap();
    (0..6).for_each(|_| step(&mut desktop));
    // The fault needs a pointer that comes from another control.
    let sketch = place_of(&desktop, "Sketch").expect("the Sketch tab");
    desktop.push_viewport_event(motion(sketch));
    (0..3).for_each(|_| step(&mut desktop));
    let view = place_of(&desktop, "View").expect("the View tab");
    assert_eq!(place_of(&desktop, "Switch"), None);
    for event in [motion(view), button(view, true), button(view, false)] {
        desktop.push_viewport_event(event);
    }
    assert!(desktop.has_waiting_events());
    (0..6).for_each(|_| step(&mut desktop));
    assert!(
        place_of(&desktop, "Switch").is_some(),
        "expected the View panels"
    );
}

/// The wheel went to the panel that the pointer had just left (#4308).
#[test]
fn a_move_off_a_panel_and_a_wheel_turn_in_one_slow_frame_zoom_the_view() {
    let _gui = super::lock_gui_runtime();
    let files = MemoryDocumentFiles::default();
    let mut desktop = DesktopRuntime::new(files, "0.171.0").expect("runtime");
    desktop.run_action(&GuiShellAction::NewPart).unwrap();
    (0..6).for_each(|_| step(&mut desktop));
    let sketch = place_of(&desktop, "Sketch").expect("the Sketch tab");
    desktop.push_viewport_event(motion(sketch));
    (0..3).for_each(|_| step(&mut desktop));
    let before = desktop.workspace.camera().eye;
    let model = [800, 500];
    let wheel = ViewportInput::Wheel {
        notches: 3,
        position: model,
    };
    desktop.push_viewport_event(motion(model));
    desktop.push_viewport_event(ViewportEvent::Input(wheel));
    (0..3).for_each(|_| step(&mut desktop));
    assert_ne!(desktop.workspace.camera().eye, before);
}

#[test]
fn a_press_waits_one_frame_only_after_a_move() {
    let place = [40, 50];
    let mut moved = vec![motion(place), button(place, true), button(place, false)];
    let first = crate::runtime::frame_events::take_frame_events(&mut moved, false);
    assert_eq!(first, [motion(place)]);
    let second = crate::runtime::frame_events::take_frame_events(&mut moved, false);
    assert_eq!(second, [button(place, true), button(place, false)]);
    assert!(moved.is_empty());
}

/// A dialog stopped before the place where the user released it (#4429).
#[test]
fn a_release_waits_for_the_last_part_of_a_drag() {
    let (start, end) = ([40, 50], [80, 90]);
    let mut events = vec![button(start, true), motion(end), button(end, false)];
    let first = crate::runtime::frame_events::take_frame_events(&mut events, false);
    assert_eq!(first, [button(start, true), motion(end)]);
    let second = crate::runtime::frame_events::take_frame_events(&mut events, false);
    assert_eq!(second, [button(end, false)]);
}

fn repeated(repeated: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::RepeatedPress(repeated))
}

#[test]
fn a_second_press_waits_for_its_own_frame() {
    let place = [40, 50];
    let click = |is_second| {
        [
            repeated(is_second),
            button(place, true),
            button(place, false),
        ]
    };
    let mut events = [click(false), click(true)].concat();
    let first = crate::runtime::frame_events::take_frame_events(&mut events, false);
    assert_eq!(first, click(false));
    let second = crate::runtime::frame_events::take_frame_events(&mut events, false);
    assert_eq!(second, click(true));
}

fn key(key: ViewportPhysicalKey) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        command: None,
        pressed: true,
        modifiers: ViewportModifiers::default(),
    })
}

#[test]
fn a_key_waits_for_the_click_before_it_only() {
    let (place, f8) = ([40, 50], key(ViewportPhysicalKey::F8));
    let click = [button(place, true), button(place, false)];
    let mut events = [&[f8][..], &click, &[f8]].concat();
    let first = crate::runtime::frame_events::take_frame_events(&mut events, false);
    assert_eq!(first, [f8, click[0], click[1]]);
    let still_open = crate::runtime::frame_events::take_frame_events(&mut events, true);
    assert_eq!(still_open, []);
    let second = crate::runtime::frame_events::take_frame_events(&mut events, false);
    assert_eq!(second, [f8]);
}

/// The key ran first, and then the click selected the face again (#4429).
#[test]
fn escape_after_a_click_in_one_slow_frame_clears_the_selection() {
    let _gui = super::lock_gui_runtime();
    let mut desktop = super::model_selection_tests::runtime_over_box();
    let face = [720, 450];
    desktop.push_viewport_event(motion(face));
    (0..3).for_each(|_| step(&mut desktop));
    let click = [button(face, true), button(face, false)];
    for event in click {
        desktop.push_viewport_event(event);
    }
    (0..6).for_each(|_| step(&mut desktop));
    assert!(
        !desktop.selected_model_items().is_empty(),
        "the click selects"
    );
    desktop.push_viewport_event(key(ViewportPhysicalKey::Escape));
    (0..3).for_each(|_| step(&mut desktop));
    for event in [click[0], click[1], key(ViewportPhysicalKey::Escape)] {
        desktop.push_viewport_event(event);
    }
    (0..8).for_each(|_| step(&mut desktop));
    assert!(
        desktop.selected_model_items().is_empty(),
        "Escape came last"
    );
}
