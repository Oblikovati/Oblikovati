// SPDX-License-Identifier: GPL-2.0-only
use super::super::private_server::PrivateX11Server;
use super::super::{NativeWindow, NativeX11};
use super::*;
use crate::ViewportPhysicalKey;
struct NativeInputFixture {
    window: NativeWindow,
}
impl NativeInputFixture {
    fn new() -> Self {
        Self {
            window: NativeWindow::create(
                NativeX11::open().unwrap(),
                "Oblikovati input acceptance",
                [64, 48],
                false,
            )
            .unwrap(),
        }
    }
    fn on_display(name: &str) -> Self {
        let x11 = NativeX11::open().unwrap();
        let display = Handle::new(
            AspectDisplayConnection::with_display_name(
                &martensite_tkernel::tcollection::AsciiString::from(name),
            )
            .unwrap(),
        );
        Self {
            window: NativeWindow::create_with_display(
                x11,
                display,
                "Oblikovati compose acceptance",
                [64, 48],
                false,
            )
            .unwrap(),
        }
    }
    fn event(&self, kind: i32) -> xlib::XEvent {
        let mut event = xlib::XEvent { pad: [0; 24] };
        event.any.type_ = kind;
        event.any.display = self.window.pointer();
        event.any.window = self.window.window.native_handle();
        event
    }
    fn key(&self, symbol: u32, pressed: bool) -> xlib::XEvent {
        let mut event = self.event(if pressed {
            xlib::KeyPress
        } else {
            xlib::KeyRelease
        });
        event.key.keycode = u32::from(unsafe {
            (self.window.x11.api.XKeysymToKeycode)(self.window.pointer(), u64::from(symbol))
        });
        event
    }
    fn send(&self, mut event: xlib::XEvent, mask: i64) {
        assert_ne!(
            unsafe {
                (self.window.x11.api.XSendEvent)(
                    self.window.pointer(),
                    self.window.window.native_handle(),
                    0,
                    mask,
                    &mut event,
                )
            },
            0
        );
        self.window.sync();
    }
}
#[test]
fn mouse_buttons_copy_positions_and_modifiers_and_ignore_auxiliary_releases() {
    let fixture = NativeInputFixture::new();
    for (number, button) in [
        (1, ViewportButton::Left),
        (2, ViewportButton::Middle),
        (3, ViewportButton::Right),
    ] {
        for pressed in [true, false] {
            check_native_button(&fixture, number, button, pressed);
        }
    }
    let mut event = fixture.event(xlib::ButtonRelease);
    for button in [4, 5, 9] {
        event.button.button = button;
        assert!(translate_native_pointer(fixture.window.pointer(), event).is_none());
    }
}
#[test]
fn a_press_tells_if_it_came_fast_after_the_last_one() {
    let fixture = NativeInputFixture::new();
    let copy = |kind, number, time| {
        let mut event = fixture.event(kind);
        event.button.button = number;
        event.button.time = time;
        // The edge of the window takes a press for itself, to change the size.
        (event.button.x, event.button.y) = (32, 24);
        let events = fixture.window.copy_event(event).unwrap();
        match events.first() {
            Some(ViewportEvent::Input(ViewportInput::RepeatedPress(repeated))) => Some(*repeated),
            _ => None,
        }
    };
    assert_eq!(copy(xlib::ButtonPress, 1, 1000), Some(false));
    assert_eq!(copy(xlib::ButtonRelease, 1, 1040), None);
    assert_eq!(copy(xlib::ButtonPress, 4, 1050), None);
    assert_eq!(copy(xlib::ButtonPress, 1, 1110), Some(true));
}
fn check_native_button(
    fixture: &NativeInputFixture,
    number: u32,
    button: ViewportButton,
    pressed: bool,
) {
    let mut event = fixture.event(if pressed {
        xlib::ButtonPress
    } else {
        xlib::ButtonRelease
    });
    event.button.button = number;
    event.button.x = -10;
    event.button.y = 90;
    event.button.state = xlib::ShiftMask | xlib::ControlMask;
    let expected = expected_button_input(button, pressed);
    assert_eq!(
        fixture.window.translate(event),
        Some(ViewportEvent::Input(expected))
    );
}
fn expected_button_input(button: ViewportButton, pressed: bool) -> ViewportInput {
    ViewportInput::Button {
        button,
        pressed,
        position: [-10, 90],
        modifiers: ViewportModifiers {
            shift: true,
            control: true,
            ..Default::default()
        },
    }
}
#[test]
fn wheel_and_motion_events_are_copied_through_the_actual_native_queue() {
    let fixture = NativeInputFixture::new();
    fixture.window.poll(64).unwrap();
    for (button, notches) in [(4, 1), (5, -1)] {
        let mut event = fixture.event(xlib::ButtonPress);
        event.button.button = button;
        fixture.send(event, xlib::ButtonPressMask);
        let expected = ViewportEvent::Input(ViewportInput::Wheel {
            notches,
            position: [0, 0],
        });
        assert!(fixture.window.poll(64).unwrap().contains(&expected));
    }
    check_native_motion(&fixture);
}
fn check_native_motion(fixture: &NativeInputFixture) {
    let mut event = fixture.event(xlib::MotionNotify);
    event.motion.x = 20;
    event.motion.y = 30;
    event.motion.state = xlib::ShiftMask;
    fixture.send(event, xlib::PointerMotionMask);
    let expected = ViewportEvent::Input(ViewportInput::Motion {
        position: [20, 30],
        modifiers: ViewportModifiers {
            shift: true,
            control: false,
            ..Default::default()
        },
    });
    assert!(fixture.window.poll(64).unwrap().contains(&expected));
}
#[test]
fn navigation_keys_emit_raw_physical_keys_without_hardcoded_command_translation() {
    use x11_dl::keysym;
    let fixture = NativeInputFixture::new();
    for (symbol, expected_key) in [
        (keysym::XK_F2, ViewportPhysicalKey::F2),
        (keysym::XK_F3, ViewportPhysicalKey::F3),
        (keysym::XK_F4, ViewportPhysicalKey::F4),
        (keysym::XK_F6, ViewportPhysicalKey::F6),
        (keysym::XK_F5, ViewportPhysicalKey::F5),
        (keysym::XK_Escape, ViewportPhysicalKey::Escape),
    ] {
        check_mapped_key(&fixture, symbol, expected_key);
    }
    check_unrelated_native_input(&fixture);
}
fn check_unrelated_native_input(fixture: &NativeInputFixture) {
    assert!(
        fixture
            .window
            .translate(fixture.key(x11_dl::keysym::XK_space, true))
            .is_none()
    );
    let event = fixture.event(xlib::Expose);
    assert!(translate_native_pointer(fixture.window.pointer(), event).is_none());
    assert!(copied_button(9).is_none());
}

