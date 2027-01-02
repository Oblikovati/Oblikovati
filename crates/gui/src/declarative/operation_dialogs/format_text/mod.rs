// SPDX-License-Identifier: GPL-2.0-only
//! The Format Text window of the notes, the leader texts, and the captions of views (#4434).
//!
//! The host owns the text. The window reports each change, thus the sheet shows it at once.

mod draft;
mod layout_tools;
mod letter_tools;
mod paragraphs;
pub mod path_text;
mod presets;
mod result;
mod rich_text;
mod sketch_controls;
#[cfg(test)]
mod sketch_tests;
mod value_field;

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

pub(crate) use result::style_name;
pub use rich_text::{GuiRichText, GuiTextEmphasis, GuiTextField, GuiTextRun};
pub use sketch_controls::{
    GuiNewTextPreset, GuiSketchTextChoice, GuiSketchTextControls, GuiTextPresetOrder,
    GuiTextPresets,
};

use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use draft::TextDraft;
use imgui::{Condition, Ui};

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
    /// Open the window for the text of the open sketch that has this identity.
    Open(u64),
    Accept,
    Cancel,
}

/// The widget state of the window.
#[derive(Default)]
pub(crate) struct FormatTextUi {
    is_open: bool,
    draft: TextDraft,
    /// The text of the host that the draft started with.
    revision: u64,
    letters: letter_tools::LetterToolsUi,
    layout: layout_tools::LayoutToolsUi,
    presets: presets::PresetUi,
    /// No list was open in the frame before: Escape closes an open list first.
    had_keyboard: bool,
    veil: crate::widget_abi::ModalVeil,
}

/// The parts of the window for one frame.
struct ShownText<'a> {
    editor: &'a GuiTextEditor,
    /// Only a text of a sketch has these controls.
    sketch: Option<&'a GuiSketchTextControls>,
}

