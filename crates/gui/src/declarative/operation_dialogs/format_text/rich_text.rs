// SPDX-License-Identifier: GPL-2.0-only
//! A text with pieces of different looks, as the Format Text window edits it (#4434, #4429).

use serde::{Deserialize, Serialize};
use std::ops::Range;

/// A live value in a text of a sketch, for example the value of a parameter.
///
/// # Example
/// ```
/// let field = oblikovati_gui::GuiTextField { source: "d0".into(), nth: 1 };
/// assert_ne!(field, oblikovati_gui::GuiTextField { nth: 2, ..field.clone() });
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuiTextField {
    /// The host writes and reads this text; the window only keeps it with the letters.
    pub source: String,
    /// Two fields side by side can have one source, thus each field of a text has its own number.
    pub nth: u32,
}

/// A piece of a text with one look.
///
/// # Example
/// ```
/// let run: oblikovati_gui::GuiTextRun = serde_json::from_str(r#"{"text":"Hull"}"#).unwrap();
/// assert!(!run.bold && !run.italic && run.width_percent.is_none());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GuiTextRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub underline: bool,
    #[serde(skip_serializing_if = "is_off")]
    pub strike_through: bool,
    /// The numerator is above the denominator; the text has a slash between them.
    #[serde(skip_serializing_if = "is_off")]
    pub stacked: bool,
    /// `None` is the color of a new text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 3]>,
    /// `None` is the width of the font, which is 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width_percent: Option<f64>,
    /// The letters show this live value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<GuiTextField>,
}

fn is_off(on: &bool) -> bool {
    !on
}

impl GuiTextRun {
    /// The look of the piece without its letters.
    pub(super) fn look(&self) -> Self {
        Self {
            text: String::new(),
            field: self.field.clone(),
            ..*self
        }
    }

    /// A letter that the user types beside this piece is not a part of its value or fraction.
    pub(super) fn look_of_new_letters(&self) -> Self {
        Self {
            field: None,
            stacked: false,
            ..self.look()
        }
    }
}

/// A style that a piece of a text can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiTextEmphasis {
    Bold,
    Italic,
    Underline,
    StrikeThrough,
    /// A fraction with its numerator above its denominator.
    Stacked,
}

impl GuiTextEmphasis {
    pub(super) fn is_on(self, run: &GuiTextRun) -> bool {
        match self {
            Self::Bold => run.bold,
            Self::Italic => run.italic,
            Self::Underline => run.underline,
            Self::StrikeThrough => run.strike_through,
            Self::Stacked => run.stacked,
        }
    }

    pub(super) fn set(self, run: &mut GuiTextRun, on: bool) {
        let style = match self {
            Self::Bold => &mut run.bold,
            Self::Italic => &mut run.italic,
            Self::Underline => &mut run.underline,
            Self::StrikeThrough => &mut run.strike_through,
            Self::Stacked => &mut run.stacked,
        };
        *style = on;
    }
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiRichText {
    pub runs: Vec<GuiTextRun>,
}

/// One letter and its look, which is a run without letters.
pub(super) type Letter = (char, GuiTextRun);

impl GuiRichText {
    /// A text without a style.
    ///
    /// # Example
    /// ```
    /// assert!(oblikovati_gui::GuiRichText::plain("").runs.is_empty());
    /// ```
    pub fn plain(text: &str) -> Self {
        Self::from_letters(text.chars().map(|letter| (letter, GuiTextRun::default())))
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
        self.with_look(range, |look| style.set(look, on))
    }

    /// Change the look of the letters of `range`. A live value has one look, thus a range that
    /// starts in it changes all of it.
    pub(super) fn with_look(&self, range: Range<usize>, change: impl Fn(&mut GuiTextRun)) -> Self {
        let mut letters: Vec<Letter> = self.letters().collect();
        let touched = letters.get(range.clone()).unwrap_or_default().iter();
        let fields: Vec<_> = touched.filter_map(|(_, look)| look.field.clone()).collect();
        for (index, (_, look)) in letters.iter_mut().enumerate() {
            let is_touched = look.field.as_ref().is_some_and(|it| fields.contains(it));
            if range.contains(&index) || is_touched {
                change(look);
            }
        }
        Self::from_letters(letters.into_iter())
    }

    /// If all letters of `range` have a style; an empty range has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiRichText, GuiTextEmphasis::Italic};
    /// assert!(!GuiRichText::plain("note").has_emphasis(0..0, Italic));
    /// ```
    pub fn has_emphasis(&self, range: Range<usize>, style: GuiTextEmphasis) -> bool {
        let letters = self.letters().skip(range.start).take(range.len());
        let mut letters = letters.peekable();
        letters.peek().is_some() && letters.all(|(_, look)| style.is_on(&look))
    }

