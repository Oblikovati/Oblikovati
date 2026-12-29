// SPDX-License-Identifier: GPL-2.0-only
use super::{
    DrawingSectionSpec,
    section_legs::{SectionLeg, stepped_line},
};
use serde_json::json;

fn legs(line: &[[f64; 2]], section_type: &str) -> Result<Vec<SectionLeg>, String> {
    let spec = json!({"identifier": "A", "linePointsMm": line});
    let spec: DrawingSectionSpec = serde_json::from_value(spec).unwrap();
    spec.legs(Some(section_type))
}

fn leg(ends_mm: [[f64; 2]; 2], open: [bool; 2]) -> SectionLeg {
    SectionLeg { ends_mm, open }
}

#[test]
fn a_straight_line_cuts_through_and_a_half_line_ends_at_its_last_point() {
    let line = [[-20.0, 5.0], [3.0, 5.0]];
    let ends = [[-20.0, -5.0], [3.0, -5.0]];
    assert_eq!(legs(&line, "none"), Ok(vec![leg(ends, [true, true])]));
    assert_eq!(legs(&line, "half"), Ok(vec![leg(ends, [true, false])]));
    let refused = legs(&line, "quarter").unwrap_err();
    assert!(refused.contains("\"quarter\""), "{refused}");
}

#[test]
fn a_line_without_points_is_refused() {
    let refused = legs(&[], "none").unwrap_err();
    assert!(refused.contains("0 points"), "{refused}");
}

#[test]
fn a_stepped_line_has_one_leg_on_each_side_of_its_step() {
    let line = stepped_line([-20.0, 5.0], [20.0, -4.0]);
    let expected = vec![
        leg([[-20.0, -5.0], [0.0, -5.0]], [true, false]),
        leg([[0.0, 4.0], [20.0, 4.0]], [false, true]),
    ];
    assert_eq!(legs(&line, "none"), Ok(expected));
    let upright = stepped_line([2.0, -9.0], [4.0, 9.0]);
    assert_eq!(upright, [[2.0, -9.0], [2.0, 0.0], [4.0, 0.0], [4.0, 9.0]]);
}

#[test]
fn a_line_that_ends_with_a_step_keeps_the_side_after_it() {
    let line = [[-20.0, 0.0], [1.0, 0.0], [1.0, 30.0]];
    let expected = leg([[-20.0, 0.0], [1.0, 0.0]], [true, false]);
    assert_eq!(legs(&line, "none"), Ok(vec![expected]));
}

#[test]
fn an_oblique_leg_has_two_distances_and_a_line_that_turns_back_is_refused() {
    let oblique = [[0.0, 0.0], [10.0, 0.0], [20.0, 5.0]];
    let expected = vec![
        leg([[0.0, 0.0], [10.0, 0.0]], [true, false]),
        leg([[10.0, 0.0], [20.0, -5.0]], [false, true]),
    ];
    assert_eq!(legs(&oblique, "none"), Ok(expected));
    let back = [[0.0, 0.0], [10.0, 0.0], [4.0, 0.0]];
    let refused = legs(&back, "none").unwrap_err();
    assert!(refused.contains("turns back from [10.0, 0.0]"), "{refused}");
}
