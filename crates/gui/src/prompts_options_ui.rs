// SPDX-License-Identifier: GPL-2.0-only
//! Application Options -> Prompts section for inspecting and restoring suppressed prompts.
use crate::GuiShellAction;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::prompt_frequency::question_permits;
use crate::widget_abi::begin_table_with_sizing;
use imgui::{MouseButton, TableFlags, Ui};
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
        self.prompt_table(ui, accepted);
    }

    fn is_listed(&self, prompt: ApplicationPrompt) -> bool {
        let needle = self.search.trim().to_ascii_lowercase();
        prompt_name(prompt).to_ascii_lowercase().contains(&needle)
    }

    /// The columns: the name, the answer that a suppressed prompt gives, and how often it comes.
    fn prompt_table(&mut self, ui: &Ui, accepted: PromptPreferences) {
        let columns = ["Message", "Response", "Prompt"];
        let flags = TableFlags::SIZING_STRETCH_PROP;
        let table = begin_table_with_sizing(ui, "##prompts", columns.len(), flags, [0.; 2], 0.);
        let Some(_table) = table else {
            return;
        };
        for title in columns {
            ui.table_next_column();
            ui.colored_text(crate::theme::text_secondary(ui), title);
        }
        for prompt in ApplicationPrompt::ALL {
            if self.is_listed(prompt) {
                self.prompt_row(ui, prompt, accepted);
            }
        }
    }

    fn prompt_row(&mut self, ui: &Ui, prompt: ApplicationPrompt, accepted: PromptPreferences) {
        let shown = self.frequency(prompt, accepted);
        ui.table_next_column();
        ui.plain_text(prompt_name(prompt));
        ui.table_next_column();
        if shown.suppressed() {
            ui.plain_text(response(prompt));
        }
        ui.table_next_column();
        let menu = format!("##prompt-menu-{prompt:?}");
        let opens = ui.push_button(format!("{}##prompt-{prompt:?}", cell_text(shown)));
        if opens || ui.is_item_clicked_with_button(MouseButton::Right) {
            ui.open_popup(&menu);
        }
        self.frequency_menu(ui, (prompt, shown), &menu);
    }

    fn frequency_menu(
        &mut self,
        ui: &Ui,
        (prompt, shown): (ApplicationPrompt, PromptFrequency),
        menu: &str,
    ) {
        let Some(_menu) = ui.popup_menu(menu) else {
            return;
        };
        for frequency in PromptFrequency::ALL {
            let row = ui.menu_row_config(menu_text(frequency));
            let row = row.enabled(question_permits(prompt, frequency));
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

/// The text in the column Prompt.
const fn cell_text(frequency: PromptFrequency) -> &'static str {
    match frequency {
        PromptFrequency::AlwaysShow => "Always Prompt",
        PromptFrequency::OncePerOperation => "Once per Operation",
        PromptFrequency::SuppressForSession => "Next Session",
        PromptFrequency::SuppressPermanently => "Never Prompt",
    }
}

const fn menu_text(frequency: PromptFrequency) -> &'static str {
    match frequency {
        PromptFrequency::AlwaysShow => "Always Prompt",
        PromptFrequency::OncePerOperation => "Prompt only once per operation",
        PromptFrequency::SuppressForSession => "Do not show this message again this session",
        PromptFrequency::SuppressPermanently => "Do not show this message again ever",
    }
}

/// The answer of a suppressed prompt. Move answers the question about the constraints with Yes, and
/// the other commands answer it with No, thus that row tells both.
const fn response(prompt: ApplicationPrompt) -> &'static str {
    match prompt {
        ApplicationPrompt::RelaxSketchDimensions => "No",
        ApplicationPrompt::RemoveSketchConstraintsOnMove => "Yes in Move, No in other commands",
        _ => "",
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

    /// Scenario scale-28: the row of a question that the user suppressed for this session.
    #[test]
    fn a_suppressed_question_shows_its_response_and_its_next_time() {
        let prompt = ApplicationPrompt::RelaxSketchDimensions;
        assert_eq!(response(prompt), "No");
        assert_eq!(
            cell_text(PromptFrequency::SuppressForSession),
            "Next Session"
        );
        let permitted = PromptFrequency::ALL.map(|it| question_permits(prompt, it));
        assert_eq!(permitted, [true, false, true, false]);
        let other = ApplicationPrompt::SaveChanges;
        assert!(question_permits(
            other,
            PromptFrequency::SuppressPermanently
        ));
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
