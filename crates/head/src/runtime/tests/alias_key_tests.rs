// SPDX-License-Identifier: GPL-2.0-only
//! Where a key goes between the viewport, a text field, and the Command Window (#4430).

use super::sketch_tool_input_tests::{
    Runtime, active_tool, click, frame, open_sketch, pixel, press,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey as Key,
};

/// Ellipse waits for its first axis, and the user typed a digit in the viewport.
fn ellipse_with_alias() -> Runtime {
    let mut rt = open_sketch();
    rt.start_command("Sketch.Ellipse").expect("Ellipse");
    click(&mut rt, [0.0, 0.0]);
    press(&mut rt, &[Key::Alpha8]);
    settle(&mut rt);
    rt
}

/// The input widget takes the keyboard some frames after the request.
fn settle(rt: &mut Runtime) {
    for _ in 0..4 {
        frame(rt);
    }
}

fn press_left(rt: &mut Runtime, position: [i32; 2]) {
    let button = ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position,
        modifiers: ViewportModifiers::default(),
    };
    rt.try_route_pointer_event(&ViewportEvent::Input(button));
}

/// The scenarios ellipse-12 and ellipse-20.
#[test]
fn one_escape_ends_the_tool_and_the_typed_alias() {
    let _lease = crate::test_context::acquire();
    let mut rt = ellipse_with_alias();
    assert!(rt.frame.want_text_input, "{}", rt.status_message());
    press(&mut rt, &[Key::Escape]);
    settle(&mut rt);
    assert_eq!(active_tool(&rt), None);
    assert_eq!(rt.status_message(), "Ready");
}

/// The scenario precise-input-05: the key comes before the next frame of the field.
#[test]
fn a_key_directly_after_a_click_on_a_field_is_for_the_field() {
    let _lease = crate::test_context::acquire();
    let mut rt = ellipse_with_alias();
    press(&mut rt, &[Key::Escape]);
    settle(&mut rt);
    assert!(!rt.build_router_context().modal_text_focus);
    let mut widgets = rt.frame.accessible_widgets.iter();
    let field = widgets.find(|it| it.label == "Command input");
    let [left, top, right, bottom] = field.expect("the command line").bounds;
    let center = [(left + right) / 2.0, (top + bottom) / 2.0].map(|it| it as i32);
    press_left(&mut rt, center);
    assert!(rt.build_router_context().modal_text_focus);
    let free = pixel(&rt, [2.0, -2.0]);
    press_left(&mut rt, free);
    assert!(!rt.build_router_context().modal_text_focus);
}

/// Clicking "Find in Model Browser" immediately claims text input so fast typing keeps all letters (#4447).
#[test]
fn browser_search_keeps_all_letters_typed_right_after_opening() {
    let _lease = crate::test_context::acquire();
    let mut rt = crate::runtime::DesktopRuntime::new(
        oblikovati_workspace::MemoryDocumentFiles::default(),
        "0.172.0",
    )
    .unwrap();
    super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part", "name": "SearchProbe"}),
    );
    settle(&mut rt);
    let btn = rt
        .frame
        .accessible_widgets
        .iter()
        .find(|w| w.label == "Find in Model Browser")
        .expect("Find in Model Browser button");
    let [l, t, r, b] = btn.bounds;
    let center = [(l + r) / 2.0, (t + b) / 2.0].map(|v| v as i32);
    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::Motion {
        position: center,
        modifiers: ViewportModifiers::default(),
    }));
    frame(&mut rt);
    super::ribbon_area_tests::click(&mut rt, center);
    assert!(
        rt.build_router_context().modal_text_focus,
        "opening browser search must claim modal_text_focus immediately"
    );
    for (key, ch) in [(Key::A, 'a'), (Key::X, 'x'), (Key::I, 'i'), (Key::S, 's')] {
        push_letter(&mut rt, key, ch);
        frame(&mut rt);
    }
    settle(&mut rt);
    let search = rt
        .frame
        .accessible_widgets
        .iter()
        .find(|w| w.label == "Search")
        .expect("Search field");
    assert_eq!(search.value.as_deref(), Some("axis"));
}

fn push_key(rt: &mut Runtime, key: Key, pressed: bool) {
    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        command: None,
        pressed,
        modifiers: ViewportModifiers::default(),
    }));
}

fn push_letter(rt: &mut Runtime, key: Key, letter: char) {
    push_key(rt, key, true);
    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::Text(letter)));
    push_key(rt, key, false);
}

/// Dear ImGui handles the keys of one frame in many frames, thus the field also got the letters that
/// opened the Command Window: "REL 3" became "REL 3EL 3" (#4405).
#[test]
fn the_command_window_has_each_letter_of_a_fast_line_one_time() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    settle(&mut rt);
    for (key, letter) in [(Key::A, 'a'), (Key::X, 'x'), (Key::I, 'i'), (Key::S, 's')] {
        push_letter(&mut rt, key, letter);
    }
    for _ in 0..4 {
        settle(&mut rt);
    }
    assert_eq!(rt.shell.command_window().input(), "axis");
}
