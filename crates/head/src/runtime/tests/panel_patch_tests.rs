// SPDX-License-Identifier: GPL-2.0-only
//! A change of single controls does not disturb the person who uses the window (#4411).

use super::{
    call_wire,
    ribbon_area_tests::{bounds, click},
    sketch_marks_tests::push_button,
    sketch_tool_input_tests::{Runtime, frame},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::*;
use oblikovati_gui::GuiAccessibleRole;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

const TITLE: &str = "Study results";

fn send(rt: &mut Runtime, inputs: impl IntoIterator<Item = ViewportInput>) {
    for input in inputs {
        rt.push_viewport_event(ViewportEvent::Input(input));
        frame(rt);
    }
    frame(rt);
}

fn motion(position: [i32; 2]) -> ViewportInput {
    let modifiers = ViewportModifiers::default();
    ViewportInput::Motion {
        position,
        modifiers,
    }
}

fn rows(first: &str) -> Vec<Value> {
    let row = |at: usize| json!({"key": format!("m{at}"), "cells": [format!("{first} {at}")]});
    (1..=60).map(row).collect()
}

/// A floating window with a text field, a number, and a table that is longer than its area.
fn runtime_with_window() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.172.0").unwrap();
    let controls = json!([
        {"id": "name", "kind": 3, "text": "Name"},
        {"id": "peak", "kind": 3, "text": "Peak", "value": "40"},
        {"id": "modes", "kind": 14, "tableColumns": ["Mode"], "tableRows": rows("Mode")},
    ]);
    let window = json!({"id": "fea", "title": TITLE, "visible": true, "controls": controls});
    let args = json!({"window": window});
    call_wire(&mut rt, METHOD_DOCKABLE_WINDOWS_SET, args);
    for _ in 0..4 {
        frame(&mut rt);
    }
    rt
}

fn drag_window(rt: &mut Runtime, [dx, dy]: [i32; 2]) {
    let [left, top, ..] = bounds(rt, TITLE).expect("window").map(|it| it as i32);
    let title = [left + 80, top + 10];
    let end = [title[0] + dx, title[1] + dy];
    send(rt, [motion(title)]);
    push_button(rt, ViewportButton::Left, title, true);
    send(rt, [motion(end)]);
    push_button(rt, ViewportButton::Left, end, false);
    // The release waits until the moved window had its frames to find a dock (#4405).
    for _ in 0..4 {
        frame(rt);
    }
}

fn scroll_table(rt: &mut Runtime) {
    let [left, top, ..] = bounds(rt, "Mode 2").expect("row").map(|it| it as i32);
    let position = [left + 20, top + 4];
    let notches = -4;
    let wheel = ViewportInput::Wheel { notches, position };
    send(rt, [motion(position), wheel]);
}

/// The caption has the same name as its field.
fn click_field(rt: &mut Runtime, name: &str) {
    let mut widgets = rt.frame.accessible_widgets.iter();
    let field = widgets.find(|it| it.role == GuiAccessibleRole::TextInput && it.label == name);
    let [left, top, right, bottom] = field.expect("text field").bounds.map(|it| it as i32);
    click(rt, [(left + right) / 2, (top + bottom) / 2]);
}

fn value_of(rt: &mut Runtime, control: usize) -> Value {
    let listed = call_wire(rt, METHOD_DOCKABLE_WINDOWS_LIST, json!({}));
    listed["windows"][0]["controls"][control]["value"].clone()
}

#[test]
fn a_patch_keeps_the_place_the_scroll_and_the_focus_of_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_window();
    let first = bounds(&rt, TITLE).expect("window");
    drag_window(&mut rt, [150, 60]);
    let place = bounds(&rt, TITLE).expect("window");
    assert!(place[0] > first[0] + 100., "{first:?} moved to {place:?}");
    scroll_table(&mut rt);
    assert_eq!(bounds(&rt, "Mode 2"), None, "the table did not scroll");
    let row = bounds(&rt, "Mode 14").expect("a row after the scroll");
    click_field(&mut rt, "Name");
    send(&mut rt, "ab".chars().map(ViewportInput::Text));

    let patches = json!([{"id": "peak", "value": "75"}, {"id": "modes", "tableRows": rows("New")}]);
    let args = json!({"windowId": "fea", "controls": patches});
    call_wire(&mut rt, METHOD_DOCKABLE_WINDOWS_PATCH_CONTROLS, args);
    frame(&mut rt);
    frame(&mut rt);
    assert_eq!(bounds(&rt, TITLE), Some(place));
    assert_eq!(bounds(&rt, "New 14"), Some(row));
    assert_eq!(value_of(&mut rt, 1), "75");
    send(&mut rt, [ViewportInput::Text('c')]);
    assert_eq!(value_of(&mut rt, 0), "abc", "the text field lost the focus");
}
