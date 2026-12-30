// SPDX-License-Identifier: GPL-2.0-only
//! The list in a prompt that says how often the prompt comes back.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency};

/// Wide enough for the longest choice: a clipped choice cannot be read or matched.
const LIST_WIDTH: f32 = 280.;

/// Draw the list of `prompt`, and give the action when a person chose a different frequency.
///
/// Example: `actions.extend(frequency_list(ui, state, ApplicationPrompt::SaveChanges))`.
pub(crate) fn frequency_list(
    ui: &Ui,
    state: &GuiCommandState,
    prompt: ApplicationPrompt,
) -> Option<GuiShellAction> {
    let current = state.prompts.frequency(prompt);
    let rows = PromptFrequency::ALL.map(PromptFrequency::label);
    let mut chosen = PromptFrequency::ALL.iter().position(|it| *it == current)?;
    ui.set_next_item_width(LIST_WIDTH);
    let list = ui.drop_list(format!("##frequency-{prompt:?}"), current.label());
    let changed = list.name("Show this message").choose(&mut chosen, &rows);
    changed.then(|| GuiShellAction::SetPromptFrequency {
        prompt,
        frequency: PromptFrequency::ALL[chosen],
    })
}

/// The frequency that a person chose in an open prompt; it counts only when the answer is OK.
#[derive(Default)]
pub(crate) struct WaitingFrequency(PromptFrequency);

impl WaitingFrequency {
    /// Start with the frequency in use when the prompt opens.
    ///
    /// Example: `WaitingFrequency::of(state, ApplicationPrompt::SuppressComponent)`.
    pub(crate) fn of(state: &GuiCommandState, prompt: ApplicationPrompt) -> Self {
        Self(state.prompts.frequency(prompt))
    }

    /// Draw the list of the choices; a choice changes only this value.
    pub(crate) fn draw(&mut self, ui: &Ui, prompt: ApplicationPrompt) {
        let shown = self.0.label();
        let list = ui.drop_list(format!("##waiting-{prompt:?}"), shown);
        let Some(_list) = list.name(shown).open() else {
            return;
        };
        for frequency in PromptFrequency::ALL {
            let row = ui.choice_row_config(frequency.label());
            if row.selected(frequency == self.0).build() {
                self.0 = frequency;
            }
        }
    }

    /// The change to keep after OK; `None` when the frequency is the one in use.
    pub(crate) fn accepted(
        &self,
        state: &GuiCommandState,
        prompt: ApplicationPrompt,
    ) -> Option<GuiShellAction> {
        let frequency = self.0;
        (frequency != state.prompts.frequency(prompt))
            .then_some(GuiShellAction::SetPromptFrequency { prompt, frequency })
    }
}
