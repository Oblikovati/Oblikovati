// SPDX-License-Identifier: GPL-2.0-only
//! Equal intervals between the lines of a cage (#4405).
use super::{super::EdgeInsertion, super::cage_checks_tests::*, *};

fn near(location: f64) -> EdgeInsertion {
    EdgeInsertion {
        location,
        is_on_both_sides: false,
        keeps_surface: false,
        ..EdgeInsertion::MIDDLE
    }
}

#[test]
fn an_edge_near_a_side_goes_to_the_middle_of_a_box() {
    let source = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    let source = source.with_inserted_edges(&[[0, 1]], near(0.3)).unwrap();
    let made = source.with_equal_intervals().unwrap();
    assert!(
        made.vertices[8..].iter().all(|at| at[1].abs() < 1e-12),
        "{:?}",
        made.vertices
    );
    assert_eq!(made.vertices[..8], source.vertices[..8]);
    assert!((volume(&made) - 8.0).abs() < 1e-12);
    let reason = made.with_equal_intervals().unwrap_err().to_string();
    assert!(reason.contains("all intervals are equal"), "{reason}");
}

#[test]
fn the_lines_of_a_sheet_move_between_its_borders() {
    let sheet = SubdCage::plane_grid(2, 2, 3.0, 2.0).unwrap();
    let sheet = sheet.with_inserted_edges(&[[0, 1]], near(0.2)).unwrap();
    let made = sheet.with_equal_intervals().unwrap();
    let mut columns: Vec<_> = made
        .vertices
        .iter()
        .map(|at| (at[0] * 1e6).round() as i64)
        .collect();
    columns.sort_unstable();
    columns.dedup();
    assert_eq!(columns, [-1_500_000, -500_000, 500_000, 1_500_000]);
}

#[test]
fn a_line_with_a_crease_stays() {
    let sheet = SubdCage::plane_grid(3, 1, 3.0, 1.0).unwrap();
    let mut sheet = sheet;
    // The line of vertices 2 and 3 is at x = -0.5.
    for vertex in [2, 3] {
        sheet.vertices[vertex][0] = -1.2;
    }
    sheet.edge_creases.insert((2, 3), 1.0);
    let made = sheet.with_equal_intervals().unwrap();
    assert_eq!(made.vertices[2][0], -1.2);
    assert!((made.vertices[4][0] - 0.15).abs() < 1e-12);
}
