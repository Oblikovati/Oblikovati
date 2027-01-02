// SPDX-License-Identifier: GPL-2.0-only
//! The exact texts of the index, and its agreement with `cucumber`.

use super::{KeywordIndex, exact_text};
use cucumber::codegen::Regex;

fn index(patterns: &[&str]) -> KeywordIndex {
    KeywordIndex::of(
        patterns
            .iter()
            .map(|text| Regex::new(text).expect("pattern")),
    )
}

#[test]
fn an_escaped_text_is_exact_and_a_class_is_not() {
    assert_eq!(
        exact_text(r"^2\.5 mm \(in\)$").as_deref(),
        Some("2.5 mm (in)")
    );
    for pattern in [r"^\d mm$", "^a.b$", "^(a|b)$", "no anchors", "^half"] {
        assert_eq!(exact_text(pattern), None, "{pattern}");
    }
}

#[test]
fn a_step_counts_each_binding_that_accepts_it() {
    let index = index(&["^I press OK$", r"^I press (\w+)$", "^I press OK$"]);
    assert_eq!(index.count("I press OK"), 3);
    assert_eq!(index.count("I press Cancel"), 1);
    assert_eq!(index.count("I press OK now"), 0);
}
