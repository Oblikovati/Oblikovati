// SPDX-License-Identifier: GPL-2.0-only
//! Persisted drawing general text notes, rich-text formatting runs, token resolution, and CRUD.
use super::{
    DrawingAnnotationDefinition, DrawingDocument, DrawingError, DrawingLeaderUnitAttributes,
    DrawingTextAlignment, format_scale, validation::require_label,
};
use serde::{Deserialize, Serialize};

/// A styled span within a drawing text note.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingTextStyleRun {
    pub text: String,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underline: bool,
}

impl DrawingTextStyleRun {
    /// Construct an unstyled text run from the given string.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            bold: false,
            italic: false,
            underline: false,
        }
    }

    /// Return whether two runs have identical bold, italic, and underline flags.
    pub fn same_style(&self, other: &Self) -> bool {
        self.bold == other.bold && self.italic == other.italic && self.underline == other.underline
    }
}

/// Persisted drawing general text note placed at a sheet point or inside a two-corner box.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingTextNoteDefinition {
    pub name: String,
    pub position_mm: [f64; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box_corner_mm: Option<[f64; 2]>,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<DrawingTextStyleRun>,
    /// Clockwise rotation in degrees normalized to 0, 90, 180, or 270.
    /// 0 = horizontal left-to-right, 90 = vertical reading downward (90 deg CW).
    #[serde(default)]
    pub rotation_deg: i32,
    #[serde(default = "default_font")]
    pub font_name: String,
    #[serde(default = "default_height")]
    pub text_height_label: String,
    #[serde(default = "default_style")]
    pub style_name: String,
    #[serde(default)]
    pub alignment: DrawingTextAlignment,
    #[serde(default)]
    pub unit_attributes: DrawingLeaderUnitAttributes,
}

/// The height of a new note, 0.120 in.
const DEFAULT_HEIGHT_MM: f64 = 3.048;

fn default_font() -> String {
    "Tahoma".into()
}
fn default_height() -> String {
    "0.120 in".into()
}
fn default_style() -> String {
    "Note Text (ISO)".into()
}

impl DrawingTextNoteDefinition {
    /// Construct a new horizontal text note with default style and unit attributes.
    pub fn new(name: impl Into<String>, position_mm: [f64; 2], text: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            position_mm,
            box_corner_mm: None,
            text: text.into(),
            runs: Vec::new(),
            rotation_deg: 0,
            font_name: default_font(),
            text_height_label: default_height(),
            style_name: default_style(),
            alignment: DrawingTextAlignment::Left,
            unit_attributes: DrawingLeaderUnitAttributes::default(),
        }
    }

    /// Put the note into the box between two corners. The first line is below the upper side.
    pub(crate) fn place_in_box(&mut self, a: [f64; 2], b: [f64; 2]) {
        self.position_mm = [a[0].min(b[0]), a[1].max(b[1]) - self.text_height_mm()];
        self.box_corner_mm = Some([a[0].max(b[0]), a[1].min(b[1])]);
    }

    /// The width of the box of the note; `None` for a note at a point.
    pub(crate) fn box_width_mm(&self) -> Option<f64> {
        let corner = self.box_corner_mm?;
        Some(corner[0] - self.position_mm[0])
    }

    /// Validate note name, content, and sheet coordinates.
    pub fn validate(&self) -> Result<(), DrawingError> {
        require_label("text note name", &self.name)?;
        require_label("text note", &self.text)?;
        if self.position_mm.iter().any(|v| !v.is_finite()) {
            return Err(DrawingError(format!(
                "text note {:?}: expected finite sheet coordinates",
                self.name
            )));
        }
        self.validate_height_and_box()
    }

    fn validate_height_and_box(&self) -> Result<(), DrawingError> {
        if height_mm(&self.text_height_label).is_none() {
            return Err(DrawingError(format!(
                "text note {:?}: expected a height such as \"3.50 mm\", got {:?}",
                self.name, self.text_height_label
            )));
        }
        if self
            .box_corner_mm
            .is_some_and(|c| c.iter().any(|v| !v.is_finite()))
        {
            return Err(DrawingError(format!(
                "text note {:?}: expected finite box corner coordinates",
                self.name
            )));
        }
        Ok(())
    }

    /// Rotate 90 degrees clockwise (0 -> 90 vertical downward -> 180 -> 270 -> 0).
    pub fn rotate_cw(&mut self) {
        self.rotation_deg = (self.rotation_deg + 90).rem_euclid(360);
    }

    /// Rotate 90 degrees counterclockwise (90 -> 0 horizontal -> 270 -> 180 -> 90).
    pub fn rotate_ccw(&mut self) {
        self.rotation_deg = (self.rotation_deg - 90).rem_euclid(360);
    }

    /// Return styled runs covering `self.text`, resolving sheet property tokens for display.
    pub fn resolved_runs(
        &self,
        drawing: &DrawingDocument,
        sheet: usize,
    ) -> Vec<DrawingTextStyleRun> {
        resolved_runs((&self.runs, &self.text), drawing, sheet)
    }

    /// The height of the letters; `validate` refuses a height that is not a length.
    /// Example: a note with the label `"0.5 in"` has letters of 12.7 mm.
    pub fn text_height_mm(&self) -> f64 {
        height_mm(&self.text_height_label).unwrap_or(DEFAULT_HEIGHT_MM)
    }

    /// Return the full resolved display string for the active sheet.
    pub fn resolved_text(&self, drawing: &DrawingDocument, sheet: usize) -> String {
        resolve_sheet_tokens(&self.text, drawing, sheet)
    }
}

