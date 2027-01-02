// SPDX-License-Identifier: GPL-2.0-only
//! The levels of Pick Reference (#4405).
use super::*;

#[test]
fn a_level_takes_the_file_or_one_alternative_of_it() {
    let body = |index: i64, feature_id: u64| BodyInfo {
        index,
        feature_id,
        key: format!("k{index}"),
        ..BodyInfo::default()
    };
    let bodies = [body(0, 1), body(1, 1), body(2, 2), body(3, 3)];
    let files = [(1, "a.opd"), (2, "a.opd"), (3, "b.opd")];
    let files = files.map(|(id, file)| (id, file.to_owned())).into();
    let taken = |level: &str| at_level(level, &files, &bodies, &["body/0".into()]).len();
    assert_eq!(["Component", "Alternative", "File"].map(taken), [1, 2, 3]);
}
