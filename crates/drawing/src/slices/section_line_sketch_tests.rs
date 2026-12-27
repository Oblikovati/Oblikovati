// SPDX-License-Identifier: GPL-2.0-only
//! Tests for the sketch of a cutting line (#4434).

use super::extended;

const LINE: [[f64; 2]; 2] = [[0.0, -30.0], [0.0, 30.0]];

#[test]
fn a_new_line_joins_the_nearest_end() {
    let at_last = extended(&LINE, [[0.4, 30.0], [20.0, 30.0]], 1.0).unwrap();
    assert_eq!(at_last, [LINE[0], LINE[1], [20.0, 30.0]]);
    let drawn_to_first = extended(&LINE, [[-20.0, -30.0], [0.0, -30.4]], 1.0).unwrap();
    assert_eq!(drawn_to_first, [[-20.0, -30.0], LINE[0], LINE[1]]);
}

#[test]
fn a_line_that_touches_no_end_is_refused() {
    let refused = extended(&LINE, [[5.0, 0.0], [20.0, 0.0]], 1.0).unwrap_err();
    let reason = refused.to_string();
    assert!(reason.contains("an end of the cutting line"), "{reason}");
    assert!(extended(&[], LINE, 1.0).is_err());
}
