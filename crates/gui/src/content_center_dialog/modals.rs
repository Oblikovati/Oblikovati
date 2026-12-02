// SPDX-License-Identifier: GPL-2.0-only
//! Transient Advanced Search and Categories modals for Place feature from Content Center.
use super::types::{GuiContentCenterCatalog, GuiContentCenterLookFor};
use crate::widget_abi;
use imgui::Ui;

pub(super) const ADVANCED_TITLE: &str = "Advanced Search";
pub(super) const CATEGORIES_TITLE: &str = "Categories";

/// Outcome returned when drawing the Advanced Search modal.
pub(super) enum AdvancedSearchOutcome {
    Pending,
    Accepted {
        look_for: GuiContentCenterLookFor,
        query: String,
        selected_categories: Vec<String>,
    },
    Cancelled,
}

#[derive(Default)]
struct CategoriesModal {
    open: bool,
    opening: bool,
    selected_ids: Vec<String>,
}

impl CategoriesModal {
    fn open(&mut self, current: &[String]) {
        self.selected_ids = current.to_vec();
        self.open = true;
        self.opening = true;
    }

    fn close(&mut self) {
        self.open = false;
        self.opening = false;
    }

    fn draw(&mut self, ui: &Ui, catalog: &GuiContentCenterCatalog) -> Option<Vec<String>> {
        if !self.open {
            return None;
        }
        if std::mem::take(&mut self.opening) {
            ui.open_popup(CATEGORIES_TITLE);
        }
        let _popup = ui
            .modal_popup_config(CATEGORIES_TITLE)
            .always_auto_resize(true)
            .begin_popup()?;

        self.selected_ids
            .retain(|id| catalog.categories.iter().any(|cat| &cat.id == id));

        ui.child_window("##cc-categories-list")
            .size([280., 140.])
            .border(true)
            .build(|| {
                for category in &catalog.categories {
                    let mut checked = self.selected_ids.iter().any(|id| id == &category.id);
                    if ui.checkbox(&category.name, &mut checked) {
                        if checked {
                            self.selected_ids.push(category.id.clone());
                        } else {
                            self.selected_ids.retain(|id| id != &category.id);
                        }
                    }
                }
            });

        let active_count = if self.selected_ids.is_empty() {
            catalog.category_count()
        } else {
            self.selected_ids.len()
        };
        ui.text(format!("Searching in {active_count} categories"));
        ui.separator();

        let can_ok = !catalog.categories.is_empty() && !self.selected_ids.is_empty();
        let ok = {
            let _disabled = (!can_ok).then(|| ui.begin_disabled(true));
            widget_abi::button(ui, "OK", [72., 28.])
        };
        ui.same_line_with_spacing(0., 8.);
        let cancel = widget_abi::button(ui, "Cancel", [72., 28.])
            || ui.is_key_pressed_no_repeat(imgui::Key::Escape);
        if ok && can_ok {
            ui.close_current_popup();
            self.close();
            return Some(self.selected_ids.clone());
        }
        if cancel {
            ui.close_current_popup();
            self.close();
        }
        None
    }
}

/// Transient Advanced Search modal launched from Quick Search in Place feature from Content Center.
#[derive(Default)]
pub(super) struct AdvancedSearchModal {
    open: bool,
    opening: bool,
    look_for: GuiContentCenterLookFor,
    query: String,
    selected_categories: Vec<String>,
    categories: CategoriesModal,
}

impl AdvancedSearchModal {
    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    pub(super) fn open(
        &mut self,
        look_for: GuiContentCenterLookFor,
        query: &str,
        selected_categories: &[String],
    ) {
        self.look_for = look_for;
        self.query = query.to_owned();
        self.selected_categories = selected_categories.to_vec();
        self.categories.close();
        self.open = true;
        self.opening = true;
    }

    pub(super) fn close(&mut self) {
        self.open = false;
        self.opening = false;
        self.categories.close();
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        catalog: &GuiContentCenterCatalog,
    ) -> AdvancedSearchOutcome {
        if !self.open {
            return AdvancedSearchOutcome::Pending;
        }
        if std::mem::take(&mut self.opening) {
            ui.open_popup(ADVANCED_TITLE);
        }
        let Some(_popup) = ui
            .modal_popup_config(ADVANCED_TITLE)
            .always_auto_resize(true)
            .begin_popup()
        else {
            return AdvancedSearchOutcome::Pending;
        };

        draw_look_for_combo(ui, "##cc-adv-look-for", 200., &mut self.look_for);

        crate::theme::property_label(ui, "Search For");
        ui.set_next_item_width(200.);
        ui.input_text("##cc-adv-search-for", &mut self.query)
            .build();

        ui.spacing();
        if widget_abi::button(ui, "Categories", [96., 26.]) {
            self.categories.open(&self.selected_categories);
        }

        if let Some(updated) = self.categories.draw(ui, catalog) {
            self.selected_categories = updated;
        }

        ui.separator();
        let matches =
            catalog.matching_families(self.look_for, &self.query, &self.selected_categories);
        let can_ok = !matches.is_empty();
        let (ok, cancel) = draw_ok_cancel_buttons(ui, can_ok, !self.categories.open);

        if ok && can_ok {
            ui.close_current_popup();
            self.close();
            return AdvancedSearchOutcome::Accepted {
                look_for: self.look_for,
                query: self.query.clone(),
                selected_categories: self.selected_categories.clone(),
            };
        }
        if cancel {
            ui.close_current_popup();
            self.close();
            return AdvancedSearchOutcome::Cancelled;
        }
        AdvancedSearchOutcome::Pending
    }
}

pub(super) fn draw_look_for_combo(
    ui: &Ui,
    id: &str,
    width: f32,
    look_for: &mut GuiContentCenterLookFor,
) {
    crate::theme::property_label(ui, "Look For");
    ui.set_next_item_width(width);
    if let Some(_combo) = ui.begin_combo(id, look_for.label()) {
        for option in GuiContentCenterLookFor::ALL {
            if ui
                .selectable_config(option.label())
                .selected(*look_for == option)
                .build()
            {
                *look_for = option;
            }
        }
    }
}

pub(super) fn draw_ok_cancel_buttons(ui: &Ui, can_ok: bool, escape_active: bool) -> (bool, bool) {
    let ok = {
        let _disabled = (!can_ok).then(|| ui.begin_disabled(true));
        widget_abi::button(ui, "OK", [72., 28.])
    };
    ui.same_line_with_spacing(0., 8.);
    let cancel = widget_abi::button(ui, "Cancel", [72., 28.])
        || (escape_active && ui.is_key_pressed_no_repeat(imgui::Key::Escape));
    (ok, cancel)
}
