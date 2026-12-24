// SPDX-License-Identifier: GPL-2.0-only
//! The keys that go to the size fields of a sketch tool: refusal, Escape, and Ctrl+A (#4430).

use super::sketch_tool_input_tests::{Runtime, click, entities, frame, hover, open_sketch, press};
use oblikovati_viewport::{
    ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey as Key,
};

fn start(command: &'static str) -> Runtime {
    let mut rt = open_sketch();
    rt.start_command(command).expect("sketch tool");
    click(&mut rt, [0.0, 0.0]);
    hover(&mut rt, [1.0, 0.5]);
    rt
}

fn press_ctrl_a(rt: &mut Runtime) {
    let key = |pressed| {
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: Key::A,
            layout_key: Key::A,
            command: None,
            pressed,
            modifiers: ViewportModifiers {
                control: true,
                ..Default::default()
            },
        })
    };
    rt.push_viewport_event(key(true));
    rt.push_viewport_event(key(false));
    frame(rt);
}

fn panel(rt: &Runtime) -> oblikovati_command_core::PropertyPanelSpec {
    let spec = rt.shell().property_panel().spec().cloned();
    spec.expect("the panel of the tool")
}

fn has_tool(rt: &Runtime) -> bool {
    rt.workspace().repl().active_tool().is_some()
}

#[test]
fn a_zero_length_stays_red_until_the_user_replaces_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Rectangle.ThreePoint");
    press(&mut rt, &[Key::Alpha0, Key::Enter]);
    assert!(panel(&rt).refused_fields.contains("primary"));
    press_ctrl_a(&mut rt);
    press(&mut rt, &[Key::Alpha6, Key::Enter]);
    assert!(panel(&rt).refused_fields.is_empty());
    press(&mut rt, &[Key::Alpha4, Key::Enter]);
    assert_eq!(entities(&mut rt, "line").len(), 4);
}

#[test]
fn the_first_escape_clears_the_typed_size_and_the_second_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Rectangle.ThreePointCenter");
    press(&mut rt, &[Key::Alpha0, Key::Enter, Key::Escape]);
    assert!(has_tool(&rt), "Escape only clears the size");
    assert!(panel(&rt).refused_fields.is_empty());
    press(&mut rt, &[Key::Escape]);
    assert!(!has_tool(&rt));
    assert!(entities(&mut rt, "line").is_empty());
}

#[test]
fn a_rectangle_with_a_zero_size_draws_nothing_and_the_tool_continues() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Rectangle");
    press(&mut rt, &[Key::Alpha0, Key::Tab, Key::Alpha4, Key::Enter]);
    assert!(entities(&mut rt, "line").is_empty());
    assert_eq!(rt.status_message(), "Select first corner");
}

#[test]
fn an_empty_field_shows_the_size_at_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Rectangle");
    let near = panel(&rt).live_values;
    assert_ne!(near.get("primary").map(String::as_str), Some("0.000 mm"));
    hover(&mut rt, [2.0, 1.5]);
    assert_ne!(panel(&rt).live_values, near);
}
