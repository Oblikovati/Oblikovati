// SPDX-License-Identifier: GPL-2.0-only
//! Drawing leader text and rich text note view-model DTOs (#4308).

use super::{GuiDrawingArrowheadStyle, GuiDrawingDocument, GuiDrawingTextAlignment, format_scale};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDrawingLeaderUnitAttributes {
    pub use_standards_notation: bool,
    pub primary_linear_units: String,
    pub primary_decimal_marker: String,
    pub primary_unit_string: bool,
    pub primary_leading_zeros: bool,
    pub primary_trailing_zeros: bool,
    pub alternate_units_enabled: bool,
    pub alternate_linear_units: String,
    pub alternate_decimal_marker: String,
    pub alternate_unit_string: bool,
    pub alternate_leading_zeros: bool,
    pub alternate_trailing_zeros: bool,
    pub alternate_display_style: String,
    pub alternate_precision: u8,
}

impl Default for GuiDrawingLeaderUnitAttributes {
    fn default() -> Self {
        Self {
            use_standards_notation: true,
            primary_linear_units: "mm".into(),
            primary_decimal_marker: "Period".into(),
            primary_unit_string: false,
            primary_leading_zeros: true,
            primary_trailing_zeros: false,
            alternate_units_enabled: false,
            alternate_linear_units: "in".into(),
            alternate_decimal_marker: "Period".into(),
            alternate_unit_string: false,
            alternate_leading_zeros: true,
            alternate_trailing_zeros: false,
            alternate_display_style: "[Primary]".into(),
            alternate_precision: 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingLeaderTextDefinition {
    pub name: String,
    pub view_name: Option<String>,
    pub points_mm: Vec<[f64; 2]>,
    pub text: String,
    pub arrowhead_style: GuiDrawingArrowheadStyle,
    pub attached_to_leader: bool,
    pub unit_attributes: GuiDrawingLeaderUnitAttributes,
}

impl GuiDrawingLeaderTextDefinition {
    pub fn new(
        name: impl Into<String>,
        view_name: Option<String>,
        points_mm: Vec<[f64; 2]>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            view_name,
            points_mm,
            text: text.into(),
            arrowhead_style: GuiDrawingArrowheadStyle::ByStyle,
            attached_to_leader: true,
            unit_attributes: GuiDrawingLeaderUnitAttributes::default(),
        }
    }

    pub fn text_anchor_mm(&self) -> [f64; 2] {
        self.points_mm.last().copied().unwrap_or([0.0, 0.0])
    }

    pub fn arrow_tip_mm(&self) -> [f64; 2] {
        self.points_mm.first().copied().unwrap_or([0.0, 0.0])
    }

    pub fn segment_count(&self) -> usize {
        self.points_mm.len().saturating_sub(1)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDrawingTextStyleRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl GuiDrawingTextStyleRun {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingTextNoteDefinition {
    pub name: String,
    pub position_mm: [f64; 2],
    pub box_corner_mm: Option<[f64; 2]>,
    pub text: String,
    pub runs: Vec<GuiDrawingTextStyleRun>,
    pub rotation_deg: i32,
    pub font_name: String,
    pub text_height_label: String,
    pub style_name: String,
    pub alignment: GuiDrawingTextAlignment,
    pub unit_attributes: GuiDrawingLeaderUnitAttributes,
}

impl GuiDrawingTextNoteDefinition {
    pub fn new(name: impl Into<String>, position_mm: [f64; 2], text: impl Into<String>) -> Self {
        let text = text.into();
        let runs = if text.is_empty() {
            Vec::new()
        } else {
            vec![GuiDrawingTextStyleRun::plain(text.clone())]
        };
        Self {
            name: name.into(),
            position_mm,
            box_corner_mm: None,
            text,
            runs,
            rotation_deg: 0,
            font_name: "Tahoma".into(),
            text_height_label: "3.50 mm".into(),
            style_name: "Note Text (ISO)".into(),
            alignment: GuiDrawingTextAlignment::Left,
            unit_attributes: GuiDrawingLeaderUnitAttributes::default(),
        }
    }

    pub fn rotate_cw(&mut self) {
        self.rotation_deg = (self.rotation_deg + 90).rem_euclid(360);
    }

    pub fn rotate_ccw(&mut self) {
        self.rotation_deg = (self.rotation_deg - 90).rem_euclid(360);
    }

    pub fn resolved_runs(
        &self,
        drawing: &GuiDrawingDocument,
        sheet: usize,
    ) -> Vec<GuiDrawingTextStyleRun> {
        let base = if self.runs.is_empty() {
            vec![GuiDrawingTextStyleRun::plain(self.text.clone())]
        } else {
            sync_runs_with_text(&self.runs, &self.text)
        };
        base.into_iter()
            .map(|mut r| {
                r.text = resolve_sheet_tokens(&r.text, drawing, sheet);
                r
            })
            .collect()
    }

    pub fn resolved_text(&self, drawing: &GuiDrawingDocument, sheet: usize) -> String {
        resolve_sheet_tokens(&self.text, drawing, sheet)
    }
}

pub fn resolve_sheet_tokens(raw: &str, drawing: &GuiDrawingDocument, sheet: usize) -> String {
    let Some(recipe) = drawing.sheets().get(sheet) else {
        return raw.to_owned();
    };
    let num = (sheet + 1).to_string();
    let scale = recipe
        .views
        .first()
        .map(|v| format_scale(v.scale))
        .unwrap_or_else(|| "1:1".into());
    let size = format!("{:?}", recipe.size);
    raw.replace("<Sheet Number>", &num)
        .replace("<Sheet Name>", &recipe.name)
        .replace("<Sheet Revision>", &recipe.revision)
        .replace("<Sheet Size>", &size)
        .replace("<Initial View Scale>", &scale)
}

pub fn sync_runs_with_text(
    runs: &[GuiDrawingTextStyleRun],
    new_text: &str,
) -> Vec<GuiDrawingTextStyleRun> {
    if new_text.is_empty() {
        return Vec::new();
    }
    if !runs.is_empty() && runs.iter().map(|r| r.text.as_str()).collect::<String>() == new_text {
        return runs.to_vec();
    }
    if runs.is_empty() {
        return vec![GuiDrawingTextStyleRun::plain(new_text)];
    }
    let old = flatten_runs(runs);
    let chars: Vec<char> = new_text.chars().collect();
    let prefix = old
        .iter()
        .zip(&chars)
        .take_while(|(a, b)| a.0 == **b)
        .count();
    let styled: Vec<_> = chars
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            if i < prefix {
                (c, old[i].1, old[i].2, old[i].3)
            } else {
                (c, false, false, false)
            }
        })
        .collect();
    coalesce_runs(styled)
}

pub fn apply_style_to_char_range(
    text: &str,
    runs: &[GuiDrawingTextStyleRun],
    start_char: usize,
    end_char: usize,
    toggle_bold: bool,
    toggle_italic: bool,
    toggle_underline: bool,
) -> Vec<GuiDrawingTextStyleRun> {
    let synced = sync_runs_with_text(runs, text);
    let mut styled = flatten_runs(&synced);
    let len = styled.len();
    let (lo, hi) = (
        start_char.min(end_char).min(len),
        start_char.max(end_char).min(len),
    );
    if lo == hi {
        return synced;
    }
    let b_on = toggle_bold && !styled[lo..hi].iter().all(|c| c.1);
    let i_on = toggle_italic && !styled[lo..hi].iter().all(|c| c.2);
    let u_on = toggle_underline && !styled[lo..hi].iter().all(|c| c.3);
    for item in &mut styled[lo..hi] {
        if toggle_bold {
            item.1 = b_on;
        }
        if toggle_italic {
            item.2 = i_on;
        }
        if toggle_underline {
            item.3 = u_on;
        }
    }
    coalesce_runs(styled)
}

fn flatten_runs(runs: &[GuiDrawingTextStyleRun]) -> Vec<(char, bool, bool, bool)> {
    runs.iter()
        .flat_map(|r| {
            r.text
                .chars()
                .map(move |c| (c, r.bold, r.italic, r.underline))
        })
        .collect()
}

fn coalesce_runs(styled: Vec<(char, bool, bool, bool)>) -> Vec<GuiDrawingTextStyleRun> {
    let mut out: Vec<GuiDrawingTextStyleRun> = Vec::new();
    for (ch, bold, italic, underline) in styled {
        if let Some(last) = out.last_mut()
            && last.bold == bold
            && last.italic == italic
            && last.underline == underline
        {
            last.text.push(ch);
        } else {
            out.push(GuiDrawingTextStyleRun {
                text: ch.to_string(),
                bold,
                italic,
                underline,
            });
        }
    }
    out
}
