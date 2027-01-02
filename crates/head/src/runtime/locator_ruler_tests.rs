// SPDX-License-Identifier: GPL-2.0-only
//! Dynamic Measurement on the live runtime (#4405).
use super::{COMMAND, FIRST, SECOND, tick_step, ticks};
use crate::runtime::{
    locators::tests::{Runtime, kept, labels},
    tests::part_panel_picks_tests::{frame, runtime_over_rectangle},
};

fn running() -> Runtime {
    let mut rt = runtime_over_rectangle();
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    rt
}

fn pixel(rt: &Runtime, at: [f64; 3]) -> [i32; 2] {
    rt.badge_pixel(at).expect("a place in the view")
}

fn press(rt: &mut Runtime, at: [f64; 3]) {
    let at = pixel(rt, at);
    assert!(rt.try_route_evaluation_click(at, false));
    frame(rt);
}

/// The length in mm of the text with a unit.
fn length(rt: &Runtime) -> Option<f64> {
    let texts = labels(rt);
    let text = texts.iter().find_map(|text| text.strip_suffix(" mm"))?;
    Some(text.parse().unwrap())
}

#[test]
fn the_ruler_follows_the_pointer_and_the_second_click_keeps_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    assert_eq!(rt.status_message(), FIRST);
    assert!(rt.shell.property_panel().active_spec().is_none());
    press(&mut rt, [0.0; 3]);
    assert_eq!((rt.status_message(), length(&rt)), (SECOND, None));
    for (x, expected) in [(0.5, 5.0), (1.0, 10.0)] {
        let at = pixel(&rt, [x, 0.0, 0.0]);
        rt.drag_evaluation(at);
        let live = length(&rt).expect("a live length");
        assert!((live - expected).abs() < 0.2, "{live} mm at {x} cm");
    }
    press(&mut rt, [1.0, 0.0, 0.0]);
    let placed = length(&rt);
    let away = pixel(&rt, [0.2, 0.5, 0.0]);
    rt.drag_evaluation(away);
    assert_eq!(length(&rt), placed);
    assert_eq!(kept(&rt), 0, "the document gets nothing");
}

#[test]
fn another_view_keeps_the_length() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt, [0.0; 3]);
    press(&mut rt, [1.0, 0.0, 0.0]);
    let before = length(&rt);
    rt.current_camera.eye[0] += 5.0;
    rt.current_camera.eye[1] += 3.0;
    frame(&mut rt);
    assert_eq!(length(&rt), before);
}

#[test]
fn delete_removes_the_rulers_and_escape_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt, [0.0; 3]);
    press(&mut rt, [1.0, 0.0, 0.0]);
    assert_eq!(rt.delete_picked_locators(), Ok(true));
    assert_eq!(length(&rt), None);
    press(&mut rt, [0.0; 3]);
    press(&mut rt, [1.0, 0.0, 0.0]);
    assert!(length(&rt).is_some(), "the tool continues");
    assert!(rt.end_locator_tool());
    assert_eq!(length(&rt), None);
    assert!(!rt.end_locator_tool());
    assert_eq!(rt.delete_picked_locators(), Ok(false));
}

#[test]
fn a_drag_of_an_end_changes_the_length_and_adds_no_ruler() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt, [0.0; 3]);
    press(&mut rt, [1.0, 0.0, 0.0]);
    press(&mut rt, [1.0, 0.0, 0.0]);
    assert_eq!(rt.status_message(), FIRST, "no new crosshair");
    let to = pixel(&rt, [2.0, 0.0, 0.0]);
    rt.drag_evaluation(to);
    rt.release_evaluation(to);
    let moved = length(&rt).expect("the length");
    assert!((moved - 20.0).abs() < 0.2, "{moved} mm");
    let away = pixel(&rt, [0.3, 0.5, 0.0]);
    rt.drag_evaluation(away);
    assert_eq!(length(&rt), Some(moved), "the released end stays");
    let tool = rt.frame.locators.ruler.as_ref().unwrap();
    assert_eq!((tool.placed.len(), tool.open.is_none()), (1, true));
}

#[test]
fn a_click_on_an_end_starts_a_ruler_there() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt, [0.0; 3]);
    press(&mut rt, [1.0, 0.0, 0.0]);
    press(&mut rt, [1.0, 0.0, 0.0]);
    let at = pixel(&rt, [1.0, 0.0, 0.0]);
    rt.release_evaluation(at);
    assert_eq!(rt.status_message(), SECOND);
}

#[test]
fn another_command_removes_the_rulers() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    press(&mut rt, [0.0; 3]);
    press(&mut rt, [1.0, 0.0, 0.0]);
    rt.start_command("Inspect.MeasureDistance").unwrap();
    frame(&mut rt);
    assert_eq!(length(&rt), None);
}

/// The captured ruler had 4.25 pixels for each mm, and a number at each 20 mm.
#[test]
fn the_ticks_have_round_numbers() {
    let found = ticks([[100, 50], [440, 50]], 80.0);
    let texts: Vec<_> = found.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(texts, ["0", "20", "40", "60"]);
    assert_eq!(found[1].0, [[185, 44], [185, 56]]);
    let small = ticks([[0, 0], [0, 300]], 0.5);
    assert_eq!(small[1].1, "0.1");
    assert!(ticks([[0, 0], [0, 0]], 0.0).is_empty());
}

#[test]
fn a_step_is_one_two_or_five_of_a_decade() {
    let steps = [0.03, 1.5, 2.5, 7.0, 20.0].map(tick_step);
    for (found, expected) in steps.into_iter().zip([0.05, 2.0, 5.0, 10.0, 20.0]) {
        assert!(
            (found - expected).abs() < 1.0e-12,
            "{found}, expected {expected}"
        );
    }
}
