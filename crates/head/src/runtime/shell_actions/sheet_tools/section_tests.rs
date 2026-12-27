// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for section view sheet-tool placement.

use super::beside;

#[test]
fn a_new_section_starts_to_the_right_or_above() {
    // The diagonal of the parent is 50 mm.
    let bounds = [[0.0, 0.0], [30.0, 40.0]];
    let up = [[15.0, -5.0], [15.0, 45.0]];
    let level = [[-5.0, 20.0], [35.0, 20.0]];
    for line in [up, [up[1], up[0]]] {
        assert_eq!(beside(line, bounds), Some([85.0, 20.0]));
    }
    for line in [level, [level[1], level[0]]] {
        assert_eq!(beside(line, bounds), Some([15.0, 90.0]));
    }
    assert_eq!(beside([[1.0; 2]; 2], bounds), None);
}
