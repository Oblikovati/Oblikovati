// SPDX-License-Identifier: GPL-2.0-only
//! The keys that go to the size fields of a sketch tool: refusal, Escape, and Ctrl+A (#4430).

use super::sketch_tool_input_tests::{Runtime, click, entities, frame, hover, open_sketch, press};
use oblikovati_gui::{GuiPrecisePoint, GuiShellAction, GuiTriadStep};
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
fn a_zero_is_red_before_enter_and_the_next_digit_removes_the_colour() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Rectangle.ThreePoint");
    press(&mut rt, &[Key::Alpha0]);
    assert!(panel(&rt).refused_fields.contains("primary"));
    press(&mut rt, &[Key::Alpha6]);
    assert!(panel(&rt).refused_fields.is_empty());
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

/// A typed position starts at the triad, or at the origin of the sketch.
#[test]
fn the_triad_moves_to_a_line_end_and_back_and_typed_positions_start_there() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line");
    click(&mut rt, [1.0, 0.5]);
    click(&mut rt, [2.0, 1.0]);
    rt.finish_sketch_tool(false);
    rt.start_command("Sketch.Point").expect("point");
    let prompt = rt.status_message().to_owned();
    let step = |rt: &mut Runtime, step| rt.handle_shell_action(&GuiShellAction::PreciseTriad(step));
    step(&mut rt, GuiTriadStep::Reposition);
    click(&mut rt, [0.0, 0.0]);
    click(&mut rt, [2.0, 1.0]);
    assert_eq!(rt.status_message(), prompt);
    let enter = |rt: &mut Runtime, from_triad| {
        let before = entities(rt, "point").len();
        let point = GuiPrecisePoint {
            at: [5.0, 6.0],
            from_triad,
        };
        rt.handle_shell_action(&GuiShellAction::EnterPrecisePoint(point));
        let points = entities(rt, "point");
        assert_eq!(points.len(), before + 1, "{}", rt.status_message());
        let place = points.last().expect("a point")["points"][0].clone();
        [0, 1].map(|axis| (place[axis].as_f64().expect("number") * 1000.0).round())
    };
    assert_eq!(enter(&mut rt, true), [2500.0, 1600.0]);
    assert_eq!(enter(&mut rt, false), [500.0, 600.0]);
    step(&mut rt, GuiTriadStep::Reset);
    // The frame resolves the plane again after a change of the document.
    rt.refresh_sketch_preview();
    assert!(rt.sketch_triad().is_some() && has_tool(&rt));
    rt.handle_shell_action(&GuiShellAction::EnterPrecisePoint(GuiPrecisePoint {
        at: [1.0, 1.0],
        from_triad: true,
    }));
    let places = entities(&mut rt, "point").into_iter();
    let mut places = places.map(|point| point["points"][0][0].as_f64().expect("number"));
    assert!(places.any(|x| (x - 0.1).abs() < 1e-9));
}
