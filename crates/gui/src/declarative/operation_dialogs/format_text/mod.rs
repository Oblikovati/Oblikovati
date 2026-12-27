// SPDX-License-Identifier: GPL-2.0-only
//! The Format Text window of the notes, the leader texts, and the captions of views (#4434).
//!
//! The host owns the text. The window reports each change, thus the sheet shows it at once.

mod rich_text;
/// The window starts in the lower corner that is away from the text.
fn place_beside_text(ui: &Ui, is_text_at_left: bool) {
    let [width, height] = ui.io().display_size;
    let (x, side) = match is_text_at_left {
        true => (width - CORNER_GAP, 1.),
        false => (CORNER_GAP, 0.),
    };
    let corner = [x, height - CORNER_GAP];
    crate::widget_abi::window_position_with_pivot(ui, corner, [side, 1.], Condition::Appearing);
}

#[cfg(test)]
mod tests;

pub use rich_text::{GuiRichText, GuiTextEmphasis, GuiTextRun};

use crate::accessible_controls::AccessibleControls;
use crate::{GuiAccessibleRole as Role, GuiCommandState, GuiShellAction};
use imgui::{Condition, StyleColor, Ui};
use rich_text::{letters_before, with_inserted};
use std::ops::Range;

const TITLE: &str = "Format Text";
const FIELD_WIDTH: f32 = 170.;
const TEXT_SIZE: [f32; 2] = [560., 110.];
const RESULT_HEIGHT: f32 = 60.;
/// The window starts beside this corner of the display, thus the sheet stays visible.
const CORNER_GAP: f32 = 24.;

/// A list of the window, for example the size of the letters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiTextChoice {
    /// The host finds the list by this name.
    pub id: &'static str,
    pub label: &'static str,
    pub options: Vec<String>,
    pub selected: String,
}

/// The text that the user edits now.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiRichText, GuiTextEditor};
/// let editor = GuiTextEditor {
///     text: GuiRichText::plain("DEBURR"),
///     ..Default::default()
/// };
/// assert!(editor.inserted.is_empty(), "there is nothing to insert");
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiTextEditor {
    pub text: GuiRichText,
    /// How the letters look.
    pub format: Vec<GuiTextChoice>,
    /// Where a value comes from that the user can put into the text.
    pub property: Vec<GuiTextChoice>,
    /// What the insert button puts into the text; empty when no value is selected.
    pub inserted: String,
    /// The text is near the left edge of the sheet, thus the window goes to the right one.
    pub is_text_at_left: bool,
}

/// What the user did in the window.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiTextEdit {
    Text(GuiRichText),
    /// A list, and the option that the user selected.
    Choose(&'static str, String),
    Accept,
    Cancel,
}

/// The widget state of the window.
#[derive(Default)]
pub(crate) struct FormatTextUi {
    is_open: bool,
    shown: GuiRichText,
    buffer: String,
    /// The selected letters; the button that uses them takes the focus from the text.
    selection: Range<usize>,
    /// No list was open in the frame before: Escape closes an open list first.
    had_keyboard: bool,
}

