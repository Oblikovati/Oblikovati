// SPDX-License-Identifier: GPL-2.0-only
//! A text with pieces that are bold or italic, as the Format Text window edits it (#4434).

use serde::{Deserialize, Serialize};
use std::ops::Range;

/// A piece of a text with one style.
///
/// # Example
/// ```
/// let run: oblikovati_gui::GuiTextRun = serde_json::from_str(r#"{"text":"Hull"}"#).unwrap();
/// assert!(!run.bold && !run.italic);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuiTextRun {
    pub text: String,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
}

/// A style that a piece of a text can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiTextEmphasis {
    Bold,
    Italic,
}

/// The pieces of a text from its start to its end.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiRichText, GuiTextEmphasis};
/// let text = GuiRichText::plain("Hull note").with_emphasis(0..4, GuiTextEmphasis::Italic, true);
/// assert!(text.runs[0].italic && !text.runs[1].italic);
/// assert_eq!(text.text(), "Hull note");
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiRichText {
    pub runs: Vec<GuiTextRun>,
}

type Letter = (char, bool, bool);

impl GuiRichText {
    /// A text without a style.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_gui::GuiRichText::plain("").runs.is_empty());
    /// ```
    pub fn plain(text: &str) -> Self {
        Self::from_letters(text.chars().map(|letter| (letter, false, false)))
    }

    /// All the letters without their styles.
    ///
    /// # Example
    /// ```
    /// assert_eq!(oblikovati_gui::GuiRichText::plain("A3").text(), "A3");
    /// ```
    pub fn text(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }

    /// The same text with a style added to the letters of `range`, or removed from them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiRichText, GuiTextEmphasis::Bold};
    /// let bold = GuiRichText::plain("note").with_emphasis(0..4, Bold, true);
    /// assert!(bold.has_emphasis(1..3, Bold));
    /// ```
    pub fn with_emphasis(&self, range: Range<usize>, style: GuiTextEmphasis, on: bool) -> Self {
        let letters = self.letters().enumerate().map(|(index, mut letter)| {
            if range.contains(&index) {
                match style {
                    GuiTextEmphasis::Bold => letter.1 = on,
                    GuiTextEmphasis::Italic => letter.2 = on,
                }
            }
            letter
        });
        Self::from_letters(letters)
    }

    /// If all letters of `range` have a style; an empty range has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiRichText, GuiTextEmphasis::Italic};
    /// assert!(!GuiRichText::plain("note").has_emphasis(0..0, Italic));
    /// ```
    pub fn has_emphasis(&self, range: Range<usize>, style: GuiTextEmphasis) -> bool {
        let mut letters = self
            .letters()
            .skip(range.start)
            .take(range.len())
            .peekable();
        letters.peek().is_some()
            && letters.all(|(_, bold, italic)| match style {
                GuiTextEmphasis::Bold => bold,
                GuiTextEmphasis::Italic => italic,
            })
    }

    /// The text after the user changed it to `text`: the letters before and after the changed part
    /// keep their style, and new letters take the style of the letter before them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiRichText, GuiTextEmphasis::Bold};
    /// let hull = GuiRichText::plain("Hull").with_emphasis(0..4, Bold, true);
    /// assert!(hull.changed_to("Hull note").has_emphasis(0..9, Bold));
    /// ```
    pub fn changed_to(&self, text: &str) -> Self {
        let old: Vec<Letter> = self.letters().collect();
        let new: Vec<char> = text.chars().collect();
        let same = |(old, new): &(&Letter, &char)| old.0 == **new;
        let prefix = old.iter().zip(&new).take_while(same).count();
        let ends = old.iter().rev().zip(new.iter().rev());
        let shorter = old.len().min(new.len());
        let suffix = ends.take(shorter - prefix).take_while(same).count();
        let near = prefix.saturating_sub(1);
        let (_, bold, italic) = old.get(near).copied().unwrap_or_default();
        let changed = new[prefix..new.len() - suffix].iter();
        let changed = changed.map(|letter| (*letter, bold, italic));
        let kept = old[..prefix].iter().copied();
        Self::from_letters(
            kept.chain(changed)
                .chain(old[old.len() - suffix..].iter().copied()),
        )
    }

    fn letters(&self) -> impl Iterator<Item = Letter> + '_ {
        let runs = self.runs.iter();
        runs.flat_map(|run| {
            run.text
                .chars()
                .map(|letter| (letter, run.bold, run.italic))
        })
    }

    fn from_letters(letters: impl Iterator<Item = Letter>) -> Self {
        let mut runs: Vec<GuiTextRun> = Vec::new();
        for (letter, bold, italic) in letters {
            match runs.last_mut() {
                Some(last) if (last.bold, last.italic) == (bold, italic) => last.text.push(letter),
                _ => runs.push(GuiTextRun {
                    text: letter.into(),
                    bold,
                    italic,
                }),
            }
        }
        Self { runs }
    }
}

/// The number of letters before a byte of a text; ImGui measures a selection in bytes.
pub(super) fn letters_before(text: &str, byte: usize) -> usize {
    text.char_indices().take_while(|(at, _)| *at < byte).count()
}

/// The text with `inserted` in the place of a range of its letters.
pub(super) fn with_inserted(text: &str, range: Range<usize>, inserted: &str) -> String {
    let before = text.chars().take(range.start);
    let after = text.chars().skip(range.end.max(range.start));
    before.chain(inserted.chars()).chain(after).collect()
}
