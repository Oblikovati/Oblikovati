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

/// HUD Settings: without Dimension Input the keys of a size have no effect.
#[test]
fn a_size_needs_a_click_into_its_field_when_dimension_input_is_off() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Rectangle.ThreePoint");
    let mut options = rt.workspace().sketch_options().clone();
    options.dimension_input = false;
    let action = GuiShellAction::SetSketchOptions(options.clone());
    rt.shell_mut().request_action(action);
    frame(&mut rt);
    press(&mut rt, &[Key::Alpha0]);
    assert!(
        panel(&rt).refused_fields.is_empty(),
        "the zero is not typed"
    );
    options.dimension_input = true;
    let action = GuiShellAction::SetSketchOptions(options);
    rt.shell_mut().request_action(action);
    frame(&mut rt);
    press(&mut rt, &[Key::Alpha0]);
    assert!(panel(&rt).refused_fields.contains("primary"));
}

/// The display is the main switch of its parts: without it, Dimension Input has no effect.
#[test]
fn a_typed_size_has_no_effect_while_the_heads_up_display_is_off() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Rectangle.ThreePoint");
    for (is_on, is_typed) in [(false, false), (true, true)] {
        let mut options = rt.workspace().sketch_options().clone();
        options.heads_up_display = is_on;
        let action = GuiShellAction::SetSketchOptions(options);
        rt.shell_mut().request_action(action);
        frame(&mut rt);
        press(&mut rt, &[Key::Alpha0]);
        assert_eq!(panel(&rt).refused_fields.contains("primary"), is_typed);
    }
}

/// HUD Settings: Cartesian Coordinates replace the length and the angle in the next step and in
/// the next use of the tool, and Polar Coordinates bring them back.
#[test]
fn a_line_takes_two_distances_with_cartesian_dimension_input() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Line");
    assert!(panel(&rt).live_values.contains_key("angle"));
    set_cartesian(&mut rt, true);
    hover(&mut rt, [1.0, -0.5]);
    let live = panel(&rt).live_values;
    // The entry "status" is the text of the status bar, and not a field.
    let fields = live.keys().filter(|name| *name != "status");
    assert_eq!(fields.collect::<Vec<_>>(), ["dx", "dy"]);
    press(&mut rt, &[Key::Alpha3, Key::Tab, Key::Alpha4, Key::Enter]);
    let line = &entities(&mut rt, "line")[0];
    let end = [0, 1].map(|axis| line["points"][1][axis].as_f64().expect("the end"));
    let gap = (end[0] - 0.3).hypot(end[1] + 0.4);
    assert!(gap < 1e-9, "{line}"); // tol:test
    press(&mut rt, &[Key::Escape]);
    rt.start_command("Sketch.Line").expect("line");
    click(&mut rt, [1.0, 1.0]);
    hover(&mut rt, [1.5, 1.5]);
    assert!(panel(&rt).live_values.contains_key("dy"));
    let mut options = rt.workspace().sketch_options().clone();
    options.heads_up_display = false;
    rt.handle_shell_action(&GuiShellAction::SetSketchOptions(options.clone()));
    hover(&mut rt, [1.5, 1.6]);
    assert!(panel(&rt).live_values.is_empty(), "HUD is off");
    options.heads_up_display = true;
    rt.handle_shell_action(&GuiShellAction::SetSketchOptions(options));
    set_cartesian(&mut rt, false);
    hover(&mut rt, [1.5, 1.7]);
    assert!(panel(&rt).live_values.contains_key("angle"));
}

fn set_cartesian(rt: &mut Runtime, on: bool) {
    let mut options = rt.workspace().sketch_options().clone();
    options.dimension_input_cartesian = on;
    let action = GuiShellAction::SetSketchOptions(options);
    rt.shell_mut().request_action(action);
    frame(rt);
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

/// The scenario arc-three-point-01: three clicks alone make the arc.
#[test]
fn three_clicks_make_an_arc_without_a_typed_radius() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Arc").expect("3-point arc");
    for at in [[-0.6, 0.3], [0.6, 0.3], [0.0, 0.7]] {
        hover(&mut rt, at);
        click(&mut rt, at);
    }
    assert_eq!(rt.status_message(), "Select start of arc");
    assert_eq!(entities(&mut rt, "arc").len(), 1);
}

