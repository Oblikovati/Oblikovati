// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry-Text window: a text that follows a line or an arc of the sketch (#4430).
//!
//! The host keeps each change, but the sketch gets it only with Update or OK. The window is not
//! modal, because the user selects a different curve while it is open.

mod follow_fields;
#[cfg(test)]
mod tests;

use super::{
    GuiRichText, GuiSketchTextControls, GuiTextChoice, GuiTextEdit, GuiTextEmphasis, choice_list,
    draft::TextDraft, letter_tools, result, text_area,
};
use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::line_style_lists::ListEscape;
use crate::{
    GuiCommandState, GuiShellAction,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use follow_fields::FollowFields;
use imgui::Ui;
use oblikovati_foundation::Dimension;

const WINDOW: &str = "Geometry-Text";
/// Beside the browser, thus the window does not cover the curves in the middle of the view.
const POSITION: [f32; 2] = [300., 470.];
const SIZE: [f32; 2] = [520., 350.];
const TEXT_SIZE: [f32; 2] = [490., 60.];
const RESULT_HEIGHT: f32 = 44.;
/// The letters of this size have the size of the window font in the sample.
const USUAL_SIZE_CM: f64 = 0.305;
const SAMPLE_SCALES: [f64; 2] = [0.7, 2.];

/// How a text follows its curve.
///
/// # Example
/// ```
/// let follow = oblikovati_gui::GuiPathFollow { is_arc: true, ..Default::default() };
/// assert!(!follow.fits_text && !follow.second_position);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiPathFollow {
    /// Only an arc has a start angle.
    pub is_arc: bool,
    /// The text goes from the end of the curve to its start.
    pub second_direction: bool,
    /// The text is on the other side of the curve.
    pub second_position: bool,
    /// The letters use the full length of the curve.
    pub fits_text: bool,
    /// Values with their units, as the user can type them.
    pub start_angle: String,
    pub offset: String,
    /// In percent, without the unit.
    pub stretch: String,
}

/// The open Geometry-Text window.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiPathTextWindow {
    pub text: GuiRichText,
    pub font: GuiTextChoice,
    pub controls: GuiSketchTextControls,
    pub follow: GuiPathFollow,
    /// The next click in the view selects a different curve.
    pub picks_path: bool,
}

/// The names that [`GuiPathTextAction::Choose`] has in addition to `GuiSketchTextChoice`.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiPathTextAction, GuiPathTextChoice};
/// let angle = GuiPathTextAction::Choose(GuiPathTextChoice::START_ANGLE, "30 deg".into());
/// assert_ne!(angle, GuiPathTextAction::Update);
/// ```
pub struct GuiPathTextChoice;

impl GuiPathTextChoice {
    pub const FONT: &'static str = "font";
    /// First or Second.
    pub const DIRECTION: &'static str = "path-direction";
    /// First or Second.
    pub const POSITION: &'static str = "path-position";
    /// On or Off.
    pub const FIT: &'static str = "path-fit";
    /// An angle, a length, and a number of percent. The window refuses other values.
    pub const START_ANGLE: &'static str = "path-start-angle";
    pub const OFFSET: &'static str = "path-offset";
    pub const STRETCH: &'static str = "path-stretch";
    pub const SECOND: &'static str = "Second";
    pub const ON: &'static str = "On";
}

/// What the user does in the window.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiPathTextAction, GuiShellAction};
/// let _ = GuiShellAction::PathText(GuiPathTextAction::PickPath);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum GuiPathTextAction {
    Text(GuiRichText),
    /// A control, and the option that the user selected.
    Choose(&'static str, String),
    /// Select a different curve in the view.
    PickPath,
    /// Open Format Text for the content.
    FormatText,
    /// Write the text into the sketch, and keep the window.
    Update,
    Accept,
    Cancel,
}

/// The widget state of the window.
#[derive(Default)]
pub(crate) struct PathTextUi {
    dock: DockableState,
    is_open: bool,
    revision: u64,
    draft: TextDraft,
    letters: letter_tools::LetterToolsUi,
    fields: FollowFields,
    escape: ListEscape,
}

impl DockableWindow for PathTextUi {}

