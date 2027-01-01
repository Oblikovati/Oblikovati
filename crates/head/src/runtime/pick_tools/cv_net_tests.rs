// SPDX-License-Identifier: GPL-2.0-only
//! Groups of control vertices on an open and on a closed grid (#4405).
use super::{Cell, CvNet, is_cv};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

fn owner() -> [String; 2] {
    ["b0".into(), "f0".into()]
}

fn flat(rows: usize, columns: usize) -> CvNet {
    let places = (0..rows).flat_map(|r| (0..columns).map(move |c| [r as f64, c as f64, 0.0]));
    CvNet::new(owner(), [rows, columns], places.collect()).unwrap()
}

/// A tube: the row `rows - 1` is at the place of the row 0.
fn tube(rows: usize, columns: usize) -> CvNet {
    let at = |r: usize, c: usize| {
        let angle = TAU * (r % (rows - 1)) as f64 / (rows - 1) as f64;
        [angle.cos(), angle.sin(), c as f64]
    };
    let places = (0..rows).flat_map(|r| (0..columns).map(move |c| at(r, c)));
    CvNet::new(owner(), [rows, columns], places.collect()).unwrap()
}

fn block(rows: std::ops::Range<usize>, columns: std::ops::Range<usize>) -> BTreeSet<Cell> {
    rows.flat_map(|r| columns.clone().map(move |c| [r, c]))
        .collect()
}

#[test]
fn a_net_needs_one_place_for_each_cell() {
    assert!(CvNet::new(owner(), [2, 2], vec![[0.0; 3]; 3]).is_none());
    assert!(CvNet::new(owner(), [0, 0], Vec::new()).is_none());
}

#[test]
fn the_text_of_a_cv_gives_its_cell_again() {
    let net = flat(3, 4);
    assert_eq!(net.item([2, 3]), "cv:b0:f0:2:3");
    assert_eq!(net.cell_of("cv:b0:f0:2:3"), Some([2, 3]));
    for other in ["cv:b1:f0:2:3", "cv:b0:f0:3:0", "cv:b0:f0:2", "face:f0"] {
        assert_eq!(net.cell_of(other), None, "{other}");
    }
}

#[test]
fn an_edit_point_is_not_the_cv_with_the_same_number() {
    let points = flat(3, 1).of_edit_points();
    assert_eq!(points.item([1, 0]), "ep:b0:f0:1:0");
    assert_eq!(points.cell_of("cv:b0:f0:1:0"), None);
    assert!(is_cv("ep:b0:f0:1:0") && points.is_edit_points());
}

#[test]
fn one_cv_in_the_middle_grows_to_nine_and_shrinks_back() {
    let net = flat(5, 5);
    let grown = net.grown(&BTreeSet::from([[2, 2]]));
    assert_eq!(grown, block(1..4, 1..4));
    assert_eq!(net.shrunk(&grown), BTreeSet::from([[2, 2]]));
    assert!(net.shrunk(&block(1..3, 1..3)).is_empty());
}

#[test]
fn a_block_at_the_side_loses_its_side_too() {
    let net = flat(5, 5);
    assert_eq!(net.shrunk(&block(0..4, 0..4)), block(1..3, 1..3));
}

#[test]
fn a_selection_grows_over_the_seam_and_the_seam_counts_one_time() {
    let net = tube(7, 3);
    assert_eq!(net.item([6, 1]), net.item([0, 1]));
    assert_eq!(net.cells().len(), 18);
    let grown = net.grown(&BTreeSet::from([[0, 1]]));
    let rows: BTreeSet<_> = grown.iter().map(|cell| cell[0]).collect();
    assert_eq!((grown.len(), rows), (9, BTreeSet::from([0, 1, 5])));
}

#[test]
fn a_step_stops_at_an_open_end_and_goes_over_a_seam() {
    let net = tube(7, 3);
    assert_eq!(net.step([5, 0], 0, true), Some([0, 0]));
    assert_eq!(net.step([0, 0], 0, false), Some([5, 0]));
    assert_eq!(net.step([0, 2], 1, true), None);
    assert_eq!(net.step([0, 0], 1, false), None);
}

#[test]
fn the_hull_has_segments_faces_and_rows() {
    let net = flat(3, 4);
    assert_eq!(net.segments().len(), 2 * 4 + 3 * 3);
    assert_eq!(net.faces().len(), 6);
    let along_rows = net.row_through([1, 2], 0);
    assert_eq!(along_rows, [[0, 2], [1, 2], [2, 2]]);
    assert_eq!(net.row_through([1, 2], 1).len(), 4);
}

#[test]
fn a_curve_is_one_row() {
    let net = flat(1, 4);
    assert_eq!((net.segments().len(), net.faces().len()), (3, 0));
    let inner = net.shrunk(&block(0..1, 0..4));
    assert_eq!(inner, block(0..1, 1..3));
}
