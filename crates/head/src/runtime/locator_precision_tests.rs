// SPDX-License-Identifier: GPL-2.0-only
//! Patch Precision on the live runtime (#4405).
use super::{COMMAND, PICK, PrecisionEntry, PrecisionLine, read_line};
use crate::runtime::{
    locators::tests::{Runtime, kept, labels, step},
    tests::{
        call_wire,
        part_panel_picks_tests::{frame, runtime_over_rectangle},
    },
};
use oblikovati_viewport::{ViewportModifiers, ViewportPhysicalKey};
use serde_json::json;

const PROMPT: &str = "Enter number of curves per patch (ABS), with Abs/Rel entry modes";

fn running() -> Runtime {
    let mut rt = runtime_over_rectangle();
    let row = |y: f64| [0.0, 1.0, 2.0].map(|x| [x, y, 0.0]);
    let args = json!({ "uCurves": [row(0.0), row(1.0), row(2.0)] });
    let add = json!({ "kind": "networkSurface", "args": args });
    call_wire(&mut rt, "features.add", add);
    frame(&mut rt);
    rt.start_command(COMMAND).unwrap();
    assert_eq!(rt.status_message(), PROMPT);
    assert!(rt.shell.property_panel().active_spec().is_none());
    rt
}

fn press(rt: &mut Runtime) {
    let at = rt
        .badge_pixel([1.3, 1.2, 0.0])
        .expect("a place in the view");
    assert!(rt.try_route_evaluation_click(at, false));
    frame(rt);
}

fn enter(rt: &mut Runtime, line: &str) -> String {
    let error = rt.submit_repl_line(line).error;
    frame(rt);
    error
}

#[test]
fn a_typed_number_goes_to_the_selected_surface_and_one_undo_takes_it_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt);
    assert_eq!(enter(&mut rt, "2"), "");
    assert_eq!(labels(&rt), ["2 isoparms per span"]);
    press(&mut rt);
    assert_eq!(enter(&mut rt, "REL 3"), "");
    assert_eq!(labels(&rt), ["5 isoparms per span"]);
    step(&mut rt, false);
    assert_eq!(labels(&rt), ["2 isoparms per span"]);
    step(&mut rt, false);
    assert_eq!(kept(&rt), 0);
}

/// Shift+E starts Extrude, but the word REL of the prompt must go to the Command Window.
#[test]
fn a_capital_letter_starts_a_line_while_the_tool_runs() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    let shift = ViewportModifiers {
        shift: true,
        ..Default::default()
    };
    assert!(rt.route_physical_key(ViewportPhysicalKey::E, shift, true));
    assert!(rt.shell.command_window().focus_requested());
    assert!(rt.precision_runs(), "no other command starts");
}

#[test]
fn a_number_can_come_before_the_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    assert_eq!(enter(&mut rt, "3 4"), "");
    assert_eq!((rt.status_message(), kept(&rt)), (PICK, 0));
    press(&mut rt);
    assert_eq!(labels(&rt), ["3 x 4 isoparms per span"]);
}

#[test]
fn zero_curves_are_refused_and_escape_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt);
    assert!(enter(&mut rt, "0").contains("1 or more"));
    assert_eq!(kept(&rt), 0);
    assert!(rt.end_locator_tool());
    assert!(!rt.locator_tool_runs());
}

#[test]
fn a_line_has_a_mode_and_one_or_two_numbers() {
    let numbers = |numbers, is_relative| {
        Some(PrecisionLine::Numbers(PrecisionEntry {
            numbers,
            is_relative,
        }))
    };
    assert_eq!(read_line("4", false), numbers([4, 4], false));
    assert_eq!(read_line("4", true), numbers([4, 4], true));
    assert_eq!(read_line("rel 3 1", false), numbers([3, 1], true));
    assert_eq!(read_line("a 3", true), numbers([3, 3], false));
    assert_eq!(read_line("r", false), Some(PrecisionLine::Mode(true)));
    assert_eq!(read_line("LINE 3", false), None);
    assert_eq!(read_line("", false), None);
}