impl PathTextUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.path_text.is_some());
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(shown) = &state.path_text else {
            self.is_open = false;
            return;
        };
        self.follow(shown);
        actions.extend(self.draw_open(ui, shown).map(GuiShellAction::PathText));
    }

    fn draw_open(&mut self, ui: &Ui, shown: &GuiPathTextWindow) -> Option<GuiPathTextAction> {
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut open, mut asked) = (true, None);
        Self::dockable_window(ui, WINDOW, &mut open).build(|| {
            asked = self.contents(ui, shown);
            if self.escape.closes_window(ui) {
                asked = Some(GuiPathTextAction::Cancel);
            }
        });
        match open {
            true => asked,
            false => Some(GuiPathTextAction::Cancel),
        }
    }

    /// Take the text of the host when the window opens, or when Format Text replaced it.
    fn follow(&mut self, shown: &GuiPathTextWindow) {
        let revision = shown.controls.revision;
        if !self.is_open || self.revision != revision {
            self.draft = TextDraft::start(&shown.text);
            self.fields = FollowFields::default();
        }
        (self.is_open, self.revision) = (true, revision);
    }

    fn contents(&mut self, ui: &Ui, shown: &GuiPathTextWindow) -> Option<GuiPathTextAction> {
        let mut asked = path_button(ui, shown.picks_path);
        asked = self.fields.draw(ui, shown).or(asked);
        asked = self.format_row(ui, shown).map(as_path_edit).or(asked);
        let typed = text_area(ui, &mut self.draft, TEXT_SIZE);
        asked = typed.map(as_path_edit).or(asked);
        // The sketch gets the text only with Update, thus the window shows its looks before that.
        ui.child_window("##path-text-result")
            .size([TEXT_SIZE[0], RESULT_HEIGHT])
            .build(|| {
                ui.set_window_font_scale(sample_scale(&shown.controls));
                result::formatted(ui, &self.draft.shown, 1.0);
            });
        asked = answers(ui, self.draft.buffer.trim().is_empty()).or(asked);
        asked = self.fields.notice(ui).or(asked);
        let answered = self.letters.questions(ui, &mut self.draft);
        answered.map(as_path_edit).or(asked)
    }

    fn format_row(&mut self, ui: &Ui, shown: &GuiPathTextWindow) -> Option<GuiTextEdit> {
        let edit = choice_list(ui, &shown.font);
        ui.same_line();
        let edit = self.letters.size_field(ui, &shown.controls).or(edit);
        let styles = [
            ("Bold", GuiTextEmphasis::Bold),
            ("Italic", GuiTextEmphasis::Italic),
            ("Underline", GuiTextEmphasis::Underline),
        ];
        let edit = letter_tools::emphasis_boxes(ui, &styles, &mut self.draft).or(edit);
        let own = self.draft.look().color;
        let color = own.unwrap_or(shown.controls.default_color);
        self.letters.color_button(ui, color);
        ui.same_line();
        self.letters.symbol(ui, &mut self.draft).or(edit)
    }
}

/// Larger letters are also larger in the sample, as far as it has room for them.
fn sample_scale(controls: &GuiSketchTextControls) -> f32 {
    let size = controls.units.parse(&controls.size, Dimension::Length);
    let size = size.map_or(USUAL_SIZE_CM, |size| size.value);
    (size / USUAL_SIZE_CM).clamp(SAMPLE_SCALES[0], SAMPLE_SCALES[1]) as f32
}

/// The letters and the lists are the same as in Format Text.
fn as_path_edit(edit: GuiTextEdit) -> GuiPathTextAction {
    match edit {
        GuiTextEdit::Text(text) => GuiPathTextAction::Text(text),
        GuiTextEdit::Choose(id, option) => GuiPathTextAction::Choose(id, option),
        GuiTextEdit::Accept => GuiPathTextAction::Accept,
        GuiTextEdit::Open(_) | GuiTextEdit::Cancel => GuiPathTextAction::Cancel,
    }
}

fn path_button(ui: &Ui, picks: bool) -> Option<GuiPathTextAction> {
    let pressed = ui.push_button("Geometry");
    ui.same_line();
    ui.muted_text(match picks {
        true => "Select a line or an arc",
        false => "1 selected",
    });
    pressed.then_some(GuiPathTextAction::PickPath)
}

/// A text without letters cannot go into the sketch.
fn answers(ui: &Ui, is_blank: bool) -> Option<GuiPathTextAction> {
    let disabled = ui.begin_disabled(is_blank);
    let updated = ui.push_button("Update");
    ui.same_line();
    let accepted = ui.push_button("OK");
    drop(disabled);
    ui.same_line();
    let cancelled = ui.push_button("Cancel");
    match (updated, accepted, cancelled) {
        (true, ..) => Some(GuiPathTextAction::Update),
        (_, true, _) => Some(GuiPathTextAction::Accept),
        (.., true) => Some(GuiPathTextAction::Cancel),
        _ => None,
    }
}
