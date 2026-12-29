// SPDX-License-Identifier: GPL-2.0-only
//! Marks at the start of paragraphs, and the case of letters (#4429). The marks are letters of the
//! text, thus a saved text has them too.

use super::rich_text::{GuiRichText, GuiTextRun, Letter, word};
use std::ops::Range;

const INDENT: &str = "  ";
const BULLET: &str = "\u{2022} ";
/// Longer words before a point are not numbers of paragraphs.
const LONGEST_NUMBER: usize = 5;
const ROMAN: [(usize, &str); 9] = [
    (100, "c"),
    (90, "xc"),
    (50, "l"),
    (40, "xl"),
    (10, "x"),
    (9, "ix"),
    (5, "v"),
    (4, "iv"),
    (1, "i"),
];

/// What a paragraph starts with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ParagraphMark {
    Bullet,
    Number,
    LowerLetter,
    UpperLetter,
    LowerRoman,
    UpperRoman,
}

/// The rows of the list of number styles: the first two marks of each one.
pub(super) const NUMBER_STYLES: [(&str, Option<ParagraphMark>); 6] = [
    ("None", None),
    ("1. 2.", Some(ParagraphMark::Number)),
    ("a. b.", Some(ParagraphMark::LowerLetter)),
    ("A. B.", Some(ParagraphMark::UpperLetter)),
    ("i. ii.", Some(ParagraphMark::LowerRoman)),
    ("I. II.", Some(ParagraphMark::UpperRoman)),
];

impl ParagraphMark {
    /// The mark of the paragraph number `nth`, from one.
    fn prefix(self, nth: usize) -> String {
        let number = match self {
            Self::Bullet => return format!("{INDENT}{BULLET}"),
            Self::Number => nth.to_string(),
            Self::LowerLetter => letters_of(nth),
            Self::UpperLetter => letters_of(nth).to_uppercase(),
            Self::LowerRoman => roman(nth),
            Self::UpperRoman => roman(nth).to_uppercase(),
        };
        format!("{INDENT}{number}. ")
    }
}

/// a to z, and then aa, ab, and so on.
fn letters_of(mut nth: usize) -> String {
    let mut found = Vec::new();
    while nth > 0 {
        found.push(char::from(b'a' + ((nth - 1) % 26) as u8));
        nth = (nth - 1) / 26;
    }
    found.iter().rev().collect()
}

fn roman(mut nth: usize) -> String {
    let mut found = String::new();
    for (value, letters) in ROMAN {
        found.push_str(&letters.repeat(nth / value));
        nth %= value;
    }
    found
}

/// The number of letters of the mark that a paragraph has.
fn mark_length(paragraph: &str) -> usize {
    let Some(rest) = paragraph.strip_prefix(INDENT) else {
        return 0;
    };
    if rest.starts_with(BULLET) {
        return INDENT.len() + BULLET.chars().count();
    }
    let Some((number, _)) = rest.split_once(". ") else {
        return 0;
    };
    let is_number = number.chars().all(|it| it.is_ascii_digit())
        || number.chars().all(|it| it.is_ascii_alphabetic());
    let fits = is_number && (1..=LONGEST_NUMBER).contains(&number.len());
    usize::from(fits) * (INDENT.len() + number.len() + ". ".len())
}

/// The mark of the paragraph with the letter `at`.
pub(super) fn mark_at(text: &GuiRichText, at: usize) -> Option<ParagraphMark> {
    let plain = text.text();
    let line = plain.chars().take(at).filter(|it| *it == '\n').count();
    let paragraphs: Vec<&str> = plain.split('\n').collect();
    let before = paragraphs[..line].iter().rev();
    let nth = 1 + before.take_while(|it| mark_length(it) > 0).count();
    let length = mark_length(paragraphs[line]);
    let mark: String = paragraphs[line].chars().take(length).collect();
    let numbers = NUMBER_STYLES.iter().filter_map(|(_, style)| *style);
    let mut styles = numbers.chain([ParagraphMark::Bullet]);
    styles.find(|style| style.prefix(nth) == mark)
}

/// Give the paragraphs of `range` a mark, or remove their marks; the answer has the letters of
/// these paragraphs.
pub(super) fn with_marks(
    text: &GuiRichText,
    range: &Range<usize>,
    mark: Option<ParagraphMark>,
) -> (GuiRichText, Range<usize>) {
    let letters: Vec<Letter> = text.letters().collect();
    let paragraphs = paragraphs_of(&letters, range);
    let mut found = letters[..paragraphs.start].to_vec();
    let lines = lines_of(&letters[paragraphs.clone()]);
    for (index, line) in lines.into_iter().enumerate() {
        found.extend(marked_line(line, mark.map(|it| it.prefix(index + 1))));
    }
    let marked = paragraphs.start..found.len();
    found.extend_from_slice(&letters[paragraphs.end..]);
    (GuiRichText::from_letters(found.into_iter()), marked)
}

/// The full paragraphs that have a letter of `range`.
fn paragraphs_of(letters: &[Letter], range: &Range<usize>) -> Range<usize> {
    let before = letters[..range.start].iter().rposition(ends_line);
    let after = letters[range.end..].iter().position(ends_line);
    let end = after.map_or(letters.len(), |length| range.end + length);
    before.map_or(0, |at| at + 1)..end
}

/// Each line with its end. The user can start a list in an empty line, thus the last one counts.
fn lines_of(letters: &[Letter]) -> Vec<&[Letter]> {
    let mut lines: Vec<_> = letters.split_inclusive(ends_line).collect();
    if letters.last().is_none_or(ends_line) {
        lines.push(&[]);
    }
    lines
}

fn ends_line((letter, _): &Letter) -> bool {
    *letter == '\n'
}

fn marked_line(paragraph: &[Letter], prefix: Option<String>) -> Vec<Letter> {
    let content = &paragraph[mark_length(&word(paragraph))..];
    let look = content.first().map(|(_, look)| look.look_of_new_letters());
    let look: GuiTextRun = look.unwrap_or_default();
    let prefix = prefix.unwrap_or_default();
    let prefix = prefix.chars().map(|letter| (letter, look.clone()));
    prefix.chain(content.iter().cloned()).collect()
}

/// Change the case of the letters of `range`; the answer has the new place of these letters.
pub(super) fn with_case(
    text: &GuiRichText,
    range: &Range<usize>,
    upper: bool,
) -> (GuiRichText, Range<usize>) {
    let letters: Vec<Letter> = text.letters().collect();
    let changed = letters[range.clone()].iter();
    let changed: Vec<Letter> = changed.flat_map(|it| in_case(it, upper)).collect();
    let end = range.start + changed.len();
    let before = letters[..range.start].iter().cloned();
    let after = letters[range.end..].iter().cloned();
    let text = GuiRichText::from_letters(before.chain(changed).chain(after));
    (text, range.start..end)
}

/// One letter can have two capital letters. The host writes the letters of a live value.
fn in_case((letter, look): &Letter, upper: bool) -> Vec<Letter> {
    let word: String = match (look.field.is_some(), upper) {
        (true, _) => letter.to_string(),
        (false, true) => letter.to_uppercase().collect(),
        (false, false) => letter.to_lowercase().collect(),
    };
    word.chars().map(|letter| (letter, look.clone())).collect()
}
