// SPDX-License-Identifier: GPL-2.0-only
//! A message about the sheet that the user must confirm, for example that a sketch has no closed
//! profile (#4434).

use crate::accessible_controls::AccessibleControls;
use crate::declarative::prompt_frequency::WaitingFrequency;
use crate::widget_abi::button;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::ApplicationPrompt;

const CENTER_PROMPT: ApplicationPrompt = ApplicationPrompt::UpdateCenterOfGravity;

/// The title of the message about a component whose changed parameters wait for an update.
pub const OUTDATED_COMPONENT_TITLE: &str = "Component Update";

/// The title of the question before the picked surfaces and curves go away.
pub const DELETE_ACTIVE_TITLE: &str = "Delete Active";
/// The title of the question before all objects of the part go away.
pub const DELETE_MODEL_TITLE: &str = "Delete Model";
/// The title of the question before the unused objects of the part go away.
pub const CLEAN_UP_TITLE: &str = "Clean Up";
/// The title of the question before the selected layers go away with their bodies.
pub const DELETE_LAYERS_TITLE: &str = "Delete Layers Folders and Contents";
/// The title of the question before the pictures of the construction planes go away.
pub const DELETE_CANVASES_TITLE: &str = "Delete Canvases";
/// The title of the question before the lights of the user go away.
pub const DELETE_LIGHTS_TITLE: &str = "Delete All Lights";
/// The title of the question before a saved state replaces a document with unsaved changes.
pub const OPEN_CHECKPOINT_TITLE: &str = "Open Checkpoint";
/// The title of the question before the options of the tools and the answers to the questions go
/// back to their first values.
pub const FACTORY_RESET_TITLE: &str = "Factory Reset";
/// The title of the question before all instances of the part become independent.
pub const EXPAND_INSTANCES_TITLE: &str = "Expand Instances";

/// The command that runs after OK in the question `title`; `None` for a message, which only closes.
///
/// # Example
/// ```
/// use oblikovati_gui::{DELETE_MODEL_TITLE, notice_command};
/// assert_eq!(notice_command(DELETE_MODEL_TITLE), Some("Edit.DeleteModel.Confirm"));
/// ```
pub fn notice_command(title: &str) -> Option<&'static str> {
    match title {
        DELETE_ACTIVE_TITLE => Some("Edit.DeleteActive.Confirm"),
        DELETE_MODEL_TITLE => Some("Edit.DeleteModel.Confirm"),
        CLEAN_UP_TITLE => Some("Edit.CleanUp.Confirm"),
        DELETE_LAYERS_TITLE => Some("Layers.DeleteWithContents.Confirm"),
        DELETE_CANVASES_TITLE => Some("Edit.DeleteCanvases.Confirm"),
        DELETE_LIGHTS_TITLE => Some("View.DeleteAllLights.Confirm"),
        OPEN_CHECKPOINT_TITLE => Some("File.Checkpoint.Confirm"),
        FACTORY_RESET_TITLE => Some("Tools.FactoryReset.Confirm"),
        EXPAND_INSTANCES_TITLE => Some("Edit.ExpandInstances.Confirm"),
        _ => None,
    }
}

/// The preference that can keep the message away; the other messages always open.
fn prompt_of(title: &str) -> Option<ApplicationPrompt> {
    match title {
        "Center of Gravity" => Some(CENTER_PROMPT),
        OUTDATED_COMPONENT_TITLE => Some(ApplicationPrompt::OutdatedComponent),
        _ => None,
    }
}

/// The title of the tip about the geometry that a sweep needs.
pub const SWEEP_TIP_TITLE: &str = "Create Sweep";
/// The title of the tip about the geometry that a loft needs.
pub const LOFT_TIP_TITLE: &str = "Create Loft";

