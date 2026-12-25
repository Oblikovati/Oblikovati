// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for the pure Place/Edit Joint BDD helpers (#4302).

use super::{
    corner_clicks::{BOTTOM_FIRST, Pose, TOP_FIRST, free_sight},
    enabled_ok, joint_browser_row,
    joint_wire::{degrees, joint_add_method, mm},
    limit_text::asked_state,
};
use crate::a11y::A11yNode;

fn node(name: &str, enabled: bool) -> A11yNode {
    A11yNode {
        name: name.into(),
        role: "button".into(),
        bounds: Some([0, 0, 10, 10]),
        enabled,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    }
}

#[test]
fn joint_browser_row_prefers_the_listed_order_over_tree_order() {
    let nodes = [
        node("Rigid:1", true),
        node("Slider:1 (Part:1, Part:2)", true),
    ];
    let (prefix, row) = joint_browser_row(&nodes).expect("joint row");
    assert_eq!(
        (prefix, row.name.as_str()),
        ("Slider:1", "Slider:1 (Part:1, Part:2)")
    );
    assert!(joint_browser_row(&[node("Mate:1", true)]).is_none());
}

#[test]
fn enabled_ok_ignores_a_disabled_ok_button() {
    assert!(enabled_ok(&[node("OK", false)]).is_none());
    assert_eq!(
        enabled_ok(&[node("OK", true)]).map(|n| n.enabled),
        Some(true)
    );
}

#[test]
fn joint_add_method_names_the_wire_call_with_rigid_fallback() {
    assert_eq!(joint_add_method("Ball"), "assemblyJoints.addBall");
    assert_eq!(joint_add_method("Automatic"), "assemblyJoints.addRigid");
}

/// These texts started a drive from the wrong state before (#4378).
#[test]
fn a_step_text_gives_the_limits_that_it_names() {
    let text =
        "the user sets linear Current to 10 mm, enables Start at 15 mm and enables End at 5 mm";
    let asked = asked_state(text, Default::default());
    let limits = asked.limits;
    assert!(limits.has_linear_min && limits.has_linear_max && !limits.has_angular_max);
    assert_eq!((limits.linear_min, limits.linear_max), (mm(15.0), mm(5.0)));
    assert_eq!((asked.linear, asked.angular), (Some(mm(10.0)), None));
    let text = "angular Current is 0 degrees with enabled Start 0 degrees and End minus 30 degrees";
    let asked = asked_state(text, limits);
    assert_eq!(asked.limits.angular_max, degrees(-30.0));
    assert!(asked.limits.has_angular_min && asked.limits.has_linear_max);
    assert_eq!(asked.angular, Some(0.0));
}

#[test]
fn a_step_text_sets_both_ends_and_takes_a_limit_away() {
    let text = "the user enables both angular limits at minus 30 and 30 degrees and both linear \
                limits at 10 and 5 mm";
    let limits = asked_state(text, Default::default()).limits;
    assert_eq!(
        (limits.angular_min, limits.angular_max),
        (degrees(-30.0), degrees(30.0))
    );
    assert_eq!((limits.linear_min, limits.linear_max), (mm(10.0), mm(5.0)));
    let text = "the user disables Linear Start, enables Linear End at 5 mm, and sets Linear \
                Current to 3 mm";
    let asked = asked_state(text, limits);
    assert!(!asked.limits.has_linear_min && asked.limits.has_linear_max);
    assert!(asked.limits.has_angular_min);
    assert_eq!(asked.linear, Some(mm(3.0)));
}

/// A click on a corner must reach the named face (#4378).
#[test]
fn the_eye_sees_the_face_of_the_corner_beside_the_other_solid() {
    let flat = |shift| Pose {
        turn: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        shift,
    };
    let apart = [flat([0.0; 3]), flat([6.0, 0.0, 0.0])];
    assert!(free_sight(&apart, 0, TOP_FIRST).expect("a view")[2] > 0.0);
    assert!(free_sight(&apart, 0, BOTTOM_FIRST).expect("a view")[2] < 0.0);
    let stacked = [flat([0.0; 3]), flat([0.0, 0.0, 0.8])];
    assert_eq!(free_sight(&stacked, 0, TOP_FIRST), None);
    assert!(free_sight(&stacked, 1, TOP_FIRST).is_some());
}
