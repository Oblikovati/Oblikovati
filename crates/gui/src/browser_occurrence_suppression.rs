// SPDX-License-Identifier: GPL-2.0-only
//! Modal notice shown before suppressing or restoring an assembly occurrence.
use crate::{GuiBrowserChoice, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::application_prompts::PromptFrequency;

pub(crate) const TITLE: &str = "Suppression";
const WARNING_COLOR: [f32; 4] = [0.96, 0.78, 0.18, 1.0];
const PRIMARY_BTN: [f32; 4] = [0.16, 0.45, 0.85, 1.0];
const PRIMARY_BTN_HOVER: [f32; 4] = [0.22, 0.53, 0.92, 1.0];
const PRIMARY_BTN_ACTIVE: [f32; 4] = [0.13, 0.38, 0.76, 1.0];

#[derive(Clone, Debug)]
struct PendingSuppression {
    document: u64,
    path: Vec<(u64, u64, usize)>,
    suppressed: bool,
}

#[derive(Debug, Default)]
pub(crate) struct OccurrenceSuppressionNotice {
    pending: Option<PendingSuppression>,
    popup_opened: bool,
    frequency: PromptFrequency,
}

impl OccurrenceSuppressionNotice {
    pub(crate) fn request(
        &mut self,
        document: u64,
        path: Vec<(u64, u64, usize)>,
        suppressed: bool,
    ) {
        self.pending = Some(PendingSuppression {
            document,
            path,
            suppressed,
        });
        self.popup_opened = false;
        self.frequency = PromptFrequency::AlwaysShow;
    }

    pub(crate) fn needs_frame(&self) -> bool {
        self.pending.is_some() && !self.popup_opened
    }

    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        let stale = state.browser.is_none()
            || self
                .pending
                .as_ref()
                .is_some_and(|pending| Some(pending.document) != state.document);
        if stale {
            self.pending = None;
            self.popup_opened = false;
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        document: Option<u64>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(pending_doc) = self.pending.as_ref().map(|item| item.document) else {
            self.popup_opened = false;
            return;
        };
        if Some(pending_doc) != document {
            self.pending = None;
            self.popup_opened = false;
            return;
        }
        if !self.popup_opened {
            ui.open_popup(TITLE);
            self.popup_opened = true;
        }
        let Some(_modal) = ui
            .modal_popup_config(TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return;
        };
        crate::accessibility::record_dialog(ui, TITLE);
        ui.text_colored(WARNING_COLOR, "!");
        ui.same_line();
        ui.text("Important!");
        ui.spacing();
        ui.text("Suppressed components do not participate in the Bill of Materials.");
        ui.spacing();
        ui.text_disabled("Learn More");
        ui.separator();
        ui.set_next_item_width(240.0);
        if let Some(_combo) = ui.begin_combo(
            "##suppression-prompt-frequency",
            frequency_label(self.frequency),
        ) {
            for choice in PromptFrequency::ALL {
                let selected = choice == self.frequency;
                let label = frequency_label(choice);
                if ui.selectable_config(label).selected(selected).build() {
                    self.frequency = choice;
                }
                crate::accessibility::record_list_item(ui, label, true);
            }
        }
        crate::accessibility::record_list_item(ui, frequency_label(self.frequency), true);
        ui.spacing();
        let _btn = ui.push_style_color(imgui::StyleColor::Button, PRIMARY_BTN);
        let _hover = ui.push_style_color(imgui::StyleColor::ButtonHovered, PRIMARY_BTN_HOVER);
        let _active = ui.push_style_color(imgui::StyleColor::ButtonActive, PRIMARY_BTN_ACTIVE);
        let accepted = crate::accessibility::button(ui, "OK", [80.0, 0.0], true);
        if accepted {
            if let Some(pending) = self.pending.take() {
                actions.push(GuiShellAction::BrowserChoice {
                    document: pending.document,
                    choice: GuiBrowserChoice::SetOccurrenceSuppressed {
                        path: pending.path,
                        suppressed: pending.suppressed,
                    },
                });
            }
            self.popup_opened = false;
            ui.close_current_popup();
        }
    }
}

fn frequency_label(frequency: PromptFrequency) -> &'static str {
    match frequency {
        PromptFrequency::AlwaysShow => "Always show this message",
        PromptFrequency::OncePerOperation => "Show once per operation",
        PromptFrequency::SuppressForSession => "Suppress for this session",
        PromptFrequency::SuppressPermanently => "Suppress permanently",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_sets_pending_and_document_switch_clears_it() {
        let mut notice = OccurrenceSuppressionNotice::default();
        assert!(!notice.needs_frame());
        notice.request(1, vec![(10, 1, 0)], true);
        assert!(notice.needs_frame());
        let state = GuiCommandState {
            document: Some(2),
            ..Default::default()
        };
        notice.sync_before_docking(&state);
        assert!(!notice.needs_frame());
        assert!(notice.pending.is_none());
    }
}
