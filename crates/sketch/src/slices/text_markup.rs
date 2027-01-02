// SPDX-License-Identifier: GPL-2.0-only
//! The marks that a user types in the Text tool: `<b>`, `<i>`, `<u>`, and `<s>` give a style to
//! some of the characters, and `<name>` links a parameter (#4426).
use super::tool_fields::TEXT_STYLES;
use oblikovati_api::types::{
    SKETCH_TEXT_FIELD_PLACEHOLDER, SketchTextField, SketchTextFieldKind, SketchTextRun,
};
use oblikovati_parameters::ParameterSheet;

/// The text without its marks.
#[derive(Default)]
pub(super) struct MarkedText {
    pub content: String,
    pub runs: Vec<SketchTextRun>,
    pub linked: Vec<SketchTextField>,
}

enum Mark<'a> {
    Style(char, bool),
    Parameter(&'a str),
}

/// Read the marks of `raw`. The other characters stay as the user typed them.
/// `base` is the style that all characters have, one of `TEXT_STYLES`.
pub(super) fn read_marks(raw: &str, base: &str, sheet: &ParameterSheet) -> MarkedText {
    let mut text = MarkedText::default();
    let (mut style, mut open, mut rest) = (base_style(base), Vec::new(), raw);
    while let Some(character) = rest.chars().next() {
        let Some((mark, tail)) = mark_at(rest, &open, sheet) else {
            let (one, tail) = rest.split_at(character.len_utf8());
            text.push(one, &style);
            rest = tail;
            continue;
        };
        apply_mark(&mut text, &mut open, mark, &style);
        style = with_letters(base_style(base), &open);
        rest = tail;
    }
    text
}

fn apply_mark(text: &mut MarkedText, open: &mut Vec<char>, mark: Mark<'_>, style: &SketchTextRun) {
    match mark {
        Mark::Parameter(name) => text.link(name, style),
        Mark::Style(letter, true) => open.push(letter),
        Mark::Style(letter, false) => open.retain(|it| *it != letter),
    }
}

/// A style mark needs its end mark, thus `<b>` alone can be the parameter `b` or plain text.
fn mark_at<'a>(
    rest: &'a str,
    open: &[char],
    sheet: &ParameterSheet,
) -> Option<(Mark<'a>, &'a str)> {
    let (name, tail) = rest.strip_prefix('<')?.split_once('>')?;
    let name = name.trim();
    for letter in ['b', 'i', 'u', 's'] {
        let end = format!("</{letter}>");
        if name.strip_prefix('/') == Some(letter.to_string().as_str()) && open.contains(&letter) {
            return Some((Mark::Style(letter, false), tail));
        }
        if name == letter.to_string() && tail.contains(&end) {
            return Some((Mark::Style(letter, true), tail));
        }
    }
    sheet.find(name)?;
    Some((Mark::Parameter(name), tail))
}

fn base_style(base: &str) -> SketchTextRun {
    debug_assert!(TEXT_STYLES.contains(&base), "{base:?}");
    SketchTextRun {
        bold: base.contains("Bold"),
        italic: base.contains("Italic"),
        underline: base == "Underline",
        strike_through: base == "Strikethrough",
        ..Default::default()
    }
}

fn with_letters(base: SketchTextRun, open: &[char]) -> SketchTextRun {
    SketchTextRun {
        bold: base.bold || open.contains(&'b'),
        italic: base.italic || open.contains(&'i'),
        underline: base.underline || open.contains(&'u'),
        strike_through: base.strike_through || open.contains(&'s'),
        ..base
    }
}

impl MarkedText {
    fn push(&mut self, piece: &str, style: &SketchTextRun) {
        let start = self.length();
        self.content.push_str(piece);
        let end = self.length();
        if *style == SketchTextRun::default() {
            return;
        }
        let next = SketchTextRun {
            start,
            end,
            ..style.clone()
        };
        if let Some(last) = self.runs.last_mut()
            && extends_run(last, &next)
        {
            last.end = end;
        } else {
            self.runs.push(next);
        }
    }
}

fn extends_run(last: &SketchTextRun, next: &SketchTextRun) -> bool {
    last.end == next.start
        && *last
            == (SketchTextRun {
                start: last.start,
                end: next.start,
                ..next.clone()
            })
}

impl MarkedText {
    fn link(&mut self, name: &str, style: &SketchTextRun) {
        self.linked.push(SketchTextField {
            at: self.length(),
            kind: SketchTextFieldKind("modelParameter".into()),
            parameter: name.into(),
            precision: None,
        });
        self.push(SKETCH_TEXT_FIELD_PLACEHOLDER, style);
    }

    fn length(&self) -> u32 {
        u32::try_from(self.content.chars().count()).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
#[path = "text_markup_tests.rs"]
mod tests;
