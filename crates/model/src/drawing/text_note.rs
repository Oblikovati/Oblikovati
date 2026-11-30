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
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            bold: false,
            italic: false,
            underline: false,
        }
    }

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
        if let Some(corner) = self.box_corner_mm
            && corner.iter().any(|v| !v.is_finite())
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
        let base = if self.runs.is_empty() {
            vec![DrawingTextStyleRun::plain(self.text.clone())]
        } else {
            sync_runs_with_text(&self.runs, &self.text)
        };
        base.into_iter()
            .map(|mut run| {
                run.text = resolve_sheet_tokens(&run.text, drawing, sheet);
                run
            })
            .collect()
    }

    /// Return the full resolved display string for the active sheet.
    pub fn resolved_text(&self, drawing: &DrawingDocument, sheet: usize) -> String {
        resolve_sheet_tokens(&self.text, drawing, sheet)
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

/// Synchronize existing style runs when plain text is edited, preserving prefix formatting.
pub fn sync_runs_with_text(
    runs: &[DrawingTextStyleRun],
    new_text: &str,
) -> Vec<DrawingTextStyleRun> {
    if new_text.is_empty() {
        return Vec::new();
    }
    let old_text: String = runs.iter().map(|r| r.text.as_str()).collect();
    if old_text == new_text && !runs.is_empty() {
        return runs.to_vec();
    }
    if runs.is_empty() {
        return vec![DrawingTextStyleRun::plain(new_text)];
    }
    // Preserve per-character styles across the common prefix; inherit plain for appended text.
    let old_chars: Vec<(char, bool, bool, bool)> = runs
        .iter()
        .flat_map(|r| {
            r.text
                .chars()
                .map(move |c| (c, r.bold, r.italic, r.underline))
        })
        .collect();
    let new_chars: Vec<char> = new_text.chars().collect();
    let mut prefix = 0usize;
    while prefix < old_chars.len()
        && prefix < new_chars.len()
        && old_chars[prefix].0 == new_chars[prefix]
    {
        prefix += 1;
    }
    let mut out: Vec<DrawingTextStyleRun> = Vec::new();
    for (idx, &ch) in new_chars.iter().enumerate() {
        let (bold, italic, underline) = if idx < prefix {
            (old_chars[idx].1, old_chars[idx].2, old_chars[idx].3)
        } else {
            (false, false, false)
        };
        push_styled_char(&mut out, ch, bold, italic, underline);
    }
    out
}

/// Toggle bold, italic, or underline across a character index range `[start_char, end_char)`.
pub fn apply_style_to_char_range(
    text: &str,
    runs: &[DrawingTextStyleRun],
    start_char: usize,
    end_char: usize,
    toggle_bold: bool,
    toggle_italic: bool,
    toggle_underline: bool,
) -> Vec<DrawingTextStyleRun> {
    let synced = sync_runs_with_text(runs, text);
    let mut chars: Vec<(char, bool, bool, bool)> = synced
        .iter()
        .flat_map(|r| {
            r.text
                .chars()
                .map(move |c| (c, r.bold, r.italic, r.underline))
        })
        .collect();
    let total = chars.len();
    let lo = start_char.min(end_char).min(total);
    let hi = start_char.max(end_char).min(total);
    if lo == hi {
        return synced;
    }
    let set_bold = toggle_bold && !chars[lo..hi].iter().all(|c| c.1);
    let set_italic = toggle_italic && !chars[lo..hi].iter().all(|c| c.2);
    let set_underline = toggle_underline && !chars[lo..hi].iter().all(|c| c.3);
    for item in &mut chars[lo..hi] {
        if toggle_bold {
            item.1 = set_bold;
        }
        if toggle_italic {
            item.2 = set_italic;
        }
        if toggle_underline {
            item.3 = set_underline;
        }
    }
    let mut out = Vec::new();
    for (ch, b, i, u) in chars {
        push_styled_char(&mut out, ch, b, i, u);
    }
    out
}

fn push_styled_char(
    out: &mut Vec<DrawingTextStyleRun>,
    ch: char,
    bold: bool,
    italic: bool,
    underline: bool,
) {
    if let Some(last) = out.last_mut()
        && last.bold == bold
        && last.italic == italic
        && last.underline == underline
    {
        last.text.push(ch);
    } else {
        out.push(DrawingTextStyleRun {
            text: ch.to_string(),
            bold,
            italic,
            underline,
        });
    }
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
            .find(|ann| {
                matches!(ann, DrawingAnnotationDefinition::TextNote(existing) if existing.name == target)
            })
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
mod tests {
    use super::*;
    use crate::drawing::DrawingSheetRecipe;

    #[test]
    fn text_note_crud_rotation_tokens_and_partial_formatting() {
        let mut doc = DrawingDocument::new();
        doc.add_sheet(DrawingSheetRecipe::a3_landscape("Sheet:2"))
            .expect("add second sheet");
        let sheet = doc.active_sheet();
        assert_eq!(sheet, 1);

        let mut note = DrawingTextNoteDefinition::new("", [120.0, 140.0], "<Sheet Number>");
        assert_eq!(note.resolved_text(&doc, sheet), "2");

        note.text = "Hull inspection note - revised".into();
        note.runs = apply_style_to_char_range(&note.text, &[], 0, 4, false, true, false);
        assert_eq!(note.runs.len(), 2);
        assert_eq!(note.runs[0].text, "Hull");
        assert!(note.runs[0].italic);
        assert!(!note.runs[1].italic);

        note.rotate_cw();
        assert_eq!(note.rotation_deg, 90);
        note.rotate_ccw();
        assert_eq!(note.rotation_deg, 0);

        let name = doc.add_text_note(sheet, note).expect("add text note");
        assert_eq!(name, "TEXT:1");
        assert_eq!(doc.text_notes_on_sheet(sheet).len(), 1);
        assert!(doc.delete_text_note(sheet, &name).expect("delete"));
        assert!(doc.text_notes_on_sheet(sheet).is_empty());
    }
}
