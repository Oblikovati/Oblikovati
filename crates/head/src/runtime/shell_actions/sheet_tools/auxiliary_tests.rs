// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for auxiliary view sheet-tool placement.

use super::*;

#[test]
fn the_preview_stays_square_to_the_edge() {
    let level = [[0.0, 0.0], [10.0, 0.0]];
    let from = [5.0, -5.0];
    let half = [3.0, 4.0];
    let place = |pointer| beside_edge(level, from, half, pointer);
    assert_eq!(place(Some([90.0, 40.0])), Some([5.0, 40.0]));
    assert_eq!(place(None), Some([5.0, 25.0]));
    let point = [[1.0, 1.0]; 2];
    assert_eq!(beside_edge(point, from, half, None), None);
}
