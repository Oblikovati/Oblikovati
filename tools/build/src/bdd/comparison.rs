// SPDX-License-Identifier: GPL-2.0-only
//! The scenarios that pass or fail now and did not before (#4429).

use super::{
    result_store::History,
    summary::{Results, ScenarioResult, label, scenario_line},
};

/// One line for each scenario with a different result, then one line with the numbers.
///
/// A scenario with both results before gets its own word: its result now is not proof of a change.
pub(super) fn comparison(before: &History, now: &Results) -> String {
    let mut text = String::new();
    let mut counts = [0_usize; 5];
    for (key, result) in now {
        let change = change_of(before.get(key).map(Vec::as_slice), result);
        counts[change as usize] += 1;
        if let Some(word) = change.word() {
            let line = scenario_line(&label(key, result), result);
            text += &format!("{word}: {line}");
        }
    }
    let [same, passes, fails, unstable, unknown] = counts;
    text + &format!(
        "COMPARED: {passes} now pass, {fails} now fail, {unstable} unstable before, {same} same, \
         {unknown} without a stored result\n"
    )
}

#[derive(Clone, Copy)]
enum Change {
    Same,
    NowPasses,
    NowFails,
    UnstableBefore,
    NotStored,
}

impl Change {
    const fn word(self) -> Option<&'static str> {
        match self {
            Self::Same | Self::NotStored => None,
            Self::NowPasses => Some("NOW PASSES"),
            Self::NowFails => Some("NOW FAILS"),
            Self::UnstableBefore => Some("UNSTABLE BEFORE"),
        }
    }
}

fn change_of(before: Option<&[ScenarioResult]>, now: &ScenarioResult) -> Change {
    let Some(before) = before.filter(|results| !results.is_empty()) else {
        return Change::NotStored;
    };
    let passed = before.iter().filter(|one| one.failure.is_none()).count();
    match (passed == before.len(), passed == 0, now.failure.is_none()) {
        (false, false, _) => Change::UnstableBefore,
        (false, _, true) => Change::NowPasses,
        (true, _, false) => Change::NowFails,
        _ => Change::Same,
    }
}

#[cfg(test)]
#[path = "comparison_tests.rs"]
mod tests;
