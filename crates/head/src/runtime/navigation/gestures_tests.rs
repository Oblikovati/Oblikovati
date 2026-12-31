// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn middle(pressed: bool, position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Middle,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn motion(position: [i32; 2], shift: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers {
            shift,
            ..ViewportModifiers::default()
        },
    })
}

fn arrow(key: ViewportPhysicalKey, control: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        command: None,
        pressed: true,
        modifiers: ViewportModifiers {
            control,
            ..ViewportModifiers::default()
        },
    })
}

#[test]
fn middle_drag_pans_and_shift_orbits() {
    let mut gestures = ViewGestures::default();
    for position in [[1, 1], [5, 5], [9, 9]] {
        let moved = gestures.command(&motion(position, false));
        assert_eq!(moved, None, "no button is down");
        assert!(!gestures.dragging());
    }
    assert_eq!(gestures.command(&middle(true, [10, 10])), None);
    assert!(gestures.dragging());
    assert_eq!(
        gestures.command(&motion([14, 7], false)),
        Some(ViewportNavigation::Pan([4, -3]))
    );
    assert_eq!(
        gestures.command(&motion([24, 7], true)),
        Some(ViewportNavigation::Orbit {
            yaw: -0.1,
            pitch: 0.0
        })
    );
    gestures.command(&middle(false, [24, 7]));
    assert!(!gestures.dragging());
}

/// Alt+Shift+Middle moves the view, and the tool that runs keeps its state (#4405).
#[test]
fn alt_and_shift_together_pan() {
    let mut gestures = ViewGestures::default();
    gestures.command(&middle(true, [10, 10]));
    let modifiers = ViewportModifiers {
        shift: true,
        alt: true,
        ..ViewportModifiers::default()
    };
    let position = [14, 7];
    let moved = ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers,
    });
    assert_eq!(
        gestures.command(&moved),
        Some(ViewportNavigation::Pan([4, -3]))
    );
}

#[test]
fn a_lost_focus_ends_the_drag() {
    let mut gestures = ViewGestures::default();
    gestures.command(&middle(true, [0, 0]));
    gestures.command(&ViewportEvent::Focus(false));
    assert!(!gestures.dragging());
    assert_eq!(gestures.command(&ViewportEvent::Focus(true)), None);
}

#[test]
fn the_wheel_zooms_at_the_pointer() {
    let wheel = ViewportEvent::Input(ViewportInput::Wheel {
        notches: 1,
        position: [3, 4],
    });
    assert_eq!(
        ViewGestures::default().command(&wheel),
        Some(ViewportNavigation::Zoom {
            factor: WHEEL_ZOOM_FACTOR,
            anchor: Some([3, 4])
        })
    );
}

#[test]
fn arrows_turn_the_view_only_without_modifiers() {
    let step = ARROW_STEP_DEGREES.to_radians();
    let turn = |key| arrow_navigation(&arrow(key, false));
    let orbit = |yaw, pitch| Some(ViewportNavigation::Orbit { yaw, pitch });
    assert_eq!(turn(ViewportPhysicalKey::LeftArrow), orbit(-step, 0.0));
    assert_eq!(turn(ViewportPhysicalKey::RightArrow), orbit(step, 0.0));
    assert_eq!(turn(ViewportPhysicalKey::UpArrow), orbit(0.0, -step));
    assert_eq!(turn(ViewportPhysicalKey::DownArrow), orbit(0.0, step));
    assert_eq!(turn(ViewportPhysicalKey::A), None);
    assert_eq!(
        arrow_navigation(&arrow(ViewportPhysicalKey::UpArrow, true)),
        None
    );
    assert_eq!(arrow_navigation(&motion([0, 0], false)), None);
}
