// SPDX-License-Identifier: GPL-2.0-only
//! Offset in the window: the menu with its switches, and the keys for the distance (#4430).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, entities, frame, hover, open_sketch, pixel, press},
    viewport_menu_tests::right_click,
};
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_gui::{GuiOffsetChoice, GuiViewportMenuRow};
use oblikovati_viewport::ViewportPhysicalKey as Key;
use serde_json::json;

const TOOL: &str = "Sketch.Offset";
/// Outside the circle with the center (0, 0) and the radius 1 cm.
const OUTSIDE: [f64; 2] = [1.5, 0.0];

/// Offset with a circle, a free line, and no pick.
fn started() -> Runtime {
    let mut rt = open_sketch();
    let circle =
        json!({"sketchIndex": 0, "kind": "circle", "points": [[0.0, 0.0]], "radius": "1 cm"});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, circle);
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[-1.0, -2.0], [2.0, -2.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    rt.start_command(TOOL).expect("the Offset tool");
    frame(&mut rt);
    rt
}

fn menu_row(rt: &mut Runtime, label: &str) -> GuiViewportMenuRow {
    let free = pixel(rt, OUTSIDE);
    right_click(rt, free);
    let menu = rt.viewport_menu().expect("the menu of Offset");
    let sectors = menu.sectors.into_iter().map(|sector| sector.row);
    let mut rows = sectors.chain(menu.rows);
    rows.find(|row| row.label == label).expect("a menu row")
}

fn choose(rt: &mut Runtime, label: &str) {
    let row = menu_row(rt, label);
    assert!(row.enabled, "{label} is gray");
    rt.handle_shell_action(&row.action);
    dismiss(rt);
}

/// The window reports a closed menu for two frames more, and the menu takes the input then.
fn dismiss(rt: &mut Runtime) {
    rt.close_viewport_menu();
    (0..3).for_each(|_| frame(rt));
}

#[test]
fn a_click_places_the_circle_and_the_tool_starts_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    click(&mut rt, [1.0, 0.0]);
    assert!(
        rt.status_message().contains("offset position"),
        "{}",
        rt.status_message()
    );
    click(&mut rt, OUTSIDE);
    let circles = entities(&mut rt, "circle");
    let radius = circles[1]["radius"].as_f64().unwrap();
    assert!((radius - 1.5).abs() < 0.03, "{radius}");
    assert_eq!(rt.status_message(), "Select sketch curve or loop to offset");
}

#[test]
fn a_typed_distance_uses_the_side_of_the_pointer() {
    let _lease = crate::test_context::acquire();
    for (pointer, expected) in [([1.0, 0.0], 0.8), (OUTSIDE, 1.2)] {
        let mut rt = started();
        click(&mut rt, [1.0, 0.0]);
        hover(&mut rt, pointer);
        press(&mut rt, &[Key::Alpha2, Key::Enter]);
        let circles = entities(&mut rt, "circle");
        let radius = circles[1]["radius"].as_f64().unwrap();
        assert!((radius - expected).abs() < 1e-9, "{pointer:?}: {radius}");
    }
}

#[test]
fn a_refused_distance_stays_and_the_next_text_replaces_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    click(&mut rt, [1.0, 0.0]);
    press(&mut rt, &[Key::Alpha0, Key::Enter]);
    assert_eq!(entities(&mut rt, "circle").len(), 1);
    assert!(
        rt.status_message().contains("offset position"),
        "{}",
        rt.status_message()
    );
    press(&mut rt, &[Key::Alpha2, Key::Enter]);
    assert_eq!(entities(&mut rt, "circle").len(), 2);
}

#[test]
fn escape_removes_the_typed_distance_and_then_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    click(&mut rt, [1.0, 0.0]);
    press(&mut rt, &[Key::Alpha1, Key::Escape]);
    assert!(rt.offset_waits_for_position());
    press(&mut rt, &[Key::Escape]);
    assert_eq!(
        (rt.offset_is_active(), rt.status_message()),
        (false, "Ready")
    );
    assert_eq!(entities(&mut rt, "circle").len(), 1);
}

#[test]
fn one_escape_ends_the_tool_after_a_refused_distance() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    click(&mut rt, [1.0, 0.0]);
    // The circle has a radius of 10 mm, thus no circle is 30 mm inside it.
    press(&mut rt, &[Key::Alpha3, Key::Alpha0, Key::Enter]);
    assert!(rt.offset_waits_for_position());
    press(&mut rt, &[Key::Escape]);
    assert!(!rt.offset_is_active());
    assert_eq!(entities(&mut rt, "circle").len(), 1);
}

/// The distance at the pointer that the panel shows, in millimeters.
fn shown_distance(rt: &Runtime) -> f64 {
    let shown = rt.frame.sketch_preview.sizes().get("primary");
    let number = shown.and_then(|text| text.split_whitespace().next());
    let number = number.and_then(|text| text.parse().ok());
    number.expect("a distance at the pointer")
}

#[test]
fn the_preview_follows_the_pointer_after_the_menu_closed() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    click(&mut rt, [1.0, 0.0]);
    hover(&mut rt, [2.0, 0.0]);
    assert!((shown_distance(&rt) - 10.0).abs() < 0.3);
    choose(&mut rt, "Constrain Offset");
    hover(&mut rt, OUTSIDE);
    assert!((shown_distance(&rt) - 5.0).abs() < 0.3);
}

#[test]
fn the_switches_stay_for_the_next_offset() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    assert!(menu_row(&mut rt, "Loop Select").checked);
    dismiss(&mut rt);
    choose(&mut rt, "Constrain Offset");
    press(&mut rt, &[Key::Escape]);
    assert!(!rt.offset_is_active());
    rt.start_command(TOOL).expect("the Offset tool");
    frame(&mut rt);
    assert!(!menu_row(&mut rt, "Constrain Offset").checked);
    assert!(menu_row(&mut rt, "Loop Select").checked);
}

#[test]
fn continue_ends_the_selection_of_single_curves() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    choose(&mut rt, "Loop Select");
    assert!(!menu_row(&mut rt, "Continue").enabled);
    dismiss(&mut rt);
    click(&mut rt, [1.0, -2.0]);
    assert!(
        rt.status_message().contains("Continue"),
        "{}",
        rt.status_message()
    );
    choose(&mut rt, "Continue");
    assert!(rt.offset_waits_for_position());
    click(&mut rt, [1.0, -1.7]);
    assert_eq!(entities(&mut rt, "line").len(), 2);
}

#[test]
fn a_choice_without_the_command_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let refused = rt.offset_menu_choice(GuiOffsetChoice::Continue);
    assert!(refused.is_err_and(|cause| cause.contains("an active Offset command")));
}
