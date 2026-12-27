// SPDX-License-Identifier: GPL-2.0-only
//! Global Top-Bar Command Search (`##command-search`) driven live by
//! `oblikovati_command_core::CommandCatalog::search` and `KeyboardRouter`.

use super::DeclarativeGuiEvent;
use crate::{
    accessible_controls::AccessibleControls,
    icons::{GuiRibbonIcons, IconGlyph},
};
use imgui::{Key, Ui};
use oblikovati_api::wire::SearchCommandsArgs;
use oblikovati_command_core::{CommandCatalog, KeyboardRouter};

/// Canonical ImGui popup ID shared with top-bar command search automation.
pub const GLOBAL_COMMAND_SEARCH_POPUP: &str = "##command-search";

/// One resolved row displayed in [`CatalogCommandSearch`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSearchMatch {
    pub command_id: String,
    pub display_name: String,
    pub category: String,
    pub alias: String,
    pub shortcut_hint: String,
    pub enabled: bool,
}

/// Global Top-Bar Command Search backed directly by [`CommandCatalog::search`] (same logic as `ui.search`).
#[derive(Default)]
pub struct CatalogCommandSearch {
    query: String,
    focus_input: bool,
    open_requested: bool,
}

impl CatalogCommandSearch {
    /// Open and focus the search bar (e.g., via `Ctrl+Shift+P` or clicking the search trigger).
    pub fn open(&mut self) {
        self.open_requested = true;
        self.focus_input = true;
        self.query.clear();
    }

    /// Returns the current live command search query text.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Updates the live command search query text.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    /// Evaluate live search matches against `catalog` (via `CommandCatalog::search`) and `router` shortcut hints.
    pub fn matches(
        &self,
        catalog: &CommandCatalog,
        router: Option<&KeyboardRouter>,
    ) -> Vec<CatalogSearchMatch> {
        let args = SearchCommandsArgs {
            query: self.query.clone(),
        };
        catalog
            .search(&args)
            .commands
            .unwrap_or_default()
            .into_iter()
            .map(|info| to_search_match(info, router))
            .collect()
    }

    /// Execute the top-ranked enabled match for the current query (mirrors pressing `Enter`).
    pub fn execute_first_enabled(
        &mut self,
        catalog: &CommandCatalog,
        router: Option<&KeyboardRouter>,
    ) -> Option<DeclarativeGuiEvent> {
        let hit = self
            .matches(catalog, router)
            .into_iter()
            .find(|row| row.enabled)?;
        self.query.clear();
        Some(DeclarativeGuiEvent::ExecuteCommand(hit.command_id))
    }

    /// Draw the global top-bar search trigger and live `##command-search` popup inside an active ImGui frame.
    pub fn draw(
        &mut self,
        ui: &Ui,
        catalog: &CommandCatalog,
        router: Option<&KeyboardRouter>,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        self.handle_shortcut(ui);
        if ui.small_push_button("Search Commands...##global-search-trigger") {
            self.open();
        }
        self.draw_popup(ui, catalog, router, events);
    }

    /// Draw the application-bar Find icon trigger and live `##command-search` popup.
    pub(crate) fn draw_in_app_bar(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        catalog: &CommandCatalog,
        router: Option<&KeyboardRouter>,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        self.handle_shortcut(ui);
        draw_app_bar_trigger(self, ui, icons);
        self.draw_popup(ui, catalog, router, events);
    }

    fn handle_shortcut(&mut self, ui: &Ui) {
        let shortcut = ui.io().key_ctrl
            && ui.io().key_shift
            && !ui.io().want_text_input
            && ui.is_key_pressed_no_repeat(Key::P);
        if shortcut {
            self.open();
        }
    }

    fn draw_popup(
        &mut self,
        ui: &Ui,
        catalog: &CommandCatalog,
        router: Option<&KeyboardRouter>,
        events: &mut Vec<DeclarativeGuiEvent>,
    ) {
        if std::mem::take(&mut self.open_requested) {
            ui.open_popup(GLOBAL_COMMAND_SEARCH_POPUP);
        }
        let Some(_popup) = ui.popup_menu(GLOBAL_COMMAND_SEARCH_POPUP) else {
            return;
        };
        if ui.is_key_pressed_no_repeat(Key::Escape) {
            return ui.close_current_popup();
        }
        let entered = self.draw_search_input(ui);
        let rows = self.matches(catalog, router);
        draw_match_rows(ui, &rows, entered, events);
    }