impl DrawingDocument {
    /// A text of the active sheet with the values of the sheet in the place of the tokens.
    ///
    /// # Example
    /// ```
    /// let drawing = oblikovati_drawing::DrawingDocument::new();
    /// assert_eq!(drawing.text_as_shown("Sheet <Sheet Number>"), "Sheet 1");
    /// ```
    pub fn text_as_shown(&self, raw: &str) -> String {
        resolve_sheet_tokens(raw, self, self.active_sheet())
    }
}

/// Resolve built-in sheet property tokens such as `<Sheet Number>` against a drawing sheet.
pub fn resolve_sheet_tokens(raw: &str, drawing: &DrawingDocument, sheet: usize) -> String {
    let Some(recipe) = drawing.sheets().get(sheet) else {
        return raw.to_owned();
    };
    let sheet_number = (sheet + 1).to_string();
    let initial_scale = recipe
        .views
        .first()
        .map(|v| format_scale(v.scale))
        .unwrap_or_else(|| "1:1".into());
    let sheet_size = format!("{:?}", recipe.size);
    raw.replace("<Sheet Number>", &sheet_number)
        .replace("<Sheet Name>", &recipe.name)
        .replace("<Sheet Revision>", &recipe.revision)
        .replace("<Sheet Size>", &sheet_size)
        .replace("<Initial View Scale>", &initial_scale)
}

/// Put the styles of `runs` on `text`, which the user changed at one place. The characters before
/// and after that place keep their style, and new characters take the style before them.
/// Example: a bold run `"A"` and a plain run `"BC"` with the text `"ABXC"` give `"A"` and `"BXC"`.
pub fn sync_runs_with_text(runs: &[DrawingTextStyleRun], text: &str) -> Vec<DrawingTextStyleRun> {
    let old: Vec<_> = runs
        .iter()
        .flat_map(|r| r.text.chars().map(move |c| (c, r)))
        .collect();
    let new: Vec<char> = text.chars().collect();
    let (prefix, suffix) = common_affix_lengths(&old, &new);
    let mut styled = Vec::new();
    for (index, &letter) in new.iter().enumerate() {
        let source = run_source_index(index, (prefix, suffix), (old.len(), new.len()));
        push_styled(&mut styled, letter, old.get(source).map(|(_, run)| *run));
    }
    styled
}

fn run_source_index(
    index: usize,
    (prefix, suffix): (usize, usize),
    (old_len, new_len): (usize, usize),
) -> usize {
    let removed = old_len - prefix - suffix;
    match index {
        i if i < prefix => i,
        i if i + suffix >= new_len => i + old_len - new_len,
        // A replaced part takes the style of the text that it replaces.
        _ if removed > 0 => prefix,
        _ => prefix.saturating_sub(1),
    }
}

fn common_affix_lengths(old: &[(char, &DrawingTextStyleRun)], new: &[char]) -> (usize, usize) {
    let shorter = old.len().min(new.len());
    let same = |pair: &(&(char, &DrawingTextStyleRun), &char)| pair.0.0 == *pair.1;
    let prefix = old.iter().zip(new).take_while(same).count();
    let suffix = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(shorter - prefix)
        .take_while(same)
        .count();
    (prefix, suffix)
}

