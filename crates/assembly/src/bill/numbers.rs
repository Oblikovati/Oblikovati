// SPDX-License-Identifier: GPL-2.0-only
//! The item numbers of the rows. A number stays with its row until the person numbers it again.

use super::{BillState, Line, Numbers, table};
use oblikovati_command_core::{BillComponent, BillView, BillViewSettings};
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

const MOST_DIGITS: usize = 9;
const LETTERS: u64 = 26;

/// The number of each line. A line without a saved number gets the next free one of its level.
pub(super) fn all_numbers(
    lines: &[Line<'_>],
    saved: &Numbers,
    settings: &BillViewSettings,
) -> Numbers {
    let mut numbers = Numbers::new();
    number_level(lines, saved, settings, &mut numbers);
    numbers
}

fn number_level(
    lines: &[Line<'_>],
    saved: &Numbers,
    settings: &BillViewSettings,
    numbers: &mut Numbers,
) {
    let known = lines.iter().filter_map(|line| saved.get(&line.key));
    let mut last = known.filter_map(|text| ordinal(text)).max().unwrap_or(0);
    for line in lines {
        let number = saved.get(&line.key).cloned().unwrap_or_else(|| {
            last += 1;
            written(last, settings)
        });
        let _ = numbers.insert(line.key.clone(), number);
        number_level(&line.children, saved, settings, numbers);
    }
}

/// The value of an item number that has only digits or only letters: 3 for "3", "03", and "C".
pub(super) fn ordinal(text: &str) -> Option<u64> {
    if text.bytes().all(|byte| byte.is_ascii_digit()) {
        return text.parse().ok();
    }
    text.bytes().try_fold(0_u64, |value, byte| {
        let letter = byte
            .is_ascii_alphabetic()
            .then(|| byte.to_ascii_uppercase())?;
        let digit = u64::from(letter - b'A') + 1;
        value.checked_mul(LETTERS)?.checked_add(digit)
    })
}

fn written(value: u64, settings: &BillViewSettings) -> String {
    if !settings.alphabetic {
        return format!("{value:0width$}", width = settings.min_digits);
    }
    let text = letters(value);
    match settings.lower_case {
        true => text.to_ascii_lowercase(),
        false => text,
    }
}

/// A to Z, then AA, as the columns of a spreadsheet.
fn letters(mut value: u64) -> String {
    let mut text = Vec::new();
    while value > 0 {
        value -= 1;
        text.push(char::from(
            b'A' + u8::try_from(value % LETTERS).unwrap_or_default(),
        ));
        value /= LETTERS;
    }
    text.iter().rev().collect()
}

/// The rows keep the numbers that the person sees when only the way to write them changes.
pub(super) fn change_settings(
    state: &mut BillState,
    components: &[BillComponent],
    view: BillView,
    settings: &BillViewSettings,
) -> Result<(), DomainError> {
    check(settings)?;
    let before = &state.views[view as usize];
    let format = |it: &BillViewSettings| (it.alphabetic, it.lower_case, it.min_digits);
    if before.enabled && format(before) != format(settings) {
        let lines = table::lines_of(components, view);
        let shown = all_numbers(&lines, state.numbers(view), before);
        *state.numbers_mut(view) = shown;
    }
    state.views[view as usize] = settings.clone();
    Ok(())
}

fn check(settings: &BillViewSettings) -> Result<(), DomainError> {
    let digits = settings.min_digits;
    if !(1..=MOST_DIGITS).contains(&digits) {
        let expected = format!("1 to {MOST_DIGITS} digits, got {digits}");
        return Err(refused("minDigits", expected));
    }
    if settings.delimiter.is_empty() {
        let expected = "a text between the numbers of two levels, got an empty one";
        return Err(refused("delimiter", expected.into()));
    }
    Ok(())
}

pub(super) fn refused(subject: &str, expected: String) -> DomainError {
    DomainError::Validation {
        subject: format!("bill of materials {subject}"),
        expected,
    }
}

/// The first number and the step, as the person wrote them.
pub(super) struct Renumbering<'a> {
    start: u64,
    increment: u64,
    settings: &'a BillViewSettings,
}

impl<'a> Renumbering<'a> {
    pub(super) fn new(
        settings: &'a BillViewSettings,
        start: &str,
        increment: &str,
    ) -> Result<Self, DomainError> {
        let kind = match settings.alphabetic {
            true => "letters, for example A",
            false => "a whole number from 1",
        };
        let is_letters = start.trim().bytes().any(|byte| byte.is_ascii_alphabetic());
        let first = positive(start).filter(|_| is_letters == settings.alphabetic);
        let step = positive(increment).filter(|_| increment.trim().parse::<u64>().is_ok());
        Ok(Self {
            start: first.ok_or_else(|| unevaluated("Start value", start, kind))?,
            increment: step
                .ok_or_else(|| unevaluated("Increment", increment, "a whole number from 1"))?,
            settings,
        })
    }

    fn number(&self, step: u64) -> Result<String, DomainError> {
        let value = step.checked_mul(self.increment);
        let value = value.and_then(|value| value.checked_add(self.start));
        let value = value.ok_or_else(|| {
            let expected = format!("a number for step {step}, got more than {}", u64::MAX);
            refused("Item Renumber", expected)
        })?;
        Ok(written(value, self.settings))
    }
}

fn positive(text: &str) -> Option<u64> {
    ordinal(text.trim()).filter(|value| *value > 0)
}

fn unevaluated(field: &str, text: &str, kind: &str) -> DomainError {
    let expected = format!("{kind}. The expression {text:?} cannot be evaluated");
    refused(field, expected)
}

/// Number the chosen rows of each level again, in the order that the person sees.
pub(super) fn renumber(
    state: &mut BillState,
    components: &[BillComponent],
    (view, chosen): (BillView, Option<&[String]>),
    wanted: &Renumbering<'_>,
) -> Result<(), DomainError> {
    if view == BillView::ModelData {
        let expected = "the Structured or the Parts Only view, got Model Data";
        return Err(refused("Item Renumber", expected.into()));
    }
    let lines = table::sorted_lines(state, components, view);
    let mut numbers = all_numbers(&lines, state.numbers(view), wanted.settings);
    let chosen = chosen.map(|keys| keys.iter().map(String::as_str).collect());
    renumber_level(&lines, chosen.as_ref(), wanted, &mut numbers)?;
    *state.numbers_mut(view) = numbers;
    Ok(())
}

fn renumber_level(
    lines: &[Line<'_>],
    chosen: Option<&BTreeSet<&str>>,
    wanted: &Renumbering<'_>,
    numbers: &mut Numbers,
) -> Result<(), DomainError> {
    let is_chosen = |line: &&Line<'_>| chosen.is_none_or(|keys| keys.contains(line.key.as_str()));
    for (step, line) in (0..).zip(lines.iter().filter(is_chosen)) {
        let _ = numbers.insert(line.key.clone(), wanted.number(step)?);
    }
    refuse_equal_numbers(lines, numbers)?;
    lines
        .iter()
        .try_for_each(|line| renumber_level(&line.children, chosen, wanted, numbers))
}

fn refuse_equal_numbers(lines: &[Line<'_>], numbers: &Numbers) -> Result<(), DomainError> {
    let mut used = BTreeSet::new();
    let same = lines
        .iter()
        .filter_map(|line| numbers.get(&line.key))
        .find(|number| !used.insert(number.as_str()));
    match same {
        Some(number) => {
            let expected = format!("a different number for each row, got {number:?} two times");
            Err(refused("Item Renumber", expected))
        }
        None => Ok(()),
    }
}
