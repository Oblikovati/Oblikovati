// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn both(source: &str, is_piece: bool, taken: &[&str]) -> [String; 2] {
    let names = piece_names(source, is_piece, taken);
    [names.rest, names.subset]
}

#[test]
fn the_rest_is_the_first_piece_and_the_subset_the_second_one() {
    assert_eq!(both("Scan", false, &["Scan"]), ["Scan_1", "Scan_2"]);
}

#[test]
fn a_piece_that_is_divided_again_keeps_its_name() {
    let taken = ["Scan_1", "Scan_2"];
    assert_eq!(both("Scan_1", true, &taken), ["Scan_1", "Scan_3"]);
}

/// The number in the name of a mesh that no subset made is a part of that name.
#[test]
fn a_mesh_with_a_number_in_its_name_keeps_that_number() {
    assert_eq!(both("Part_7", false, &[]), ["Part_7_1", "Part_7_2"]);
}

#[test]
fn a_name_that_another_body_has_is_not_used_again() {
    assert_eq!(both("Scan", false, &["Scan_1"]), ["Scan_2", "Scan_3"]);
}
