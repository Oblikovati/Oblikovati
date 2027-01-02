// SPDX-License-Identifier: GPL-2.0-only
//! The controls for the paragraphs and for the box of a text (#4429).

use super::GuiTextEdit;
use super::draft::TextDraft;
use super::paragraphs::{NUMBER_STYLES, ParagraphMark, mark_at, with_marks};
use super::sketch_controls::{GuiSketchTextChoice as Choice, GuiSketchTextControls};
use super::value_field::ValueField;
use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::color_dialog::{ColorAnswer, ColorDialog, FILL_TITLE};
use imgui::Ui;

const LIST_WIDTH: f32 = 90.;
const VALUE_WIDTH: f32 = 60.;
const HORIZONTAL: [&str; 3] = ["Left", "Center", "Right"];
const VERTICAL: [&str; 4] = ["Upper", "Middle", "Baseline", "Lower"];
const SPACINGS: [&str; 5] = ["Single", "Double", "1.5 Lines", "Multiple", "Exactly"];
/// These spacings need a number too.
const SPACINGS_WITH_VALUE: [&str; 2] = ["Multiple", "Exactly"];
const TURNS: [(&str, u16); 4] = [
    ("Rotate 0\u{b0}", 0),
    ("Rotate 90\u{b0}", 90),
    ("Rotate 180\u{b0}", 180),
    ("Rotate 270\u{b0}", 270),
];
const SHEET_COLOR: &str = "Sheet Color";

/// The widget state of these controls.
#[derive(Default)]
pub(super) struct LayoutToolsUi {
    spacing_value: ValueField,
    /// The user turned the text box on; a turned text always has one.
    has_box: bool,
    fill: ColorDialog,
    is_sheet_color: bool,
    asks_fill: bool,
}

impl LayoutToolsUi {
    /// A different text starts without a box.
    pub(super) fn restart(&mut self) {
        self.has_box = false;
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        controls: &GuiSketchTextControls,
        draft: &mut TextDraft,
    ) -> Option<GuiTextEdit> {
        let edit = one_of(ui, Choice::HORIZONTAL, &HORIZONTAL, controls.horizontal);
        separator_text(ui);
        let vertical = one_of(ui, Choice::VERTICAL, &VERTICAL, controls.vertical);
        ui.new_line();
        let edit = edit.or(vertical).or(self.spacing(ui, controls));
        ui.same_line();
        let edit = edit.or(marks(ui, draft));
        edit.or(self.text_box(ui, controls))
    }

    fn spacing(&mut self, ui: &Ui, controls: &GuiSketchTextControls) -> Option<GuiTextEdit> {
        let current = controls.line_spacing;
        let row = choice_of(ui, "Line Spacing", &SPACINGS, current);
        let edit = row.map(|row| GuiTextEdit::Choose(Choice::LINE_SPACING, SPACINGS[row].into()));
        ui.same_line();
        let _disabled = ui.begin_disabled(!SPACINGS_WITH_VALUE.contains(&current));
        ui.set_next_item_width(VALUE_WIDTH);
        let shown = &controls.line_spacing_value;
        let typed = self.spacing_value.draw(ui, "Spacing Value", shown);
        edit.or(typed.map(|value| GuiTextEdit::Choose(Choice::LINE_SPACING_VALUE, value)))
    }

    fn text_box(&mut self, ui: &Ui, controls: &GuiSketchTextControls) -> Option<GuiTextEdit> {
        let turn = |turn: u16| GuiTextEdit::Choose(Choice::ROTATION, turn.to_string());
        let mut on = self.has_box || controls.rotation != 0;
        let mut edit = None;
        if ui.check_row("Text Box", &mut on) {
            self.has_box = on;
            edit = (!on && controls.rotation != 0).then(|| turn(0));
        }
        ui.same_line();
        let chosen = turn_list(ui, controls.rotation, on).map(turn);
        ui.same_line();
        if ui.push_button("Background Fill") {
            self.fill.begin();
            (self.is_sheet_color, self.asks_fill) = (true, true);
        }
        edit.or(chosen)
    }

    /// The window for the fill is in front of this one.
    pub(super) fn questions(&mut self, ui: &Ui) -> Option<GuiTextEdit> {
        if std::mem::take(&mut self.asks_fill) {
            ui.open_popup(FILL_TITLE);
        }
        let answer = self
            .fill
            .fill_panel(ui, SHEET_COLOR, &mut self.is_sheet_color)?;
        let ColorAnswer::Chosen([r, g, b]) = answer else {
            return None;
        };
        let fill = match self.is_sheet_color {
            true => SHEET_COLOR.to_owned(),
            false => format!("#{r:02x}{g:02x}{b:02x}"),
        };
        Some(GuiTextEdit::Choose(Choice::FILL, fill))
    }
}

fn turn_list(ui: &Ui, current: u16, enabled: bool) -> Option<u16> {
    let shown = TURNS.iter().find(|(_, turn)| *turn == current);
    let shown = shown.map_or("", |(name, _)| *name);
    let names = TURNS.map(|(name, _)| name);
    let _disabled = ui.begin_disabled(!enabled);
    choice_of(ui, "Text Box Orientation", &names, shown).map(|row| TURNS[row].1)
}

fn separator_text(ui: &Ui) {
    ui.muted_text("|");
    ui.same_line();
}

/// A box for each option, of which exactly one is on.
fn one_of(ui: &Ui, id: &'static str, options: &[&str], current: &str) -> Option<GuiTextEdit> {
    let mut chosen = None;
    for option in options {
        let mut on = *option == current;
        // The box that is on stays on, because a text always has a position.
        if ui.check_row(option, &mut on) && *option != current {
            chosen = Some(GuiTextEdit::Choose(id, (*option).to_owned()));
        }
        ui.same_line();
    }
    chosen
}

fn choice_of(ui: &Ui, name: &str, options: &[&str], current: &str) -> Option<usize> {
    ui.set_next_item_width(LIST_WIDTH);
    let at = options.iter().position(|option| *option == current);
    let mut chosen = at.unwrap_or(usize::MAX);
    let list = ui.drop_list(format!("##{name}"), current).name(name);
    let is_chosen = list.choose(&mut chosen, options);
    if ui.is_item_hovered() {
        ui.tip_text(name);
    }
    is_chosen.then_some(chosen)
}

fn marks(ui: &Ui, draft: &mut TextDraft) -> Option<GuiTextEdit> {
    let current = mark_at(&draft.shown, draft.selection.start);
    let row = NUMBER_STYLES
        .iter()
        .find(|(_, mark)| *mark == current && mark.is_some());
    let shown = row.unwrap_or(&NUMBER_STYLES[0]).0;
    let names = NUMBER_STYLES.map(|(name, _)| name);
    let mut wanted = choice_of(ui, "Numbering", &names, shown).map(|row| NUMBER_STYLES[row].1);
    ui.same_line();
    let mut has_bullets = current == Some(ParagraphMark::Bullet);
    if ui.check_row("Bullets", &mut has_bullets) {
        wanted = Some(has_bullets.then_some(ParagraphMark::Bullet));
    }
    let (text, letters) = with_marks(&draft.shown, &draft.selection, wanted?);
    draft.rewrite(text, letters);
    Some(GuiTextEdit::Text(draft.shown.clone()))
}
