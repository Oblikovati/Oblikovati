// SPDX-License-Identifier: GPL-2.0-only
//! Which sets of relations get the complete search.
use super::{Contradictions, Question};
use crate::positioning::seed::SEEDS;

fn question(relations: &[&str]) -> Question {
    relations.iter().map(|text| (*text).to_owned()).collect()
}

#[test]
fn a_set_with_a_known_contradiction_gets_one_try() {
    let mut known = Contradictions::default();
    assert_eq!(known.seeds(&question(&["a", "b"])), SEEDS);
    known.remember(question(&["a", "b"]));
    assert_eq!(known.seeds(&question(&["a", "b"])), 1);
    assert_eq!(known.seeds(&question(&["a", "b", "c"])), 1);
}

#[test]
fn a_smaller_or_a_changed_set_gets_the_complete_search() {
    let mut known = Contradictions::default();
    known.remember(question(&["a", "b"]));
    assert_eq!(known.seeds(&question(&["a"])), SEEDS);
    assert_eq!(known.seeds(&question(&["a", "b with a new offset"])), SEEDS);
}
