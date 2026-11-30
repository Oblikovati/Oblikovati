// SPDX-License-Identifier: GPL-2.0-only
//! Application Options -> Prompts section for inspecting and restoring suppressed prompts.
use crate::GuiShellAction;
use imgui::Ui;

/// Stable identifier for a suppressible application prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GuiPromptId {
    ScaleDimRelax,
    ScaleGeomRemove,
    StretchDimRelax,
    StretchGeomRemove,
}

/// Prompt display mode shown in Application Options -> Prompts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiPromptMode {
    #[default]
    AlwaysPrompt,
    NextSession,
    OncePerOperation,
    NeverPrompt,
}

impl GuiPromptMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::AlwaysPrompt => "Always Prompt",
            Self::NextSession => "Next Session",
            Self::OncePerOperation => "Prompt only once per operation",
            Self::NeverPrompt => "Never Prompt",
        }
    }
}

/// One prompt entry displayed in Application Options -> Prompts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiPromptRow {
    pub id: GuiPromptId,
    pub message: &'static str,
    pub response: Option<bool>,
    pub prompt_mode: GuiPromptMode,
    pub once_per_operation_allowed: bool,
    pub permanent_suppression_allowed: bool,
}

#[derive(Default)]
pub(crate) struct PromptsOptionsDraft {
    search: String,
    overrides: Vec<(GuiPromptId, GuiPromptMode)>,
}

impl PromptsOptionsDraft {
    pub(crate) fn clear(&mut self) {
        self.search.clear();
        self.overrides.clear();
    }

    pub(crate) fn has_changes(&self, rows: &[GuiPromptRow]) -> bool {
        self.overrides.iter().any(|(id, mode)| {
            rows.iter()
                .find(|row| row.id == *id)
                .is_some_and(|row| row.prompt_mode != *mode)
        })
    }

    pub(crate) fn apply(&mut self, rows: &[GuiPromptRow], actions: &mut Vec<GuiShellAction>) {
        for (id, mode) in std::mem::take(&mut self.overrides) {
            if rows
                .iter()
                .find(|row| row.id == id)
                .is_some_and(|row| row.prompt_mode != mode)
            {
                actions.push(GuiShellAction::SetPromptMode { id, mode });
            }
        }
    }

    pub(crate) fn draw(&mut self, ui: &Ui, rows: &[GuiPromptRow]) {
        if rows.is_empty() {
            return;
        }
        ui.separator();
        ui.text("Prompts");
        ui.set_next_item_width(200.0);
        ui.input_text("Search##prompts-search", &mut self.search)
            .build();
        let needle = self.search.trim().to_ascii_lowercase();
        for row in rows {
            if !needle.is_empty() && !row.message.to_ascii_lowercase().contains(&needle) {
                continue;
            }
            let effective = self.effective_mode(row);
            let response = match row.response {
                Some(true) => "Yes",
                Some(false) => "No",
                None => "",
            };
            ui.text(format!(
                "{} | {} | {}",
                row.message,
                response,
                effective.label()
            ));
            let popup_id = format!("##prompt-mode-{:?}", row.id);
            if ui.is_item_clicked_with_button(imgui::MouseButton::Right) {
                ui.open_popup(&popup_id);
            }
            if let Some(_popup) = ui.begin_popup(&popup_id) {
                if ui.menu_item("Always Prompt") {
                    self.set_override(row.id, GuiPromptMode::AlwaysPrompt);
                }
                if ui.menu_item("Next Session") {
                    self.set_override(row.id, GuiPromptMode::NextSession);
                }
                let _once = (!row.once_per_operation_allowed).then(|| ui.begin_disabled(true));
                if ui.menu_item("Prompt only once per operation") && row.once_per_operation_allowed
                {
                    self.set_override(row.id, GuiPromptMode::OncePerOperation);
                }
                drop(_once);
                let _perm = (!row.permanent_suppression_allowed).then(|| ui.begin_disabled(true));
                if ui.menu_item("Never Prompt") && row.permanent_suppression_allowed {
                    self.set_override(row.id, GuiPromptMode::NeverPrompt);
                }
            }
        }
    }

    fn effective_mode(&self, row: &GuiPromptRow) -> GuiPromptMode {
        self.overrides
            .iter()
            .find(|(id, _)| *id == row.id)
            .map_or(row.prompt_mode, |(_, mode)| *mode)
    }

    fn set_override(&mut self, id: GuiPromptId, mode: GuiPromptMode) {
        if let Some(entry) = self.overrides.iter_mut().find(|(k, _)| *k == id) {
            entry.1 = mode;
        } else {
            self.overrides.push((id, mode));
        }
    }
}
