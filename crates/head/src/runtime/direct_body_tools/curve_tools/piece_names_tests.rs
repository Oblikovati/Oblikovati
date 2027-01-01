// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn piece(index: i64, feature_id: u64) -> BodyInfo {
    BodyInfo {
        index,
        feature_id,
        ..BodyInfo::default()
    }
}

fn names(features: &[u64], bodies: &[BodyInfo]) -> Vec<(i64, String)> {
    let named = piece_names("Rail", features, bodies).into_iter();
    named.map(|args| (args.body_index, args.name)).collect()
}

/// Feature 7 left its second piece only, because feature 9 divided the first one.
#[test]
fn the_numbers_go_from_the_start_of_the_curve_to_its_end() {
    let bodies = [piece(0, 3), piece(1, 7), piece(2, 9), piece(3, 9)];
    let expected = [(2, "Rail_1"), (3, "Rail_2"), (1, "Rail_3")];
    assert_eq!(
        names(&[7, 9], &bodies),
        expected.map(|(at, name)| (at, name.to_owned()))
    );
}

#[test]
fn a_closed_curve_that_only_opens_keeps_its_name() {
    assert_eq!(names(&[7], &[piece(4, 7)]), [(4, "Rail".to_owned())]);
}