    /// The text after the user changed it to `text`: the letters before and after the changed part
    /// keep their look, and new letters take the style of the letter before them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::{GuiRichText, GuiTextEmphasis::Bold};
    /// let hull = GuiRichText::plain("Hull").with_emphasis(0..4, Bold, true);
    /// assert!(hull.changed_to("Hull note").has_emphasis(0..9, Bold));
    /// ```
    pub fn changed_to(&self, text: &str) -> Self {
        self.changed_with(text, None)
    }

    /// As [`Self::changed_to`], but new letters take the look `pen` when there is one.
    pub(super) fn changed_with(&self, text: &str, pen: Option<&GuiTextRun>) -> Self {
        let old: Vec<Letter> = self.letters().collect();
        let new: Vec<char> = text.chars().collect();
        let (prefix, suffix) = same_ends(&old, &new);
        let look = pen.map_or_else(|| self.look_for_new_letters(prefix), GuiTextRun::look);
        let changed = new[prefix..new.len() - suffix].iter();
        let changed = changed.map(|letter| (*letter, look.clone()));
        let end = old[old.len() - suffix..].iter().cloned();
        let kept = old[..prefix].iter().cloned();
        self.settled(kept.chain(changed).chain(end).collect())
    }

    /// The text with `inserted` in the place of the letters of `range`.
    pub(super) fn with_piece(&self, range: Range<usize>, inserted: &GuiTextRun) -> Self {
        let mut letters: Vec<Letter> = self.letters().collect();
        let end = range.end.min(letters.len());
        let piece = inserted.text.chars();
        letters.splice(
            range.start.min(end)..end,
            piece.map(|it| (it, inserted.look())),
        );
        self.settled(letters)
    }

    /// The style of a letter that comes in at `at`: the one of the letter before it.
    pub(super) fn look_for_new_letters(&self, at: usize) -> GuiTextRun {
        let near = self.letters().nth(at.saturating_sub(1));
        near.map_or_else(GuiTextRun::default, |(_, look)| look.look_of_new_letters())
    }

    /// Join the letters after a change. A live value that lost a letter is only text, and a stack
    /// without its two parts is not a fraction.
    fn settled(&self, mut letters: Vec<Letter>) -> Self {
        for group in letters.chunk_by_mut(|a, b| a.1.field == b.1.field) {
            let is_whole = group[0].1.field.is_none() || self.has_field_as(group);
            group
                .iter_mut()
                .filter(|_| !is_whole)
                .for_each(|it| it.1.field = None);
        }
        for group in letters.chunk_by_mut(|a, b| a.1.stacked == b.1.stacked) {
            let is_whole = is_fraction(&word(group));
            group.iter_mut().for_each(|it| it.1.stacked &= is_whole);
        }
        Self::from_letters(letters.into_iter())
    }

    fn has_field_as(&self, group: &[Letter]) -> bool {
        let field = &group[0].1.field;
        let same = self.runs.iter().filter(|run| run.field == *field);
        let shown: String = same.map(|run| run.text.as_str()).collect();
        // A field that the text did not have is new, thus it is whole.
        shown.is_empty() || shown == word(group)
    }

    pub(super) fn letters(&self) -> impl Iterator<Item = Letter> + '_ {
        let runs = self.runs.iter();
        runs.flat_map(|run| run.text.chars().map(|letter| (letter, run.look())))
    }

    pub(super) fn from_letters(letters: impl Iterator<Item = Letter>) -> Self {
        let mut runs: Vec<GuiTextRun> = Vec::new();
        for (letter, mut look) in letters {
            match runs.last_mut() {
                Some(last) if last.look() == look => last.text.push(letter),
                _ => {
                    look.text.push(letter);
                    runs.push(look);
                }
            }
        }
        Self { runs }
    }
}

/// The number of letters at the start and at the end that a change did not touch.
fn same_ends(old: &[Letter], new: &[char]) -> (usize, usize) {
    let same = |(old, new): &(&Letter, &char)| old.0 == **new;
    let prefix = old.iter().zip(new).take_while(same).count();
    let ends = old.iter().rev().zip(new.iter().rev());
    let shorter = old.len().min(new.len());
    (prefix, ends.take(shorter - prefix).take_while(same).count())
}

pub(super) fn word(letters: &[Letter]) -> String {
    letters.iter().map(|(letter, _)| *letter).collect()
}

/// A slash with something on each side can be a stack.
pub(super) fn is_fraction(text: &str) -> bool {
    let parts = text.split_once('/');
    parts.is_some_and(|(above, below)| !above.trim().is_empty() && !below.trim().is_empty())
}

/// The number of letters before a byte of a text; ImGui measures a selection in bytes.
pub(super) fn letters_before(text: &str, byte: usize) -> usize {
    text.char_indices().take_while(|(at, _)| *at < byte).count()
}
