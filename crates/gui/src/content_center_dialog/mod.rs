// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Place feature from Content Center dialog with Quick search, Advanced, and Categories.
mod modals;
mod types;
pub use types::{
    GuiContentCenterAction, GuiContentCenterCatalog, GuiContentCenterCategory,
    GuiContentCenterFamily, GuiContentCenterLookFor,
};

use crate::{
    GuiCommandState, GuiShellAction, application::document_creation::workspaces::WorkspaceArea,
    dockable_window::DockableWindow, widget_abi,
};
use imgui::{Condition, Ui};
use modals::{AdvancedSearchModal, AdvancedSearchOutcome};

pub(crate) const PLACE_FEATURE_TITLE: &str = "Place feature from Content Center";

#[derive(Default)]
pub(crate) struct ContentCenterFeatureDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    quick_search_open: bool,
    look_for: GuiContentCenterLookFor,
    search_query: String,
    selected_categories: Vec<String>,
    selected_family_id: Option<String>,
    advanced: AdvancedSearchModal,
}

impl DockableWindow for ContentCenterFeatureDialog {}

impl ContentCenterFeatureDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(PLACE_FEATURE_TITLE, &self.dock)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, _actions: &mut Vec<GuiShellAction>) {
        let Some(document) = state.document else {
            return;
        };
        self.document = Some(document);
        self.quick_search_open = false;
        self.look_for = GuiContentCenterLookFor::Families;
        self.search_query.clear();
        self.selected_categories.clear();
        self.selected_family_id = None;
        self.advanced.close();
        self.dock.set_open(true);
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        let was_active = self.document.take().is_some() || self.advanced.is_open();
        self.advanced.close();
        self.quick_search_open = false;
        self.selected_family_id = None;
        self.dock.set_open(false);
        if was_active {
            actions.push(GuiShellAction::ContentCenterFeature(
                GuiContentCenterAction::Clear,
            ));
        }
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() {
            return;
        }
        if self.document != state.document || !GuiContentCenterAction::Open.enabled(state) {
            self.close(actions);
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() || !self.dock.is_open() {
            return;
        }
        let mut open = self.dock.is_open();
        let mut close_requested = false;
        let window = Self::dockable_window(ui, PLACE_FEATURE_TITLE, &mut open)
            .size([460., 360.], Condition::FirstUseEver)
            .position([area.left + 40., area.top + 40.], Condition::FirstUseEver);
        window.build(|| {
            self.draw_body(ui, state, &mut close_requested);
        });
        if !open || close_requested {
            self.close(actions);
        }
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState, close_requested: &mut bool) {
        let catalog = &state.content_center_catalog;
        ui.selectable_config("Search results")
            .selected(true)
            .size([140., 0.])
            .build();
        ui.same_line_with_spacing(0., 8.);
        if widget_abi::button(ui, "Quick search", [104., 24.]) {
            self.quick_search_open = !self.quick_search_open;
        }

        if self.quick_search_open {
            self.draw_quick_search_controls(ui);
        }

        match self.advanced.draw(ui, catalog) {
            AdvancedSearchOutcome::Pending => {}
            AdvancedSearchOutcome::Accepted {
                look_for,
                query,
                selected_categories,
            } => {
                self.look_for = look_for;
                self.search_query = query;
                self.selected_categories = selected_categories;
            }
            AdvancedSearchOutcome::Cancelled => {}
        }

        ui.separator();
        let matches =
            catalog.matching_families(self.look_for, &self.search_query, &self.selected_categories);
        if self
            .selected_family_id
            .as_deref()
            .is_some_and(|selected| !matches.iter().any(|family| family.id == selected))
        {
            self.selected_family_id = None;
        }

        ui.child_window("##cc-results-list")
            .size([0., 160.])
            .border(true)
            .build(|| {
                for family in &matches {
                    let is_selected = self.selected_family_id.as_deref() == Some(&family.id);
                    if ui
                        .selectable_config(&family.name)
                        .selected(is_selected)
                        .build()
                    {
                        self.selected_family_id = Some(family.id.clone());
                    }
                }
            });

        ui.text(format!("{} items", matches.len()));
        ui.separator();

        let can_ok = self.selected_family_id.is_some() && !matches.is_empty();
        let ok = {
            let _disabled = (!can_ok).then(|| ui.begin_disabled(true));
            widget_abi::button(ui, "OK", [72., 28.])
        };
        ui.same_line_with_spacing(0., 8.);
        let cancel = widget_abi::button(ui, "Cancel", [72., 28.])
            || (!self.advanced.is_open()
                && ui.is_window_focused()
                && ui.is_key_pressed_no_repeat(imgui::Key::Escape));
        if ok && can_ok {
            *close_requested = true;
        }
        if cancel {
            *close_requested = true;
        }
    }

    fn draw_quick_search_controls(&mut self, ui: &Ui) {
        ui.separator();
        crate::theme::property_label(ui, "Look For");
        ui.set_next_item_width(150.);
        if let Some(_combo) = ui.begin_combo("##cc-quick-look-for", self.look_for.label()) {
            for option in GuiContentCenterLookFor::ALL {
                if ui
                    .selectable_config(option.label())
                    .selected(self.look_for == option)
                    .build()
                {
                    self.look_for = option;
                }
            }
        }
        ui.same_line_with_spacing(0., 8.);
        if widget_abi::button(ui, "Advanced", [84., 24.]) {
            self.advanced
                .open(self.look_for, &self.search_query, &self.selected_categories);
        }
        ui.set_next_item_width(240.);
        ui.input_text("##cc-quick-search-query", &mut self.search_query)
            .hint("Search")
            .build();
    }
}
