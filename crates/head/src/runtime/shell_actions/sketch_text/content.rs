// SPDX-License-Identifier: GPL-2.0-only
//! A text of a sketch as the window edits it, and as the API stores it (#4429).

use oblikovati_api::types::{
    Color, OVERRIDE_COLOR_SOURCE, SKETCH_TEXT_FIELD_FILE_NAME, SKETCH_TEXT_FIELD_MODEL_PARAMETER,
    SKETCH_TEXT_FIELD_PLACEHOLDER, SketchTextField, SketchTextFraction, SketchTextLineSpacing,
    SketchTextRun, SketchTextStyle, TEXT_ALIGN_BASELINE, TEXT_ALIGN_CENTER, TEXT_ALIGN_LEFT,
    TEXT_ALIGN_LOWER, TEXT_ALIGN_MIDDLE, TEXT_ALIGN_RIGHT, TEXT_ALIGN_UPPER,
    TEXT_LINE_SPACING_DOUBLE, TEXT_LINE_SPACING_EXACTLY, TEXT_LINE_SPACING_MULTIPLE,
    TEXT_LINE_SPACING_ONE_AND_HALF, TEXT_LINE_SPACING_SINGLE, TextHorizontalAlign,
    TextLineSpacingMode, TextVerticalAlign,
};
use oblikovati_gui::{GuiTextField, GuiTextRun};
use serde::{Deserialize, Serialize};

pub(super) const HORIZONTAL: [(&str, TextHorizontalAlign); 3] = [
    ("Left", TEXT_ALIGN_LEFT),
    ("Center", TEXT_ALIGN_CENTER),
    ("Right", TEXT_ALIGN_RIGHT),
];
pub(super) const VERTICAL: [(&str, TextVerticalAlign); 4] = [
    ("Upper", TEXT_ALIGN_UPPER),
    ("Middle", TEXT_ALIGN_MIDDLE),
    ("Baseline", TEXT_ALIGN_BASELINE),
    ("Lower", TEXT_ALIGN_LOWER),
];
pub(super) const SPACINGS: [(&str, TextLineSpacingMode); 5] = [
    ("Single", TEXT_LINE_SPACING_SINGLE),
    ("Double", TEXT_LINE_SPACING_DOUBLE),
    ("1.5 Lines", TEXT_LINE_SPACING_ONE_AND_HALF),
    ("Multiple", TEXT_LINE_SPACING_MULTIPLE),
    ("Exactly", TEXT_LINE_SPACING_EXACTLY),
];
const NEW_FONT: &str = "Tahoma";
/// The height of the letters of a new text, 3.05 mm, in centimeters.
const NEW_SIZE_CM: f64 = 0.305;
/// The digits of a field that stores no number of digits.
const STANDARD_DIGITS: u8 = 3;
const FILE_NAME_SOURCE: &str = "file name";

/// The letters and the format of a text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct TextContent {
    pub runs: Vec<GuiTextRun>,
    pub font: String,
    pub size_cm: f64,
    /// The turn of the text in radians.
    pub turn: f64,
    pub horizontal: TextHorizontalAlign,
    pub vertical: TextVerticalAlign,
    pub spacing: SketchTextLineSpacing,
}

impl Default for TextContent {
    fn default() -> Self {
        Self {
            runs: Vec::new(),
            font: NEW_FONT.into(),
            size_cm: NEW_SIZE_CM,
            turn: 0.0,
            horizontal: TEXT_ALIGN_LEFT,
            vertical: TEXT_ALIGN_BASELINE,
            spacing: single_spacing(),
        }
    }
}

fn single_spacing() -> SketchTextLineSpacing {
    SketchTextLineSpacing {
        mode: TEXT_LINE_SPACING_SINGLE,
        value: 0.0,
    }
}

/// The letters of a text in the form that the API has.
pub(super) struct WireLetters {
    pub text: String,
    pub runs: Vec<SketchTextRun>,
    pub fractions: Vec<SketchTextFraction>,
    pub fields: Vec<SketchTextField>,
}

impl TextContent {
    /// Read a stored text. `value_of` gives the letters that a live value shows.
    pub(super) fn read(
        style: &SketchTextStyle,
        value_of: impl Fn(&SketchTextField) -> String,
    ) -> Self {
        let spacing = style.line_spacing.as_deref();
        let own_font = Some(style.family.as_str()).filter(|font| !font.is_empty());
        Self {
            runs: read_runs(style, value_of),
            font: own_font.unwrap_or(NEW_FONT).to_owned(),
            size_cm: style.height,
            turn: style.rotation,
            horizontal: known_or_first(&HORIZONTAL, 0, &style.h_align),
            vertical: known_or_first(&VERTICAL, 2, &style.v_align),
            spacing: spacing.cloned().unwrap_or_else(single_spacing),
        }
    }

    pub(super) fn is_blank(&self) -> bool {
        self.runs.iter().all(|run| run.text.trim().is_empty())
    }

    /// The same text; only the numbers that the window gave to its live values can be different.
    pub(super) fn is_same_as(&self, other: &Self) -> bool {
        let numbered = |content: &Self| {
            let mut content = content.clone();
            let fields = content.runs.iter_mut().filter_map(|run| run.field.as_mut());
            (0..).zip(fields).for_each(|(nth, field)| field.nth = nth);
            content
        };
        numbered(self) == numbered(other)
    }