impl FormatTextUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let sketch = state.sketch_text.as_ref();
        let editor = state.text_editor.as_ref();
        let shown = editor.map(|editor| ShownText { editor, sketch });
        if let Some(shown) = &shown {
            self.follow(ui, shown);
            place_beside_text(ui, shown.editor.is_text_at_left);
        }
        // The host can refuse an accepted text; the next frame then opens the window again.
        let is_open = self.is_open && self.draw_modal_body(ui, shown.as_ref(), actions);
        self.is_open = shown.is_some() && is_open;
        // The user reads the result on the sheet behind the window.
        self.veil.lift(ui, self.is_open);
    }

    /// Open the window, or take a text that the host replaced.
    fn follow(&mut self, ui: &Ui, shown: &ShownText<'_>) {
        let revision = shown.sketch.map_or(0, |sketch| sketch.revision);
        if !self.is_open {
            ui.open_popup(TITLE);
            self.had_keyboard = false;
            self.presets.cancel_name();
            self.layout.restart();
        }
        if !self.is_open || self.revision != revision {
            self.draft = TextDraft::start(&shown.editor.text);
        }
        (self.is_open, self.revision) = (true, revision);
    }

    /// False when the user or the host ended the window.
    fn draw_modal_body(
        &mut self,
        ui: &Ui,
        shown: Option<&ShownText<'_>>,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        let window = ui.modal_popup_config(TITLE).always_auto_resize(true);
        let Some(_modal) = window.begin_popup() else {
            return false;
        };
        let edit = shown.map_or(Some(GuiTextEdit::Cancel), |shown| self.edited(ui, shown));
        let ends = matches!(edit, Some(GuiTextEdit::Accept | GuiTextEdit::Cancel));
        // An open window takes the keys and the clicks of the user from the view.
        ends.then(|| ui.close_current_popup());
        let wanted = edit.filter(|_| shown.is_some());
        actions.extend(wanted.map(GuiShellAction::EditText));
        !ends
    }

    fn edited(&mut self, ui: &Ui, shown: &ShownText<'_>) -> Option<GuiTextEdit> {
        crate::accessibility::record_dialog(ui, TITLE);
        self.escape(ui).or(self.contents(ui, shown))
    }

    /// The host gives no key to a command while a window is in front, thus the window reads Escape.
    fn escape(&mut self, ui: &Ui) -> Option<GuiTextEdit> {
        let is_pressed = self.had_keyboard && ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        self.had_keyboard = crate::widget_abi::focus::window_has_keyboard(ui);
        // The first Escape stops the name of a preset, and the window stays.
        let closes = is_pressed && !self.presets.cancel_name();
        closes.then_some(GuiTextEdit::Cancel)
    }

    fn formatted_rows(&self, ui: &Ui, sketch: Option<&GuiSketchTextControls>) {
        let size = [TEXT_SIZE[0], RESULT_HEIGHT];
        let row_pitch = sketch.map_or(1.0, |sketch| sketch.row_pitch);
        ui.child_window("##format-text-result")
            .size(size)
            .build(|| result::formatted(ui, &self.draft.shown, row_pitch));
    }

    fn contents(&mut self, ui: &Ui, shown: &ShownText<'_>) -> Option<GuiTextEdit> {
        let ShownText { editor, sketch } = *shown;
        let mut edit = self.format_controls(ui, shown);
        edit = text_area(ui, &mut self.draft, TEXT_SIZE).or(edit);
        self.formatted_rows(ui, sketch);
        ui.separator();
        edit = choices(ui, &editor.property).or(edit);
        let source = sketch.map_or("", |sketch| &sketch.inserted_source);
        edit = self.insert_button(ui, &editor.inserted, source).or(edit);
        ui.separator();
        edit = draw_format_answers(ui).or(edit);
        if sketch.is_some() {
            edit = self.layout.questions(ui).or(edit);
            edit = self.letters.questions(ui, &mut self.draft).or(edit);
        }
        edit
    }

    fn format_controls(&mut self, ui: &Ui, shown: &ShownText<'_>) -> Option<GuiTextEdit> {
        let Some(sketch) = shown.sketch else {
            let edit = choices(ui, &shown.editor.format);
            let edit = self.emphasis(ui).or(edit);
            ui.new_line();
            return edit;
        };
        let draft = &mut self.draft;
        let mut edit = self.presets.draw(ui, &sketch.presets, &draft.buffer);
        edit = choices(ui, &shown.editor.format).or(edit);
        if !shown.editor.format.is_empty() {
            ui.same_line();
        }
        edit = self.letters.sizes(ui, sketch, draft).or(edit);
        edit = self.emphasis(ui).or(edit);
        edit = self.letters.styles(ui, sketch, &mut self.draft).or(edit);
        edit = self.layout.draw(ui, sketch, &mut self.draft).or(edit);
        self.letters.letters(ui, &mut self.draft).or(edit)
    }

    fn emphasis(&mut self, ui: &Ui) -> Option<GuiTextEdit> {
        let styles = [
            ("Bold", GuiTextEmphasis::Bold),
            ("Italic", GuiTextEmphasis::Italic),
        ];
        letter_tools::emphasis_boxes(ui, &styles, &mut self.draft)
    }

    fn insert_button(&mut self, ui: &Ui, inserted: &str, source: &str) -> Option<GuiTextEdit> {
        let _disabled = ui.begin_disabled(inserted.is_empty());
        if !ui.push_button("Insert") {
            return None;
        }
        self.draft.insert(inserted, source);
        Some(GuiTextEdit::Text(self.draft.shown.clone()))
    }
}

fn text_area(ui: &Ui, draft: &mut TextDraft, size: [f32; 2]) -> Option<GuiTextEdit> {
    let mut selected = None;
    let changed = crate::widget_abi::input_text_multiline_always(
        ui,
        "##format-text-area",
        &mut draft.buffer,
        size,
        |typed| selected = Some(typed.selection()),
    );
    crate::accessibility::record_input(ui, "Text", &draft.buffer, true);
    if changed {
        draft.take_typed();
    }
    if let Some(bytes) = selected {
        draft.select_bytes(bytes);
    }
    changed.then(|| GuiTextEdit::Text(draft.shown.clone()))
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
