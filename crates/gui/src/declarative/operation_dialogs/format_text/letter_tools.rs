// SPDX-License-Identifier: GPL-2.0-only
//! The controls for the look of the letters and for symbols (#4429).

use super::GuiTextEdit;
use super::draft::TextDraft;
use super::paragraphs::with_case;
use super::rich_text::{GuiTextEmphasis as Emphasis, is_fraction};
use super::sketch_controls::{GuiSketchTextChoice as Choice, GuiSketchTextControls};
use super::value_field::{ValueField, read_size, read_width};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::color_dialog::{
    ColorAnswer, ColorDialog, TITLE, color_name,
};
use crate::declarative::accessible_values::record_last_value;
use imgui::{ComboBoxFlags, Ui};

const SIZE_WIDTH: f32 = 80.;
const WIDTH_WIDTH: f32 = 50.;
const SYMBOL_WIDTH: f32 = 90.;
const NORMAL_WIDTH: f64 = 100.;
const NOTICE: &str = "Text Value";
const SYMBOLS: [(&str, &str); 6] = [
    ("Diameter", "\u{2300}"),
    ("Degree", "\u{b0}"),
    ("Plus/Minus", "\u{b1}"),
    ("Times", "\u{d7}"),
    ("Squared", "\u{b2}"),
    ("Cubed", "\u{b3}"),
];

/// The field with the value that the window refused.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RefusedField {
    Size,
    Width,
}

/// The widget state of these controls.
#[derive(Default)]
pub(super) struct LetterToolsUi {
    size: ValueField,
    width: ValueField,
    refusal: Option<(RefusedField, String)>,
    colors: ColorDialog,
    asks_color: bool,
    /// The place in [`SYMBOLS`] of the last used symbol.
    last_symbol: usize,
}

/// Tell the host about a changed text.
fn changed(draft: &TextDraft) -> GuiTextEdit {
    GuiTextEdit::Text(draft.shown.clone())
}

impl LetterToolsUi {
    /// The size and the width beside the list of the fonts.
    pub(super) fn sizes(
        &mut self,
        ui: &Ui,
        controls: &GuiSketchTextControls,
        draft: &mut TextDraft,
    ) -> Option<GuiTextEdit> {
        let size = self.size_field(ui, controls);
        ui.same_line();
        size.or(self.width_field(ui, draft))
    }

    pub(super) fn size_field(
        &mut self,
        ui: &Ui,
        controls: &GuiSketchTextControls,
    ) -> Option<GuiTextEdit> {
        let size = self.typed_or_listed_size(ui, controls);
        ui.same_line();
        ui.plain_text("Size");
        size.map(|size| GuiTextEdit::Choose(Choice::SIZE, size))
    }

    fn typed_or_listed_size(
        &mut self,
        ui: &Ui,
        controls: &GuiSketchTextControls,
    ) -> Option<String> {
        ui.set_next_item_width(SIZE_WIDTH);
        let typed = self.size.draw(ui, "Size", &controls.size);
        ui.same_line_with_spacing(0., 0.);
        let row = size_list(ui, controls);
        let read = |typed: String| read_size(&typed, &controls.sizes, &controls.units);
        match typed.map(read) {
            Some(Err(message)) => {
                self.refuse(ui, RefusedField::Size, message);
                row
            }
            read => row.or(read.and_then(Result::ok)),
        }
    }

    fn width_field(&mut self, ui: &Ui, draft: &mut TextDraft) -> Option<GuiTextEdit> {
        let shown = draft.look().width_percent.unwrap_or(NORMAL_WIDTH);
        ui.set_next_item_width(WIDTH_WIDTH);
        let typed = self.width.draw(ui, "Width", &shown.to_string());
        ui.same_line();
        ui.plain_text("Width %");
        match read_width(&typed?) {
            Ok(width) => {
                let own = (width != NORMAL_WIDTH).then_some(width);
                draft.restyle_all(|look| look.width_percent = own);
                Some(changed(draft))
            }
            Err(message) => {
                self.refuse(ui, RefusedField::Width, message);
                None
            }
        }
    }

    fn refuse(&mut self, ui: &Ui, field: RefusedField, message: String) {
        self.field(field).hold();
        self.refusal = Some((field, message));
        ui.open_popup(NOTICE);
    }

    fn field(&mut self, field: RefusedField) -> &mut ValueField {
        match field {
            RefusedField::Size => &mut self.size,
            RefusedField::Width => &mut self.width,
        }
    }

    /// The styles that are on or off, and the color.
    pub(super) fn styles(
        &mut self,
        ui: &Ui,
        controls: &GuiSketchTextControls,
        draft: &mut TextDraft,
    ) -> Option<GuiTextEdit> {
        let more = [
            ("Underline", Emphasis::Underline),
            ("Strikethrough", Emphasis::StrikeThrough),
        ];
        let edit = emphasis_boxes(ui, &more, draft);
        let edit = stack_box(ui, draft).or(edit);
        self.color_button(ui, draft.look().color.unwrap_or(controls.default_color));
        edit
    }