fn push_styled(
    runs: &mut Vec<DrawingTextStyleRun>,
    letter: char,
    style: Option<&DrawingTextStyleRun>,
) {
    let mut next = DrawingTextStyleRun {
        text: String::new(),
        ..style.cloned().unwrap_or_default()
    };
    match runs.last_mut().filter(|last| last.same_style(&next)) {
        Some(last) => last.text.push(letter),
        None => {
            next.text.push(letter);
            runs.push(next);
        }
    }
}

/// The runs of a text of the sheet with the values of its sheet properties.
pub(super) fn resolved_runs(
    (runs, text): (&[DrawingTextStyleRun], &str),
    drawing: &DrawingDocument,
    sheet: usize,
) -> Vec<DrawingTextStyleRun> {
    let mut resolved = match runs {
        [] => vec![DrawingTextStyleRun::plain(text)],
        runs => sync_runs_with_text(runs, text),
    };
    for run in &mut resolved {
        run.text = resolve_sheet_tokens(&run.text, drawing, sheet);
    }
    resolved
}

/// Read a height such as `0.120 in` or `3.50 mm` in millimetres.
pub(crate) fn height_mm(label: &str) -> Option<f64> {
    let (number, unit) = label.trim().split_once(' ')?;
    let per_unit = match unit.trim() {
        "in" => 25.4,
        "mm" => 1.0,
        _ => return None,
    };
    let height = number.parse::<f64>().ok()? * per_unit;
    (height.is_finite() && height > 0.0).then_some(height)
}

impl DrawingDocument {
    /// List all general text notes placed on the given sheet.
    pub fn text_notes_on_sheet(&self, sheet: usize) -> Vec<&DrawingTextNoteDefinition> {
        let Some(sheet_recipe) = self.sheets().get(sheet) else {
            return Vec::new();
        };
        sheet_recipe
            .annotations
            .iter()
            .filter_map(|ann| match ann {
                DrawingAnnotationDefinition::TextNote(note) => Some(note.as_ref()),
                _ => None,
            })
            .collect()
    }

    /// Generate the next unique text note annotation name on the given sheet.
    pub fn next_text_note_name(&self, sheet: usize) -> String {
        let existing: Vec<&str> = self
            .sheets()
            .get(sheet)
            .map(|s| s.annotations.iter().map(|a| a.name()).collect())
            .unwrap_or_default();
        let mut n = 1usize;
        loop {
            let candidate = format!("TEXT:{n}");
            if !existing.contains(&candidate.as_str()) {
                return candidate;
            }
            n += 1;
        }
    }

    /// Add a new general text note to the specified sheet.
    pub fn add_text_note(
        &mut self,
        sheet: usize,
        mut note: DrawingTextNoteDefinition,
    ) -> Result<String, DrawingError> {
        if note.name.trim().is_empty() {
            note.name = self.next_text_note_name(sheet);
        }
        note.validate()?;
        let name = note.name.clone();
        self.add_annotation_definition(
            sheet,
            DrawingAnnotationDefinition::TextNote(Box::new(note)),
        )?;
        Ok(name)
    }

    /// Update an existing general text note in place by name.
    pub fn update_text_note(
        &mut self,
        sheet: usize,
        note: DrawingTextNoteDefinition,
    ) -> Result<(), DrawingError> {
        note.validate()?;
        let target = note.name.clone();
        let sheet_recipe = self.sheet_mut(sheet)?;
        let slot = sheet_recipe
            .annotations
            .iter_mut()
            .find(|a| matches!(a, DrawingAnnotationDefinition::TextNote(e) if e.name == target))
            .ok_or_else(|| {
                DrawingError(format!(
                    "text note {target:?}: expected existing text note annotation"
                ))
            })?;
        *slot = DrawingAnnotationDefinition::TextNote(Box::new(note));
        Ok(())
    }

    /// Delete a general text note by name from the specified sheet.
    pub fn delete_text_note(&mut self, sheet: usize, name: &str) -> Result<bool, DrawingError> {
        let sheet_recipe = self.sheet_mut(sheet)?;
        let before = sheet_recipe.annotations.len();
        sheet_recipe.annotations.retain(|ann| {
            !matches!(ann, DrawingAnnotationDefinition::TextNote(existing) if existing.name == name)
        });
        Ok(sheet_recipe.annotations.len() < before)
    }
}

#[cfg(test)]
#[path = "text_note_tests.rs"]
mod tests;
