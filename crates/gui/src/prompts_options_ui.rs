// SPDX-License-Identifier: GPL-2.0-only
//! Application Options -> Prompts section for inspecting and restoring suppressed prompts.
use crate::GuiShellAction;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_foundation::{ApplicationPrompt, PromptFrequency, PromptPreferences};

const SEARCH_WIDTH: f32 = 200.;

/// Frequencies that the user chose and did not apply yet.
#[derive(Default)]
pub(crate) struct PromptsOptionsDraft {
    search: String,
    chosen: Vec<(ApplicationPrompt, PromptFrequency)>,
}

impl PromptsOptionsDraft {
    pub(crate) fn clear(&mut self) {
        self.search.clear();
        self.chosen.clear();
    }

    pub(crate) fn has_changes(&self, accepted: PromptPreferences) -> bool {
        let mut chosen = self.chosen.iter();
        chosen.any(|(prompt, frequency)| accepted.frequency(*prompt) != *frequency)
    }

    pub(crate) fn apply(&mut self, accepted: PromptPreferences, actions: &mut Vec<GuiShellAction>) {
        let chosen = std::mem::take(&mut self.chosen).into_iter();
        let changed = chosen.filter(|(prompt, it)| accepted.frequency(*prompt) != *it);
        actions.extend(
            changed.map(|(prompt, frequency)| GuiShellAction::SetPromptFrequency {
                prompt,
                frequency,
            }),
        );
    }

    pub(crate) fn draw(&mut self, ui: &Ui, accepted: PromptPreferences) {
        ui.separator();
        {
            let _semi = crate::ui_scale::ui_semibold_font(ui);
            ui.plain_text("Prompts");
        }
        ui.set_next_item_width(SEARCH_WIDTH);
        ui.input_text("Search##prompts-search", &mut self.search)
            .build();
        ui.tell_field("Search", &self.search);
        for prompt in ApplicationPrompt::ALL {
            if self.is_listed(prompt) {
                self.frequency_row(ui, prompt, accepted);
            }
        }
    }

    fn is_listed(&self, prompt: ApplicationPrompt) -> bool {
        let needle = self.search.trim().to_ascii_lowercase();
        prompt_name(prompt).to_ascii_lowercase().contains(&needle)
    }

    fn frequency_row(&mut self, ui: &Ui, prompt: ApplicationPrompt, accepted: PromptPreferences) {
        let shown = self.frequency(prompt, accepted);
        crate::theme::property_label(ui, prompt_name(prompt));
        let Some(_list) = ui
            .drop_list(format!("##prompt-{prompt:?}"), shown.label())
            .open()
        else {
            return;
        };
        for frequency in PromptFrequency::ALL {
            let row = ui.choice_row_config(frequency.label());
            if row.selected(frequency == shown).build() {
                self.choose(prompt, frequency);
            }
        }
    }

    fn frequency(&self, prompt: ApplicationPrompt, accepted: PromptPreferences) -> PromptFrequency {
        let chosen = self.chosen.iter().find(|(row, _)| *row == prompt);
        chosen.map_or(accepted.frequency(prompt), |(_, frequency)| *frequency)
    }

    fn choose(&mut self, prompt: ApplicationPrompt, frequency: PromptFrequency) {
        self.chosen.retain(|(row, _)| *row != prompt);
        self.chosen.push((prompt, frequency));
    }
}

const fn prompt_name(prompt: ApplicationPrompt) -> &'static str {
    match prompt {
        ApplicationPrompt::SaveChanges => "Save changes at close",
        ApplicationPrompt::ExitEnvironment => "Exit the environment",
        ApplicationPrompt::ExistingSectionView => "Replace a section view",
        ApplicationPrompt::DuplicateSketchConstraint => "Duplicate sketch constraint",
        ApplicationPrompt::OverConstrainedSketch => "Over-constrained sketch",
        ApplicationPrompt::RemoveSketchConstraintsOnMove => "Remove constraints on move",
        ApplicationPrompt::SuppressComponent => "Suppress a component",
        ApplicationPrompt::UpdateCenterOfGravity => "Update the center of gravity",
        ApplicationPrompt::OutdatedComponent => "Component that needs an update",
        ApplicationPrompt::CloseLoop => "Instructions of Close Loop",
        ApplicationPrompt::RelaxSketchDimensions => "Relax dimensions in Scale and Stretch",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_sends_only_the_frequencies_that_differ() {
        let accepted = PromptPreferences::default();
        let mut draft = PromptsOptionsDraft::default();
        draft.choose(ApplicationPrompt::SaveChanges, PromptFrequency::AlwaysShow);
        assert!(!draft.has_changes(accepted));
        let prompt = ApplicationPrompt::ExitEnvironment;
        draft.choose(prompt, PromptFrequency::OncePerOperation);
        draft.choose(prompt, PromptFrequency::SuppressPermanently);
        assert!(draft.has_changes(accepted));
        let mut actions = Vec::new();
        draft.apply(accepted, &mut actions);
        let frequency = PromptFrequency::SuppressPermanently;
        assert_eq!(
            actions,
            [GuiShellAction::SetPromptFrequency { prompt, frequency }]
        );
        assert!(!draft.has_changes(accepted));
    }

    #[test]
    fn the_search_finds_a_prompt_by_a_part_of_its_name() {
        let mut draft = PromptsOptionsDraft::default();
        let listed = |draft: &PromptsOptionsDraft| {
            let rows = ApplicationPrompt::ALL.into_iter();
            rows.filter(|prompt| draft.is_listed(*prompt)).count()
        };
        assert_eq!(listed(&draft), ApplicationPrompt::ALL.len());
        draft.search = " CONSTRAIN".into();
        assert_eq!(listed(&draft), 3);
        draft.clear();
        assert_eq!(listed(&draft), ApplicationPrompt::ALL.len());
    }
}
