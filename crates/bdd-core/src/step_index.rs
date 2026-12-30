// SPDX-License-Identifier: GPL-2.0-only
//! The bindings of the steps, ready for a fast search (#4429).
//!
//! `cucumber` tries each of 30,000 patterns for each step. Almost all bindings are exact texts,
//! thus this index finds them in a set, and only the rest is one common pattern search.

use crate::world::BddWorld;
use cucumber::{
    codegen::{Regex, StepConstructor, WorldInventory, inventory},
    gherkin::StepType,
};
use std::collections::HashMap;

/// The characters that make a pattern more than an exact text.
const SPECIAL: &str = r"\.+*?()|[]{}^$";

type Given = <BddWorld as WorldInventory>::Given;
type When = <BddWorld as WorldInventory>::When;
type Then = <BddWorld as WorldInventory>::Then;

/// The bindings of one keyword.
#[derive(Default)]
struct KeywordIndex {
    exact: HashMap<String, usize>,
    patterns: Vec<Regex>,
}

impl KeywordIndex {
    fn of(bindings: impl Iterator<Item = Regex>) -> Self {
        let mut index = Self::default();
        for pattern in bindings {
            match exact_text(pattern.as_str()) {
                Some(text) => *index.exact.entry(text).or_default() += 1,
                None => index.patterns.push(pattern),
            }
        }
        index
    }

    fn count(&self, text: &str) -> usize {
        let exact = self.exact.get(text).copied().unwrap_or_default();
        let patterns = self.patterns.iter();
        exact + patterns.filter(|pattern| pattern.is_match(text)).count()
    }
}

/// All compiled bindings of [`BddWorld`], by keyword.
///
/// # Example
/// ```
/// use cucumber::gherkin::StepType;
/// use oblikovati_bdd_core::step_index::StepIndex;
/// let index = StepIndex::of_world();
/// assert_eq!(index.count(StepType::When, "I do a thing that no step has"), 0);
/// ```
pub struct StepIndex {
    given: KeywordIndex,
    when: KeywordIndex,
    then: KeywordIndex,
}

impl StepIndex {
    /// Read the bindings that the attributes registered.
    pub fn of_world() -> Self {
        Self {
            given: KeywordIndex::of(inventory::iter::<Given>().map(pattern_of)),
            when: KeywordIndex::of(inventory::iter::<When>().map(pattern_of)),
            then: KeywordIndex::of(inventory::iter::<Then>().map(pattern_of)),
        }
    }

    /// The number of bindings for a step: one is correct, more than one is ambiguous.
    pub fn count(&self, keyword: StepType, text: &str) -> usize {
        match keyword {
            StepType::Given => self.given.count(text),
            StepType::When => self.when.count(text),
            StepType::Then => self.then.count(text),
        }
    }
}

fn pattern_of(binding: &impl StepConstructor<BddWorld>) -> Regex {
    let (_, pattern, _) = binding.inner();
    pattern()
}

/// The text of a pattern that accepts only one text.
fn exact_text(pattern: &str) -> Option<String> {
    let escaped = pattern.strip_prefix('^')?.strip_suffix('$')?;
    let mut text = String::with_capacity(escaped.len());
    let mut rest = escaped.chars();
    while let Some(next) = rest.next() {
        let is_escape = next == '\\';
        let real = if is_escape { rest.next()? } else { next };
        // "\\d" is a class of characters, and a bare "." is any character.
        let is_pattern = if is_escape {
            real.is_alphanumeric()
        } else {
            SPECIAL.contains(real)
        };
        if is_pattern {
            return None;
        }
        text.push(real);
    }
    Some(text)
}

#[cfg(test)]
#[path = "step_index_tests.rs"]
mod tests;