    fn draw_search_input(&mut self, ui: &Ui) -> bool {
        ui.plain_text("Search Commands");
        if std::mem::take(&mut self.focus_input) {
            ui.set_keyboard_focus_here();
        }
        ui.set_next_item_width(280.);
        let entered = ui
            .input_text("##command-search-input", &mut self.query)
            .hint("Type a command name, ID, or alias...")
            .enter_returns_true(true)
            .build();
        crate::accessibility::record_input(ui, "Search Commands", &self.query, true);
        ui.separator();
        entered
    }
}

fn draw_app_bar_trigger(search: &mut CatalogCommandSearch, ui: &Ui, icons: &GuiRibbonIcons) {
    let button_width = icons.cell([24., 24.])[0];
    let right = ui.window_size()[0] - button_width - 4.;
    if right > ui.item_rect_max()[0] + 4. {
        ui.same_line_with_pos(right);
        if icons.compact_button(ui, "Search Commands", IconGlyph::Find) {
            search.open();
        }
    }
}

fn to_search_match(
    info: oblikovati_api::wire::CommandInfo,
    router: Option<&KeyboardRouter>,
) -> CatalogSearchMatch {
    let shortcut_hint = router
        .and_then(|r| shortcut_hint_for_command(r, &info.id))
        .unwrap_or_default();
    let category = search_breadcrumb(&info.tab, &info.category, &info.display_name);
    CatalogSearchMatch {
        command_id: info.id,
        display_name: info.display_name,
        category,
        alias: info.alias,
        shortcut_hint,
        enabled: info.enabled,
    }
}

fn search_breadcrumb(tab: &str, category: &str, display_name: &str) -> String {
    if category.contains(" > ") || tab.is_empty() || category.is_empty() {
        return category.to_owned();
    }
    format!("{tab} > {category} > {display_name}")
}

fn draw_match_rows(
    ui: &Ui,
    rows: &[CatalogSearchMatch],
    entered: bool,
    events: &mut Vec<DeclarativeGuiEvent>,
) {
    if rows.is_empty() {
        return ui.muted_text("No matching commands");
    }
    ui.muted_text("Commands");
    for (idx, row) in rows.iter().enumerate() {
        if draw_match_row(ui, row, idx, events) {
            return;
        }
    }
    if entered && let Some(row) = rows.iter().find(|r| r.enabled) {
        events.push(DeclarativeGuiEvent::ExecuteCommand(row.command_id.clone()));
        ui.close_current_popup();
    }
}

fn draw_match_row(
    ui: &Ui,
    row: &CatalogSearchMatch,
    idx: usize,
    events: &mut Vec<DeclarativeGuiEvent>,
) -> bool {
    let label = format_match_label(row, idx);
    let _dis = (!row.enabled).then(|| ui.begin_disabled(true));
    if ui.choice_row(&label) && row.enabled {
        events.push(DeclarativeGuiEvent::ExecuteCommand(row.command_id.clone()));
        ui.close_current_popup();
        return true;
    }
    false
}

fn format_match_label(row: &CatalogSearchMatch, idx: usize) -> String {
    if row.category.contains(" > ") {
        return format!("{}  ({})##cat-search-{idx}", row.display_name, row.category);
    }
    let mut hint_parts = Vec::new();
    if !row.alias.is_empty() {
        hint_parts.push(row.alias.as_str());
    }
    if !row.shortcut_hint.is_empty() {
        hint_parts.push(row.shortcut_hint.as_str());
    }
    let suffix = if hint_parts.is_empty() {
        format!("({})", row.category)
    } else {
        format!("({}) [{}]", row.category, hint_parts.join(" / "))
    };
    format!("{}  {suffix}##cat-search-{idx}", row.display_name)
}

fn shortcut_hint_for_command(router: &KeyboardRouter, command_id: &str) -> Option<String> {
    router
        .search_operations("")
        .into_iter()
        .find(|op| op.command_id == command_id)
        .and_then(|op| router.effective_chord(&op.operation_id))
        .map(|chord| chord.to_string())
}
