// SPDX-License-Identifier: GPL-2.0-only
//! The lines of a selected part of a form (#4405).
use super::*;

fn square() -> SubdCage {
    let vertices = vec![[0.0; 3], [2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]];
    SubdCage::new(vertices, vec![vec![0, 1, 2, 3]]).unwrap()
}

#[test]
fn each_part_has_its_own_lines() {
    let lines = |part| square().part_lines(Some(part));
    assert_eq!(lines("vertex/2"), Some(vec![[[2.0, 2.0, 0.0]; 2]]));
    let edge = [[2.0, 0.0, 0.0], [2.0, 2.0, 0.0]];
    assert_eq!(lines("edge/1"), Some(vec![edge]));
    assert_eq!(lines("face/0").map(|border| border.len()), Some(4));
    assert_eq!(square().part_lines(None), lines("face/0"));
}

#[test]
fn a_part_that_the_form_does_not_have_has_no_lines() {
    for part in ["vertex/4", "edge/4", "face/1", "face", "face/x", "body/0"] {
        assert_eq!(square().part_lines(Some(part)), None, "{part}");
    }
}
