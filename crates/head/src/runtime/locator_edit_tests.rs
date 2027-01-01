// SPDX-License-Identifier: GPL-2.0-only
//! Shift adds a locator to the active one of Curve to Curve (#4405).
use crate::runtime::{
    locators::tests::{Runtime, click, kept, labels},
    tests::{
        call_wire,
        part_panel_picks_tests::{frame, runtime_over_rectangle},
    },
};
use serde_json::json;

/// Three lines along X that are 1 cm apart, with a finished locator from the first one to the second.
fn runtime_with_curve_deviation() -> Runtime {
    let mut rt = runtime_over_rectangle();
    for y in [0.0, 1.0, 2.0] {
        let args = json!({ "shape": "line", "points": [[0.0, y, 0.0], [1.0, y, 0.0]] });
        let add = json!({ "kind": "keypointCurve", "args": args });
        call_wire(&mut rt, "features.add", add);
    }
    frame(&mut rt);
    rt.start_command(CURVE_DEVIATION).unwrap();
    click(&mut rt, [0.3, 0.0, 0.0]);
    click(&mut rt, [0.3, 1.0, 0.0]);
    rt
}

const CURVE_DEVIATION: &str = "Inspect.CurveDeviation";

fn click_with(rt: &mut Runtime, at: [f64; 3], shift: bool) {
    let pixel = rt.badge_pixel(at).expect("a place in the view");
    assert!(rt.try_route_evaluation_click(pixel, shift));
    frame(rt);
}

fn is_finished(rt: &Runtime) -> bool {
    rt.frame.locators.tool.as_ref().unwrap().is_finished
}

#[test]
fn a_click_with_shift_measures_from_the_first_curve_of_the_active_locator() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve_deviation();
    click_with(&mut rt, [0.7, 2.0, 0.0], true);
    assert_eq!(kept(&rt), 1, "the active locator stays");
    assert!(is_finished(&rt), "one click gives the second locator");
    assert!(labels(&rt).contains(&"Max: 20 mm".to_owned()));
    assert!(rt.commit_locator_panel(false));
    assert_eq!(kept(&rt), 2);
}

#[test]
fn a_click_without_shift_starts_a_new_locator() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve_deviation();
    click_with(&mut rt, [0.7, 2.0, 0.0], false);
    assert_eq!((kept(&rt), is_finished(&rt)), (1, false));
    click_with(&mut rt, [0.3, 1.0, 0.0], false);
    assert!(rt.commit_locator_panel(false));
    assert_eq!(kept(&rt), 2);
    assert!(!labels(&rt).contains(&"Max: 20 mm".to_owned()));
}

/// Without an active locator the click selects the first curve. It does not take a second one from
/// a locator that the tool did not make or open.
#[test]
fn shift_without_an_active_locator_selects_the_first_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve_deviation();
    assert!(rt.commit_locator_panel(false));
    rt.start_command(CURVE_DEVIATION).unwrap();
    click_with(&mut rt, [0.7, 2.0, 0.0], true);
    assert_eq!((kept(&rt), is_finished(&rt)), (1, false));
    assert_eq!(rt.status_message(), "Select a curve to measure to");
    click_with(&mut rt, [0.3, 1.0, 0.0], true);
    assert!(
        is_finished(&rt),
        "Shift does not replace the selected curve"
    );
}

#[test]
fn shift_adds_to_a_locator_that_the_user_opened() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve_deviation();
    assert!(rt.commit_locator_panel(false));
    frame(&mut rt);
    let id = rt.frame.locators.drawn[0].row.id;
    rt.open_locator(id).unwrap();
    click_with(&mut rt, [0.7, 2.0, 0.0], true);
    assert_eq!(rt.edited_locator(), None);
    assert!(rt.commit_locator_panel(false));
    assert_eq!(kept(&rt), 2);
    assert!(labels(&rt).contains(&"Max: 20 mm".to_owned()));
}

#[test]
fn shift_beside_all_curves_leaves_no_selected_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_curve_deviation();
    click_with(&mut rt, [0.5, 1.5, 0.0], true);
    let tool = rt.frame.locators.tool.as_ref().unwrap();
    assert!(tool.anchors.is_empty(), "{:?}", tool.anchors);
    assert_eq!(kept(&rt), 1);
}