/// What the button Help of the message `title` shows; `None` for a message without this button.
///
/// # Example
/// ```
/// use oblikovati_gui::{SWEEP_TIP_TITLE, notice_help};
/// assert!(notice_help(SWEEP_TIP_TITLE).is_some_and(|text| text.contains("sketch")));
/// assert_eq!(notice_help("Bolt"), None);
/// ```
pub fn notice_help(title: &str) -> Option<&'static str> {
    match title {
        SWEEP_TIP_TITLE => Some(
            "1. Draw a closed profile in a sketch and finish the sketch.\n\
             2. Draw the path in a second sketch on a plane that crosses the profile.\n\
             3. Start Sweep again, and select the profile and then the path.",
        ),
        LOFT_TIP_TITLE => Some(
            "1. Draw a closed profile in a sketch and finish the sketch.\n\
             2. Draw a second profile in a sketch on a different plane.\n\
             3. Start Loft again, and select the sections in their order.",
        ),
        _ => None,
    }
}

#[derive(Default)]
pub(crate) struct SheetNoticeUi {
    shows_help: bool,
    /// The title of the open message; a second message can have a different one.
    open: Option<&'static str>,
    frequency: WaitingFrequency,
}

fn draw_question(ui: &Ui, command: &'static str, actions: &mut Vec<GuiShellAction>) {
    if button(ui, "OK", [0.; 2]) {
        actions.push(GuiShellAction::CloseSheetNotice);
        actions.push(GuiShellAction::Command(command));
    }
    ui.same_line();
    if button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        actions.push(GuiShellAction::CloseSheetNotice);
    }
}

fn frequency_of(title: &str, state: &GuiCommandState) -> WaitingFrequency {
    prompt_of(title).map_or_else(Default::default, |prompt| {
        WaitingFrequency::of(state, prompt)
    })
}

impl SheetNoticeUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let asked = state.sheet_notice.as_ref().map(|notice| notice.title);
        if let Some(title) = asked.filter(|_| asked != self.open) {
            self.start(ui, title, state);
        }
        let Some(title) = asked.or(self.open) else {
            return;
        };
        self.open = asked;
        let config = ui.modal_popup_config(title).always_auto_resize(true);
        if let Some(_notice) = config.begin_popup() {
            self.draw_notice_body(ui, title, state, actions);
        }
    }

    fn start(&mut self, ui: &Ui, title: &str, state: &GuiCommandState) {
        self.frequency = frequency_of(title, state);
        self.shows_help = false;
        ui.open_popup(title);
    }

    fn draw_notice_body(
        &mut self,
        ui: &Ui,
        title: &str,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(notice) = &state.sheet_notice else {
            return ui.close_current_popup();
        };
        crate::declarative::accessible_values::record_modal(ui, title);
        ui.plain_text(&notice.text);
        match (title, notice_command(title)) {
            (_, Some(command)) => draw_question(ui, command, actions),
            ("Center of Gravity", _) => self.draw_center_controls(ui, state, actions),
            _ => self.draw_only_answer(ui, prompt_of(title), (state, notice.answer), actions),
        }
    }

    /// The frequency counts only when the user presses the button, as in the other messages.
    fn draw_only_answer(
        &mut self,
        ui: &Ui,
        prompt: Option<ApplicationPrompt>,
        (state, answer): (&GuiCommandState, &str),
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(prompt) = prompt {
            self.frequency.draw(ui, prompt);
        }
        let is_answered = button(ui, answer, [0.; 2]);
        self.draw_help(ui);
        if is_answered {
            actions.push(GuiShellAction::CloseSheetNotice);
            actions.extend(prompt.and_then(|prompt| self.frequency.accepted(state, prompt)));
        } else if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            actions.push(GuiShellAction::CloseSheetNotice);
        }
    }

    /// The button Help shows the steps below the buttons, and hides them again.
    fn draw_help(&mut self, ui: &Ui) {
        let Some(help) = self.open.and_then(notice_help) else {
            return;
        };
        ui.same_line();
        self.shows_help ^= button(ui, "Help", [0.; 2]);
        if self.shows_help {
            ui.plain_text(help);
        }
    }

    fn draw_center_controls(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.frequency.draw(ui, CENTER_PROMPT);
        if button(ui, "OK", [0.; 2]) {
            actions.push(GuiShellAction::CloseSheetNotice);
            actions.extend(self.frequency.accepted(state, CENTER_PROMPT));
            actions.push(GuiShellAction::Command("View.CenterOfGravity.Confirm"));
        }
        ui.same_line();
        if button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
            actions.push(GuiShellAction::CloseSheetNotice);
        }
    }
}