/// The scenario arc-three-point-15: Tab locks the typed radius, and the third click gives the side.
#[test]
fn an_arc_has_a_locked_radius_and_a_side_from_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Arc");
    click(&mut rt, [0.8, 0.0]);
    let prompt = "Select point on arc";
    assert_eq!(rt.status_message(), prompt);
    press(&mut rt, &[Key::Alpha6, Key::Tab]);
    assert_eq!(rt.status_message(), prompt);
    let shown = panel(&rt);
    assert!(shown.locked_fields.contains("secondary"), "{shown:?}");
    assert!(format!("{shown:?}").contains("6 mm"), "{shown:?}");
    click(&mut rt, [0.4, 0.3]);
    let arcs = entities(&mut rt, "arc");
    let radius = arcs[0]["radius"].as_f64().expect("a radius");
    assert!((radius - 0.6).abs() < 1e-9, "{arcs:?}"); // tol:test
    assert_eq!(rt.status_message(), "Select start of arc");
}

/// The scenario arc-three-point-14: the keyboard alone gives no side of the arc.
#[test]
fn a_typed_radius_without_a_side_asks_for_the_end_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Arc").expect("3-point arc");
    click(&mut rt, [0.0, 0.0]);
    press(&mut rt, &[Key::Alpha6, Key::Tab, Key::Alpha0, Key::Enter]);
    assert_eq!(rt.status_message(), "Select point on arc");
    let live = panel(&rt).live_values;
    assert_eq!(live["secondary"], "3.000 mm");
    press(&mut rt, &[Key::Alpha4, Key::Enter]);
    assert_eq!(rt.status_message(), "Select end of arc");
    frame(&mut rt);
    let shown = panel(&rt);
    assert!(shown.locked_fields.is_empty(), "{shown:?}");
    assert_eq!(shown.live_values["primary"], "0.000 mm");
    assert!(entities(&mut rt, "arc").is_empty());
}

/// Scenario arc-center-point-11: typed radius + Tab, start pick, typed sweep + Tab, end pick.
#[test]
fn center_point_arc_honors_typed_radius_and_sweep_and_creates_dimensions() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Arc.CenterPoint")
        .expect("center-point arc");
    click(&mut rt, [0.0, 0.0]);
    assert_eq!(rt.status_message(), "Select start point");
    press(&mut rt, &[Key::Alpha4, Key::Tab]);
    assert!(panel(&rt).locked_fields.contains("primary"));
    click(&mut rt, [0.8, 0.0]);
    assert_eq!(rt.status_message(), "Select end point");
    press(&mut rt, &[Key::Alpha9, Key::Alpha0, Key::Tab]);
    assert!(panel(&rt).locked_fields.contains("secondary"));
    click(&mut rt, [0.0, 0.8]);
    let arcs = entities(&mut rt, "arc");
    assert_eq!(arcs.len(), 1, "{arcs:?}");
    let radius = arcs[0]["radius"].as_f64().expect("arc radius");
    assert!(
        (radius - 0.4).abs() < 1e-6,
        "expected 4 mm (0.4 cm), got {radius}"
    ); // tol:test
}

/// Enter in a panel field ends the text input before the user lets the key go. The window must get
/// the release too, or it repeats Enter and takes the keys from the next field (fillet-12).
#[test]
fn the_release_of_a_key_goes_to_the_window_after_a_sketch_tool_took_its_press() {
    let _lease = crate::test_context::acquire();
    let mut rt = start("Sketch.Rectangle.ThreePoint");
    let mut route =
        |pressed| rt.route_physical_key(Key::Alpha6, ViewportModifiers::default(), pressed);
    assert!(route(true), "the tool takes the digit");
    assert!(!route(false), "the window gets the release");
}