    pub(super) fn color_button(&mut self, ui: &Ui, color: [u8; 3]) {
        let origin = ui.cursor_screen_pos();
        let side = ui.frame_height();
        crate::widget_abi::dummy(ui, [side; 2]);
        let [r, g, b] = color;
        let fill = imgui::ImColor32::from_rgb(r, g, b);
        crate::widget_abi::filled_rect(ui, origin, origin.map(|at| at + side), fill);
        ui.same_line();
        if ui.push_button("Color##text-color") {
            self.colors.begin();
            self.asks_color = true;
        }
        record_last_value(ui, Role::Button, "Color", color_name(color), true);
    }

    /// The case of the letters and the symbols.
    pub(super) fn letters(&mut self, ui: &Ui, draft: &mut TextDraft) -> Option<GuiTextEdit> {
        let mut edit = None;
        for (label, upper) in [("UPPERCASE", true), ("lowercase", false)] {
            if ui.push_button(label) && !draft.selection.is_empty() {
                let (text, letters) = with_case(&draft.shown, &draft.selection, upper);
                draft.rewrite(text, letters);
                edit = Some(changed(draft));
            }
            ui.same_line();
        }
        self.symbol(ui, draft).or(edit)
    }

    pub(super) fn symbol(&mut self, ui: &Ui, draft: &mut TextDraft) -> Option<GuiTextEdit> {
        ui.set_next_item_width(SYMBOL_WIDTH);
        let mut chosen = usize::MAX;
        let list = ui.drop_list("##symbol", "Symbol").name("Symbol");
        let is_chosen = list.choose(&mut chosen, &SYMBOLS.map(|(name, _)| name));
        if is_chosen {
            self.last_symbol = chosen;
        }
        ui.same_line();
        let (name, letter) = SYMBOLS[self.last_symbol];
        let repeats = ui.sign_button(format!("{letter}##last-symbol"), name, [0.; 2]);
        (is_chosen || repeats).then(|| {
            draft.insert(letter, "");
            changed(draft)
        })
    }

    /// The windows in front of this one: a refused value, and the colors.
    pub(super) fn questions(&mut self, ui: &Ui, draft: &mut TextDraft) -> Option<GuiTextEdit> {
        self.notice(ui);
        if std::mem::take(&mut self.asks_color) {
            ui.open_popup(TITLE);
        }
        let ColorAnswer::Chosen(color) = self.colors.panel(ui)? else {
            return None;
        };
        draft.restyle_all(|look| look.color = Some(color));
        Some(changed(draft))
    }

    fn notice(&mut self, ui: &Ui) {
        let Some((field, message)) = &self.refusal else {
            return;
        };
        let Some(_notice) = ui.modal_dialog(NOTICE) else {
            return;
        };
        ui.plain_text(message);
        if ui.push_button("OK##text-value") {
            let field = *field;
            ui.close_current_popup();
            self.refusal = None;
            self.field(field).focus();
        }
    }
}

/// Draw a box for each style, and change the selected letters.
pub(super) fn emphasis_boxes(
    ui: &Ui,
    styles: &[(&str, Emphasis)],
    draft: &mut TextDraft,
) -> Option<GuiTextEdit> {
    let mut edit = None;
    for (label, style) in styles {
        let mut on = match draft.selection.is_empty() {
            true => style.is_on(&draft.look()),
            false => draft.shown.has_emphasis(draft.selection.clone(), *style),
        };
        if ui.check_row(label, &mut on) {
            draft.restyle(|look| style.set(look, on));
            edit = Some(changed(draft));
        }
        ui.same_line();
    }
    edit
}

/// Only a selected fraction can have its numerator above its denominator.
fn stack_box(ui: &Ui, draft: &mut TextDraft) -> Option<GuiTextEdit> {
    let selected = draft.selection.clone();
    let letters = draft.buffer.chars().skip(selected.start);
    let letters: String = letters.take(selected.len()).collect();
    let _disabled = ui.begin_disabled(!is_fraction(&letters));
    emphasis_boxes(ui, &[("Stack", Emphasis::Stacked)], draft)
}

fn size_list(ui: &Ui, controls: &GuiSketchTextControls) -> Option<String> {
    ui.set_next_item_width(ui.frame_height());
    let sizes = &controls.sizes;
    let current = sizes.iter().position(|size| *size == controls.size);
    let mut chosen = current.unwrap_or(usize::MAX);
    let list = ui.drop_list("##size-list", &controls.size).name("Size");
    let list = list.flags(ComboBoxFlags::NO_PREVIEW | ComboBoxFlags::HEIGHT_LARGEST);
    let is_chosen = list.choose(&mut chosen, sizes);
    is_chosen.then(|| sizes.get(chosen).cloned()).flatten()
}
