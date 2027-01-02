// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the comparison with stored results.

use super::comparison;
use crate::bdd::{
    result_store::History,
    summary::{Results, ScenarioResult},
};

fn result(is_passed: bool) -> ScenarioResult {
    ScenarioResult {
        name: "Round".into(),
        failure: (!is_passed).then(|| "no arc".into()),
    }
}

#[test]
fn only_a_different_result_gets_a_line() {
    let key = |line| ("features/sketch/fillet/scenario.feature".to_owned(), line);
    let before: [(u64, &[bool]); 5] = [
        (1, &[true]),
        (2, &[true, true]),
        (3, &[false]),
        (4, &[false]),
        (5, &[true, false]),
    ];
    let before: History = before
        .into_iter()
        .map(|(line, runs)| (key(line), runs.iter().copied().map(result).collect()))
        .collect();
    let now = [true, false, true, false, true, true].into_iter();
    let now: Results = (1..).map(key).zip(now.map(result)).collect();
    let wanted = "NOW FAILS: FAIL sketch/fillet:2 Round | no arc
NOW PASSES: PASS sketch/fillet:3 Round
UNSTABLE BEFORE: PASS sketch/fillet:5 Round
COMPARED: 1 now pass, 1 now fail, 1 unstable before, 2 same, 1 without a stored result
";
    assert_eq!(comparison(&before, &now), wanted);
}
