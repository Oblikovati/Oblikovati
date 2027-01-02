// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn translates_pointer_wheel_resize_and_keyboard_events() {
    let down = translate_web_pointer(
        WebPointerEvent {
            kind: WebPointerKind::Down,
            css_x: 10.5,
            css_y: 20.0,
            button: 0,
            modifiers: WebModifiers {
                shift: true,
                ..Default::default()
            },
        },
        2.0,
    )
    .unwrap();
    assert_eq!(
        down,
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: [21, 40],
            modifiers: ViewportModifiers {
                shift: true,
                ..Default::default()
            },
        })
    );
    assert!(
        translate_web_pointer(
            WebPointerEvent {
                kind: WebPointerKind::Up,
                css_x: 1.0,
                css_y: 1.0,
                button: 4,
                modifiers: Default::default(),
            },
            1.0
        )
        .is_none()
    );
    assert!(matches!(
        translate_web_pointer(
            WebPointerEvent {
                kind: WebPointerKind::Move,
                css_x: 5.0,
                css_y: 6.0,
                button: 0,
                modifiers: Default::default(),
            },
            1.0
        ),
        Some(ViewportEvent::Input(ViewportInput::Motion {
            position: [5, 6],
            ..
        }))
    ));
    let wheel = translate_web_wheel(
        WebWheelEvent {
            css_x: 50.0,
            css_y: 25.0,
            delta_y: -120.0,
            delta_mode: 0,
        },
        2.0,
    )
    .unwrap();
    assert_eq!(
        wheel,
        ViewportEvent::Input(ViewportInput::Wheel {
            notches: 1,
            position: [100, 50],
        })
    );
    assert!(
        translate_web_wheel(
            WebWheelEvent {
                css_x: 0.0,
                css_y: 0.0,
                delta_y: 0.0,
                delta_mode: 0,
            },
            1.0
        )
        .is_none()
    );
    assert_eq!(
        translate_web_resize(WebResizeEvent {
            css_width: 640.0,
            css_height: 360.0,
            device_pixel_ratio: 1.5,
        })
        .unwrap(),
        [960, 540]
    );
    assert!(
        translate_web_resize(WebResizeEvent {
            css_width: 0.0,
            css_height: 100.0,
            device_pixel_ratio: 1.0,
        })
        .is_err()
    );
    let typed = translate_web_key(&WebKeyEvent {
        code: "KeyA".into(),
        key: "a".into(),
        pressed: true,
        modifiers: Default::default(),
    });
    assert_eq!(typed.len(), 2);
    assert_eq!(typed[1], ViewportEvent::Input(ViewportInput::Text('a')));
    let undo = translate_web_key(&WebKeyEvent {
        code: "KeyZ".into(),
        key: "z".into(),
        pressed: true,
        modifiers: WebModifiers {
            control: true,
            ..Default::default()
        },
    });
    assert_eq!(undo.len(), 1);
    assert_eq!(translate_dom_code("F4"), Some(ViewportPhysicalKey::F4));
    assert_eq!(
        translate_dom_code("NumpadEnter"),
        Some(ViewportPhysicalKey::KeypadEnter)
    );
    assert_eq!(
        translate_dom_code("BracketLeft"),
        Some(ViewportPhysicalKey::LeftBracket)
    );
    assert_eq!(translate_dom_code("UnknownKey"), None);
}
