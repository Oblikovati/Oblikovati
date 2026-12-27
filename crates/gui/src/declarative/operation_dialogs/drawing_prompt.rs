// SPDX-License-Identifier: GPL-2.0-only
//! Questions of the drawing commands before they change something that the user cannot see (#4434).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// Why a drawing command waits for the user.
///
/// # Example
/// ```
/// use oblikovati_gui::GuiDrawingPrompt;
/// let prompt = GuiDrawingPrompt::SaveSource { model: "Bracket".into() };
/// assert_eq!(prompt.title(), "Save Source Document");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiDrawingPrompt {
    /// The model of a new view was never saved, and a drawing finds its model by the file.
    SaveSource { model: String },
    /// The changed view gives its orientation to these views.
    DependentViews { views: Vec<String> },
}

impl GuiDrawingPrompt {
    /// The title of the dialog.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiDrawingPrompt;
    /// let prompt = GuiDrawingPrompt::DependentViews { views: vec!["B".into()] };
    /// assert_eq!(prompt.title(), "Dependent Views");
    /// ```
    pub const fn title(&self) -> &'static str {
        match self {
            Self::SaveSource { .. } => "Save Source Document",
            Self::DependentViews { .. } => "Dependent Views",
        }
    }

    const fn accept_label(&self) -> &'static str {
        match self {
            Self::SaveSource { .. } => "Save",
            Self::DependentViews { .. } => "OK",
        }
    }

    fn lines(&self) -> Vec<String> {
        match self {
            Self::SaveSource { model } => vec![format!(
                "The document {model} must be saved before you can place a view of it."
            )],
            Self::DependentViews { views } => {
                let heading = "This change also updates the dependent views:".to_owned();
                let names = views.iter().map(|name| format!("  {name}"));
                std::iter::once(heading).chain(names).collect()
            }
        }
    }
}

/// The question that the window shows now.
#[derive(Default)]
pub(crate) struct DrawingPromptUi {
    shown: Option<GuiDrawingPrompt>,
}

impl DrawingPromptUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let is_new = self.shown != state.drawing_prompt;
        self.shown.clone_from(&state.drawing_prompt);
        let Some(prompt) = &self.shown else {
            return;
        };
        draw_prompt_modal(ui, prompt, is_new, actions);
    }
}

fn draw_prompt_modal(
    ui: &Ui,
    prompt: &GuiDrawingPrompt,
    is_new: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    let title = prompt.title();
    if is_new {
        ui.open_popup(title);
    }
    let config = ui.modal_popup_config(title).always_auto_resize(true);
    let Some(_modal) = config.begin_popup() else {
        return;
    };
    crate::accessibility::record_dialog(ui, title);
    if let Some(accepted) = answer(ui, prompt) {
        ui.close_current_popup();
        actions.push(GuiShellAction::AnswerDrawingPrompt(accepted));
    }
}

/// True for the button that accepts, and false for Cancel.
fn answer(ui: &Ui, prompt: &GuiDrawingPrompt) -> Option<bool> {
    for line in prompt.lines() {
        ui.plain_text(&line);
    }
    ui.spacing();
    let accepted = crate::widget_abi::button(ui, prompt.accept_label(), [0.; 2]);
    ui.same_line();
    let cancelled = crate::widget_abi::button(ui, "Cancel", [0.; 2]);
    (accepted || cancelled).then_some(accepted)
}