fn check_mapped_key(fixture: &NativeInputFixture, symbol: u32, key: ViewportPhysicalKey) {
    for pressed in [true, false] {
        let events = fixture
            .window
            .copy_event(fixture.key(symbol, pressed))
            .unwrap();
        assert_eq!(copied_physical(&events), Some((key, pressed)));
        assert_eq!(copied_command(&events), None);
    }
}

#[test]
fn missing_and_foreign_display_pointers_are_declined_before_key_lookup() {
    let fixture = NativeInputFixture::new();
    let mut event = fixture.key(x11_dl::keysym::XK_F2, true);
    event.key.display = std::ptr::null_mut();
    assert!(fixture.window.copy_event(event).unwrap().is_empty());
    event.key.display = std::ptr::dangling_mut();
    assert!(fixture.window.copy_event(event).unwrap().is_empty());
    assert!(translate_native_pointer(std::ptr::null_mut(), event).is_none());
}

#[test]
fn native_chord_keys_preserve_modifiers_and_leave_command_routing_to_command_core() {
    use x11_dl::keysym::{XK_s, XK_y, XK_z};
    let fixture = NativeInputFixture::new();
    for (symbol, expected_key, state, ctrl, shift, alt) in [
        (
            XK_s,
            ViewportPhysicalKey::S,
            xlib::ControlMask,
            true,
            false,
            false,
        ),
        (
            XK_z,
            ViewportPhysicalKey::Z,
            xlib::ControlMask,
            true,
            false,
            false,
        ),
        (
            XK_y,
            ViewportPhysicalKey::Y,
            xlib::ControlMask,
            true,
            false,
            false,
        ),
        (
            XK_z,
            ViewportPhysicalKey::Z,
            xlib::ControlMask | xlib::ShiftMask,
            true,
            true,
            false,
        ),
        (
            XK_s,
            ViewportPhysicalKey::S,
            xlib::ControlMask | xlib::Mod1Mask,
            true,
            false,
            true,
        ),
    ] {
        for pressed in [true, false] {
            let mut event = fixture.key(symbol, pressed);
            event.key.state = state;
            let events = fixture.window.copy_event(event).unwrap();
            assert_eq!(copied_command(&events), None);
            assert!(matches!(
                events.as_slice(),
                [ViewportEvent::Input(ViewportInput::PhysicalKey {
                    layout_key,
                    command: None,
                    pressed: p,
                    modifiers,
                    ..
                })] if *layout_key == expected_key
                    && *p == pressed
                    && modifiers.control == ctrl
                    && modifiers.shift == shift
                    && modifiers.alt == alt
            ));
        }
    }
}

fn copied_physical(events: &[ViewportEvent]) -> Option<(ViewportPhysicalKey, bool)> {
    events.iter().find_map(|event| match event {
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            layout_key,
            pressed,
            ..
        }) => Some((*layout_key, *pressed)),
        _ => None,
    })
}

fn copied_command(events: &[ViewportEvent]) -> Option<(crate::ViewportKey, bool)> {
    events.iter().find_map(|event| match event {
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            command: Some(key),
            pressed,
            ..
        })
        | ViewportEvent::Input(ViewportInput::Key { key, pressed }) => Some((*key, *pressed)),
        _ => None,
    })
}
#[path = "x11_keyboard.rs"]
mod keyboard_tests;
