// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for ribbon additional-command column layout.

use super::{Columns, TextRows};

#[test]
fn many_commands_get_more_columns_and_not_more_rows() {
    assert_eq!(Columns::of(3).width(), 230.);
    assert_eq!(Columns::of(5).width(), 230.);
    assert_eq!(Columns::of(14).width(), 510.);
    assert_eq!(Columns::rows(14), 5);
    assert_eq!(Columns::rows(2), 2);
    assert_eq!(Columns::of(14).place(4), [0, 4]);
    assert_eq!(Columns::of(14).place(13), [2, 3]);
    assert_eq!(Columns::of(14).cell_width(510., 5.), 500. / 3.);
}

#[test]
fn each_command_has_its_place_and_the_cursor_ends_below_them() {
    let rows = TextRows {
        columns: Columns::of(7),
        origin: [10., 20.],
        gap: [4., 2.],
        cell: [100., 28.],
    };
    assert_eq!(rows.place(0), [10., 20.]);
    assert_eq!(rows.place(6), [114., 50.]);
    assert_eq!(rows.end(7), [10., 170.]);
}
