// SPDX-License-Identifier: GPL-2.0-only
//! Break & Join through its panel (#4405).
use super::{ACTIONS, is_shown};
use crate::features::{
    PartFeatureKind as Kind,
    spec::prelude::*,
    test_args_fixture::{Fixture, chosen, fixture, selected},
};
use serde_json::json;

fn line(part: &mut Fixture, points: serde_json::Value) -> String {
    part.add(
        "keypointCurve",
        json!({ "shape": "line", "points": points }),
    );
    let id = part.doc.features().features().last().unwrap().id().0;
    format!("feature:{id}")
}

#[test]
fn a_curve_breaks_at_the_place_of_the_keypoint() {
    let mut part = fixture();
    let whole = line(&mut part, json!([[0, 0, 0], [8, 0, 0]]));
    let values = [
        ("curve", selected([&whole])),
        ("keypoint", selected(["2,0,0"])),
    ];
    part.panel(Kind::BreakJoin, &values);
    assert_eq!(part.body_count(), 2);
    let at = part.shown("at");
    assert_eq!(at, PanelValue::Expression("0.25".into()));
}

#[test]
fn an_end_of_the_curve_or_a_place_beside_it_is_refused() {
    let mut part = fixture();
    let whole = line(&mut part, json!([[0, 0, 0], [8, 0, 0]]));
    for (place, reason) in [("0,0,0", "between 0 and 1"), ("2,1,0", "on the curve")] {
        let values = [
            ("curve", selected([&whole])),
            ("keypoint", selected([place])),
        ];
        let refused = part.try_panel(Kind::BreakJoin, &values).unwrap_err();
        assert!(refused.contains(reason), "{place}: {refused}");
    }
    assert_eq!(part.body_count(), 1);
}

#[test]
fn two_curves_that_touch_become_one() {
    let mut part = fixture();
    let first = line(&mut part, json!([[0, 0, 0], [8, 0, 0]]));
    let second = line(&mut part, json!([[8, 0, 0], [8, 5, 0]]));
    let values = [
        ("action", chosen(ACTIONS[1])),
        ("curves", selected([&first, &second])),
    ];
    part.panel(Kind::BreakJoin, &values);
    assert_eq!(part.body_count(), 1);
}

#[test]
fn each_action_shows_its_selections() {
    let joined = panel_map([("action", chosen(ACTIONS[1]))]);
    for (field, in_break) in [("curve", true), ("keypoint", true), ("curves", false)] {
        assert_eq!(
            is_shown(field, &InitialPanelValues::new()),
            in_break,
            "{field}"
        );
        assert_eq!(is_shown(field, &joined), !in_break, "{field}");
    }
}
