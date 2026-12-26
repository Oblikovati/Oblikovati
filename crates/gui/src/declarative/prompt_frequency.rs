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
