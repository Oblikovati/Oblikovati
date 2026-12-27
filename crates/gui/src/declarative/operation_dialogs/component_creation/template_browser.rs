// SPDX-License-Identifier: GPL-2.0-only
//! The Open Template window: the templates of each folder as tiles.

use super::draft::ComponentDraft;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiTemplateFolder, GuiTemplateUnits};
use imgui::Ui;

const WINDOW: &str = "Open Template";
const TILES: [f32; 2] = [440., 200.];
/// All templates are in the first tab, thus a template outside the unit folders is not hidden.
const TABS: [(&str, Option<GuiTemplateFolder>); 3] = [
    ("Default", None),
    (
        "English",
        Some(GuiTemplateFolder::Units(GuiTemplateUnits::Inch)),
    ),
    (
        "Metric",
        Some(GuiTemplateFolder::Units(GuiTemplateUnits::Metric)),
    ),
];

#[derive(Default)]
pub(super) struct TemplateBrowser {
    opening: bool,
    chosen: Option<usize>,
}

impl TemplateBrowser {
    pub(super) fn open(&mut self) {
        self.opening = true;
        self.chosen = None;
    }

    pub(super) fn draw(&mut self, ui: &Ui, draft: &mut ComponentDraft) {
        if std::mem::take(&mut self.opening) {
            ui.open_popup(WINDOW);
        }
        let popup = ui.modal_popup_config(WINDOW);
        let Some(_window) = popup.always_auto_resize(true).begin_popup() else {
            return;
        };
        crate::accessibility::record_dialog(ui, WINDOW);
        if let Some(_tabs) = ui.tab_bar("##component-template-folders") {
            for (label, folder) in TABS {
                if let Some(_tab) = ui.page_tab(label) {
                    self.tiles(ui, draft, folder);
                }
            }
        }
        self.buttons(ui, draft);
    }

    fn tiles(&mut self, ui: &Ui, draft: &ComponentDraft, folder: Option<GuiTemplateFolder>) {
        let shown: Vec<_> = draft
            .templates
            .iter()
            .enumerate()
            .filter(|(_, it)| folder.is_none_or(|f| it.folder == f))
            .collect();
        // A chosen tile of a different tab is not visible, thus it is not chosen here.
        self.chosen = self.chosen.filter(|c| shown.iter().any(|(i, _)| i == c));
        ui.child_window("##component-template-tiles")
            .size(TILES)
            .border(true)
            .build(|| self.draw_tile_list(ui, &shown));
    }

    fn draw_tile_list(&mut self, ui: &Ui, shown: &[(usize, &crate::GuiComponentTemplate)]) {
        if shown.is_empty() {
            ui.plain_text("This folder has no component templates.");
        }
        for &(index, template) in shown {
            let _id = ui.push_id_usize(index);
            if ui
                .choice_row_config(&template.title)
                .selected(self.chosen == Some(index))
                .build()
            {
                self.chosen = Some(index);
            }
        }
    }

    fn buttons(&self, ui: &Ui, draft: &mut ComponentDraft) {
        let disabled = ui.begin_disabled(self.chosen.is_none());
        let accepted = crate::widget_abi::button(ui, "OK", [84., 0.]);
        drop(disabled);
        ui.same_line();
        let cancelled = super::button(ui, "Cancel");
        if let Some(index) = self.chosen.filter(|_| accepted) {
            draft.choose_template(index);
        }
        if accepted || cancelled {
            ui.close_current_popup();
        }
    }
}
