// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for BOM window column widths.

use super::ColumnWidths;

fn measured(seen: [f32; 2]) -> ColumnWidths {
    let mut widths = ColumnWidths::default();
    widths.follow(vec![100., 50.]);
    widths.seen = seen.to_vec();
    widths
}

#[test]
fn new_contents_keep_the_widths_that_the_user_made() {
    let mut moved = measured([40., 50.]);
    let epoch = moved.epoch;
    moved.follow(vec![120., 50.]);
    assert_eq!((moved.epoch, moved.are_fit()), (epoch, false));
    let mut fit = measured([100., 50.]);
    fit.follow(vec![120., 50.]);
    assert_eq!(fit.start, [120., 50.]);
}

#[test]
fn a_new_window_does_not_use_the_old_widths() {
    let old = measured([40., 50.]);
    let mut new = old.start_again();
    new.follow(vec![100., 50.]);
    assert!(new.epoch > old.epoch && new.are_fit());
    assert_eq!(new.start, [100., 50.]);
}

#[test]
fn one_column_can_fit_alone() {
    let mut widths = measured([40., 90.]);
    assert!(widths.can_fit(0) && widths.can_fit(1));
    widths.fit_one(0);
    assert_eq!(widths.start, [100., 90.]);
}