    pub(super) fn letters(&self) -> WireLetters {
        let mut letters = WireLetters {
            text: String::new(),
            runs: Vec::new(),
            fractions: Vec::new(),
            fields: Vec::new(),
        };
        let mut at = 0;
        for run in &self.runs {
            at = letters.push(run, at);
        }
        letters
    }
}

/// An empty name in a stored style is the default of the API.
fn known_or_first<T: Clone + PartialEq>(rows: &[(&str, T)], default: usize, value: &T) -> T {
    let known = rows.iter().find(|(_, known)| known == value);
    known.unwrap_or(&rows[default]).1.clone()
}

impl WireLetters {
    /// Add a piece that starts at letter `start`; returns the letter after it.
    fn push(&mut self, run: &GuiTextRun, start: u32) -> u32 {
        let field = run.field.as_ref().and_then(|it| stored_field(it, start));
        let end = match field {
            Some(field) => {
                self.text.push_str(SKETCH_TEXT_FIELD_PLACEHOLDER);
                self.fields.push(field);
                start + 1
            }
            None => {
                self.text.push_str(&run.text);
                start + run.text.chars().count() as u32
            }
        };
        self.runs.extend(stored_look(run, start, end));
        if run.stacked {
            self.push_fraction(start, end);
        }
        end
    }

    /// The pieces of one fraction can have different looks.
    fn push_fraction(&mut self, start: u32, end: u32) {
        match self.fractions.last_mut() {
            Some(last) if last.end == start => last.end = end,
            _ => self.fractions.push(SketchTextFraction { start, end }),
        }
    }
}

/// `None` for letters with the look of the text.
fn stored_look(run: &GuiTextRun, start: u32, end: u32) -> Option<SketchTextRun> {
    let look = SketchTextRun {
        start,
        end,
        bold: run.bold,
        italic: run.italic,
        underline: run.underline,
        strike_through: run.strike_through,
        width_percent: run.width_percent.map(Box::new),
        color: run.color.map(|color| Box::new(stored_color(color))),
    };
    let plain = SketchTextRun {
        start,
        end,
        ..Default::default()
    };
    (look != plain && end > start).then_some(look)
}

fn stored_color([r, g, b]: [u8; 3]) -> Color {
    Color {
        r,
        g,
        b,
        opacity: 1.0,
        source: OVERRIDE_COLOR_SOURCE,
    }
}

/// The text by which the window keeps the source of a live value.
pub(super) fn parameter_source(name: &str, digits: u8) -> String {
    format!("{digits} {name}")
}

pub(super) fn file_name_source() -> String {
    FILE_NAME_SOURCE.into()
}

fn stored_field(field: &GuiTextField, at: u32) -> Option<SketchTextField> {
    if field.source == FILE_NAME_SOURCE {
        return Some(SketchTextField {
            at,
            kind: SKETCH_TEXT_FIELD_FILE_NAME,
            ..Default::default()
        });
    }
    let (digits, name) = field.source.split_once(' ')?;
    Some(SketchTextField {
        at,
        kind: SKETCH_TEXT_FIELD_MODEL_PARAMETER,
        parameter: name.to_owned(),
        precision: Some(Box::new(digits.parse().ok()?)),
    })
}

pub(super) fn digits_of(field: &SketchTextField) -> u8 {
    let digits = field.precision.as_deref().copied();
    digits.unwrap_or(STANDARD_DIGITS)
}

fn source_of(field: &SketchTextField) -> String {
    match field.kind == SKETCH_TEXT_FIELD_FILE_NAME {
        true => file_name_source(),
        false => parameter_source(&field.parameter, digits_of(field)),
    }
}

fn read_runs(
    style: &SketchTextStyle,
    value_of: impl Fn(&SketchTextField) -> String,
) -> Vec<GuiTextRun> {
    let mut runs: Vec<GuiTextRun> = Vec::new();
    let mut fields = 0;
    for (at, letter) in (0..).zip(style.content.chars()) {
        let mut look = look_at(style, at);
        let mut stored = style.linked_fields.iter().flatten();
        let mut text = letter.to_string();
        if let Some(field) = stored.find(|field| field.at == at) {
            text = value_of(field);
            let (source, nth) = (source_of(field), fields);
            look.field = Some(GuiTextField { source, nth });
            fields += 1;
        }
        add_letters(&mut runs, look, &text);
    }
    runs
}

fn add_letters(runs: &mut Vec<GuiTextRun>, look: GuiTextRun, text: &str) {
    let same = runs.last_mut().filter(|last| {
        let text = last.text.clone();
        **last
            == GuiTextRun {
                text,
                ..look.clone()
            }
    });
    match same {
        Some(last) => last.text.push_str(text),
        None => runs.push(GuiTextRun {
            text: text.to_owned(),
            ..look
        }),
    }
}

/// The look of the letter `at`, without its text.
fn look_at(style: &SketchTextStyle, at: u32) -> GuiTextRun {
    let mut fractions = style.stacked_fractions.iter().flatten();
    let stacked = fractions.any(|it| (it.start..it.end).contains(&at));
    let mut runs = style.formatting_runs.iter().flatten();
    let run = runs.find(|run| (run.start..run.end).contains(&at));
    let run = run.cloned().unwrap_or_default();
    GuiTextRun {
        bold: run.bold,
        italic: run.italic,
        underline: run.underline,
        strike_through: run.strike_through,
        stacked,
        color: run
            .color
            .as_deref()
            .map(|color| [color.r, color.g, color.b]),
        width_percent: run.width_percent.as_deref().copied(),
        ..Default::default()
    }
}

#[cfg(test)]
#[path = "content_tests.rs"]
mod tests;