impl FormatTextUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(editor) = &state.text_editor else {
            self.is_open = false;
            return;
        };
        if !self.is_open {
            self.start(editor);
            ui.open_popup(TITLE);
        }
        // The user reads the result on the sheet behind the window.
        let _clear = crate::widget_abi::push_style_color(ui, StyleColor::ModalWindowDimBg, [0.; 4]);
        place_beside_text(ui, editor.is_text_at_left);
        self.draw_modal_body(ui, editor, actions);
    }

    fn draw_modal_body(
        &mut self,
        ui: &Ui,
        editor: &GuiTextEditor,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let window = ui.modal_popup_config(TITLE).always_auto_resize(true);
        let Some(_modal) = window.begin_popup() else {
            return;
        };
        crate::accessibility::record_dialog(ui, TITLE);
        let edit = self.escape(ui).or(self.contents(ui, editor));
        if matches!(edit, Some(GuiTextEdit::Accept | GuiTextEdit::Cancel)) {
            ui.close_current_popup();
        }
        actions.extend(edit.map(GuiShellAction::EditText));
    }

    fn start(&mut self, editor: &GuiTextEditor) {
        let end = editor.text.text().chars().count();
        *self = Self {
            is_open: true,
            shown: editor.text.clone(),
            buffer: editor.text.text(),
            selection: end..end,
            had_keyboard: false,
        };
    }

    /// The host gives no key to a command while a window is in front, thus the window reads Escape.
    fn escape(&mut self, ui: &Ui) -> Option<GuiTextEdit> {
        let is_pressed = self.had_keyboard && ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        self.had_keyboard = crate::widget_abi::focus::window_has_keyboard(ui);
        is_pressed.then_some(GuiTextEdit::Cancel)
    }

    fn contents(&mut self, ui: &Ui, editor: &GuiTextEditor) -> Option<GuiTextEdit> {
        let mut edit = choices(ui, &editor.format);
        edit = self.emphasis(ui).or(edit);
        edit = self.text_area(ui).or(edit);
        let size = [TEXT_SIZE[0], RESULT_HEIGHT];
        ui.child_window("##format-text-result")
            .size(size)
            .build(|| formatted(ui, &self.shown));
        ui.separator();
        edit = choices(ui, &editor.property).or(edit);
        edit = self.insert_button(ui, &editor.inserted).or(edit);
        ui.separator();
        draw_format_answers(ui).or(edit)
    }

    fn emphasis(&mut self, ui: &Ui) -> Option<GuiTextEdit> {
        let mut edit = None;
        for (label, style) in [
            ("Bold", GuiTextEmphasis::Bold),
            ("Italic", GuiTextEmphasis::Italic),
        ] {
            let mut on = self.shown.has_emphasis(self.selection.clone(), style);
            let changed = ui.check_row(label, &mut on);
            if changed {
                let range = self.selection.clone();
                self.shown = self.shown.with_emphasis(range, style, on);
                edit = Some(GuiTextEdit::Text(self.shown.clone()));
            }
            ui.same_line();
        }
        ui.new_line();
        edit
    }

    fn text_area(&mut self, ui: &Ui) -> Option<GuiTextEdit> {
        let mut selected = None;
        let label = "##format-text-area";
        let changed = crate::widget_abi::input_text_multiline_always(
            ui,
            label,
            &mut self.buffer,
            TEXT_SIZE,
            |typed| selected = Some(typed.selection()),
        );
        crate::accessibility::record_input(ui, "Text", &self.buffer, true);
        if let Some(bytes) = selected {
            let letter = |byte| letters_before(&self.buffer, byte);
            self.selection = letter(bytes.start)..letter(bytes.end);
        }
        changed.then(|| {
            self.shown = self.shown.changed_to(&self.buffer);
            GuiTextEdit::Text(self.shown.clone())
        })
    }

    fn insert_button(&mut self, ui: &Ui, inserted: &str) -> Option<GuiTextEdit> {
        let label = "Insert";
        let _disabled = ui.begin_disabled(inserted.is_empty());
        if !ui.push_button(label) {
            return None;
        }
        self.buffer = with_inserted(&self.buffer, self.selection.clone(), inserted);
        let end = self.selection.start + inserted.chars().count();
        self.selection = end..end;
        self.shown = self.shown.changed_to(&self.buffer);
        Some(GuiTextEdit::Text(self.shown.clone()))
    }
}

/// The lists in two columns.
fn choices(ui: &Ui, choices: &[GuiTextChoice]) -> Option<GuiTextEdit> {
    let mut edit = None;
    for (index, choice) in choices.iter().enumerate() {
        if index % 2 == 1 {
            ui.same_line_with_pos(0.5 * TEXT_SIZE[0]);
        }
        edit = choice_list(ui, choice).or(edit);
    }
    edit
}

fn choice_list(ui: &Ui, choice: &GuiTextChoice) -> Option<GuiTextEdit> {
    ui.set_next_item_width(FIELD_WIDTH);
    let _disabled = ui.begin_disabled(choice.options.is_empty());
    let flags = imgui::ComboBoxFlags::HEIGHT_LARGEST;
    let label = format!("{}##format-{}", choice.label, choice.id);
    let list = ui.drop_list(label, &choice.selected).flags(flags).open();
    let chosen = list.and_then(|_list| options(ui, choice));
    chosen.map(|option| GuiTextEdit::Choose(choice.id, option))
}

fn options(ui: &Ui, choice: &GuiTextChoice) -> Option<String> {
    let mut chosen = None;
    for option in &choice.options {
        let selected = *option == choice.selected;
        if ui.choice_row_config(option).selected(selected).build() {
            chosen = Some(option.clone());
        }
    }
    chosen
}

/// The text with its styles. The field above can show only one style.
fn formatted(ui: &Ui, text: &GuiRichText) {
    let mut starts_line = true;
    for run in &text.runs {
        for (index, piece) in run.text.split('\n').enumerate() {
            starts_line |= index > 0;
            if piece.is_empty() {
                continue;
            }
            if !std::mem::take(&mut starts_line) {
                ui.same_line_with_spacing(0., 0.);
            }
            styled_piece(ui, piece, run);
        }
    }
}

fn draw_format_answers(ui: &Ui) -> Option<GuiTextEdit> {
    let accepted = ui.push_button("OK");
    ui.same_line();
    let cancelled = ui.push_button("Cancel");
    match (accepted, cancelled) {
        (true, _) => Some(GuiTextEdit::Accept),
        (_, true) => Some(GuiTextEdit::Cancel),
        _ => None,
    }
}

fn styled_piece(ui: &Ui, piece: &str, run: &GuiTextRun) {
    let face = crate::ui_scale::sketch_content_font(ui, run.bold, run.italic);
    let _face = face.map(|face| ui.push_font(face));
    ui.plain_text(piece);
    let style = style_name(run.bold, run.italic);
    crate::declarative::accessible_values::record_last_value(
        ui,
        Role::StaticText,
        piece,
        style,
        true,
    );
}

/// The name of a style for a reader that cannot see the letters.
pub(crate) fn style_name(bold: bool, italic: bool) -> &'static str {
    match (bold, italic) {
        (true, true) => "bold italic",
        (true, false) => "bold",
        (false, true) => "italic",
        (false, false) => "regular",
    }
}
