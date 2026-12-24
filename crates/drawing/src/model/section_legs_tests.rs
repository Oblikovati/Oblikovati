// SPDX-License-Identifier: GPL-2.0-only
use super::{
    DrawingSectionSpec,
    section_legs::{SectionLeg, stepped_line},
};
use serde_json::json;

const INF: f64 = f64::INFINITY;

fn legs(line: &[[f64; 2]], section_type: &str) -> Result<Vec<SectionLeg>, String> {
    let spec = json!({"identifier": "A", "linePointsMm": line});
    let spec: DrawingSectionSpec = serde_json::from_value(spec).unwrap();
    spec.legs(Some(section_type))
}

fn leg(range_mm: [f64; 2], offset_mm: f64) -> SectionLeg {
    SectionLeg {
        range_mm,
        offset_mm,
    }
}

#[test]
fn a_straight_line_cuts_through_and_a_half_line_ends_at_its_last_point() {
    let line = [[-20.0, 5.0], [3.0, 5.0]];
    assert_eq!(legs(&line, "none"), Ok(vec![leg([-INF, INF], -5.0)]));
    assert_eq!(legs(&line, "half"), Ok(vec![leg([-INF, 3.0], -5.0)]));
    let refused = legs(&line, "quarter").unwrap_err();
    assert!(refused.contains("\"quarter\""), "{refused}");
}

#[test]
fn a_stepped_line_has_one_leg_on_each_side_of_its_step() {
    let line = stepped_line([-20.0, 5.0], [20.0, -4.0]);
    let expected = vec![leg([-INF, 0.0], -5.0), leg([0.0, INF], 4.0)];
    assert_eq!(legs(&line, "none"), Ok(expected));
    let upright = stepped_line([2.0, -9.0], [4.0, 9.0]);
    assert_eq!(upright, [[2.0, -9.0], [2.0, 0.0], [4.0, 0.0], [4.0, 9.0]]);
}

#[test]
fn a_line_that_ends_with_a_step_keeps_the_side_after_it() {
    let line = [[-20.0, 0.0], [1.0, 0.0], [1.0, 30.0]];
    assert_eq!(legs(&line, "none"), Ok(vec![leg([-INF, 1.0], 0.0)]));
}

#[test]
fn an_oblique_leg_and_a_line_that_turns_back_are_refused() {
    for line in [
        [[0.0, 0.0], [10.0, 0.0], [20.0, 5.0]],
        [[0.0, 0.0], [10.0, 0.0], [4.0, 0.0]],
    ] {
        assert!(
            legs(&line, "none")
                .unwrap_err()
                .contains("from [10.0, 0.0]")
        );
    }
}
