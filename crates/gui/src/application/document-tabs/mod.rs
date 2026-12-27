// SPDX-License-Identifier: GPL-2.0-only
//! Reaching open documents without the tab strip, and the commands on a tab.
#[path = "preview_placement.rs"]
mod preview_placement;
#[path = "previews.rs"]
pub(crate) mod previews;
#[path = "properties.rs"]
pub(crate) mod properties;
#[path = "windows.rs"]
pub(crate) mod windows;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_api::wire::{ActivateDocumentArgs, CloseDocumentArgs, DocumentInfo};
#[cfg(test)]
#[path = "document_tabs_tests.rs"]
mod document_tabs_tests;

const SELECT_WINDOW: &str = "Select Window";
const SWITCH_MENU: &str = "##switch-windows";
const DOCUMENT_LIST_MENU: &str = "##tab-strip-documents";

fn visible(state: &GuiCommandState) -> impl Iterator<Item = &DocumentInfo> {
    state.documents.iter().filter(|row| row.visible)
}
fn activate(id: u64) -> GuiShellAction {
    GuiShellAction::ActivateDocument(ActivateDocumentArgs { id })
}
fn close(id: u64) -> GuiShellAction {
    GuiShellAction::CloseDocument(CloseDocumentArgs { id, force: false })
}
/// Every open window, the active one checked; a choice brings it forward.
fn document_rows(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    for tab in windows::tab_rows(state) {
        let chosen = ui
            .menu_row_config(&tab.name)
            .selected(windows::is_active_window(state, &tab))
            .build();
        if chosen {
            // The window may already be behind Home, which the choice still leaves.
            actions.push(windows::activation(state, &tab).unwrap_or_else(|| activate(tab.row.id)));
        }
    }
}
/// The windows can share the document area when there is more than one.
fn arrangement_rows(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    for (label, arrangement) in crate::GuiWindowArrangement::ROWS {
        let action = GuiShellAction::ArrangeWindows(arrangement);
        let enabled = action.enabled(state);
        if ui.menu_row_config(label).enabled(enabled).build() {
            actions.push(action);
        }
        let flags = imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED;
        if !enabled && ui.is_item_hovered_with_flags(flags) {
            ui.tip_text("Open a second document window first.");
        }
    }
}
/// The control at the end of the tab strip that lists every open document.
/// Example: `document_list_control(ui, [1340., 160.], 92., state, actions)`.
const DOC_LIST_FLAGS: imgui::WindowFlags = imgui::WindowFlags::from_bits_truncate(
    imgui::WindowFlags::NO_DECORATION.bits()
        | imgui::WindowFlags::NO_MOVE.bits()
        | imgui::WindowFlags::NO_DOCKING.bits()
        | imgui::WindowFlags::NO_SAVED_SETTINGS.bits()
        | imgui::WindowFlags::NO_FOCUS_ON_APPEARING.bits(),
);

pub(crate) fn document_list_control(
    ui: &Ui,
    position: [f32; 2],
    width: f32,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let strip_h = crate::document_tabs::TAB_STRIP_HEIGHT;
    let _min = ui.push_style_var(imgui::StyleVar::WindowMinSize([1., 1.]));
    crate::widget_abi::window_geometry(ui, position, [width, strip_h], imgui::Condition::Always);
    let mut flags = DOC_LIST_FLAGS;
    flags.set(
        imgui::WindowFlags::NO_INPUTS,
        crate::widget_abi::moving_window(ui),
    );
    ui.window("##document-list-control")
        .flags(flags)
        .build(|| draw_document_list_body(ui, width, strip_h, state, actions));
}

fn draw_document_list_body(
    ui: &Ui,
    width: f32,
    strip_height: f32,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let height = ui.frame_height().min(strip_height - 4.);
    crate::widget_abi::cursor_position(ui, [6., (strip_height - height) * 0.5]);
    let border = ui.push_style_var(imgui::StyleVar::FrameBorderSize(1.));
    if crate::widget_abi::button(ui, "Documents", [(width - 12.).max(1.), height]) {
        ui.open_popup(DOCUMENT_LIST_MENU);
    }
    drop(border);
    draw_document_list_popup(ui, state, actions);
}

fn draw_document_list_popup(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(_menu) = ui.popup_menu(DOCUMENT_LIST_MENU) else {
        return;
    };
    arrangement_rows(ui, state, actions);
    ui.separator();
    document_rows(ui, state, actions);
    ui.separator();
    if ui.menu_row("Close Tabs") {
        actions.extend(tab_closes(state, state.document));
    }
    if ui.menu_row("Close All") {
        actions.extend(tab_closes(state, None));
    }
}
/// The View tab's Switch menu and its extended list.
#[derive(Debug, Default)]
pub(crate) struct WindowSwitcher {
    opening: bool,
    selected: Option<u64>,
}
impl WindowSwitcher {
    /// Draw the Switch button; example: `switcher.menu(ui, [108., 26.], state, actions, None)`.
    pub(crate) fn menu(
        &mut self,
        ui: &Ui,
        size: [f32; 2],
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
        icons: Option<&crate::icons::GuiRibbonIcons>,
    ) {
        let clicked = icons.map_or_else(
            || crate::widget_abi::button(ui, "Switch", size),
            |icons| icons.button(ui, "Switch", crate::icons::IconGlyph::SwitchWindow, size),
        );
        if clicked {
            ui.open_popup(SWITCH_MENU);
        }
        self.draw_switch_popup(ui, state, actions);
    }

    fn draw_switch_popup(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(_menu) = ui.popup_menu(SWITCH_MENU) else {
            return;
        };
        if ui.menu_row("Home") {
            actions.push(GuiShellAction::ShowHome);
        }
        document_rows(ui, state, actions);
        ui.separator();
        arrangement_rows(ui, state, actions);
        ui.separator();
        if ui.menu_row("More Windows...") {
            self.open_more_windows(state);
        }
    }

    fn open_more_windows(&mut self, state: &GuiCommandState) {
        self.opening = true;
        let other = visible(state)
            .map(|r| r.id)
            .find(|id| Some(*id) != state.document);
        self.selected = other.or(state.document);
    }
    /// A frame must follow so the extended list opens without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.opening
    }
    /// Draw the extended list; example: `switcher.panel(ui, state, actions)`.
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if std::mem::take(&mut self.opening) {
            ui.open_popup(SELECT_WINDOW);
        }
        if let Some(_dialog) = ui.modal_dialog(SELECT_WINDOW) {
            self.document_list(ui, state);
            self.panel_buttons(ui, actions);
        }
    }
    fn panel_buttons(&self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if crate::widget_abi::button(ui, "OK", [80., 0.]) {
            actions.extend(self.selected.map(activate));
            ui.close_current_popup();
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Cancel", [80., 0.])
            || ui.is_key_pressed(imgui::Key::Escape)
        {
            ui.close_current_popup();
        }
    }
    fn document_list(&mut self, ui: &Ui, state: &GuiCommandState) {
        ui.child_window("##open-documents")
            .size([360., 180.])
            .border(true)
            .build(|| {
                for row in visible(state) {
                    let chosen = self.selected == Some(row.id);
                    if crate::widget_abi::dialog_selectable(ui, &row.name, chosen) {
                        self.selected = Some(row.id);
                    }
                }
            });
    }
}
/// The commands of one tab; `Close Tabs` keeps the tab it was opened on.
#[derive(Default)]
pub(crate) struct TabMenu {
    pub properties: properties::DocumentProperties,
}
impl TabMenu {
    /// Offer the tab's commands on a right click; call right after the tab item.
    pub(crate) fn popup(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        row: &DocumentInfo,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let identity = format!("##tab-menu-{}", row.id);
        if ui.is_item_clicked_with_button(imgui::MouseButton::Right) {
            ui.open_popup(&identity);
        }
        if let Some(_menu) = ui.popup_menu(&identity) {
            self.items(ui, state, row, actions);
            ui.dummy([0., 4.]);
        }
    }
    /// Home closes nothing of its own, so its menu acts only on the documents beside it.
    pub(crate) fn home_popup(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        const IDENTITY: &str = "##home-tab-menu";
        if ui.is_item_clicked_with_button(imgui::MouseButton::Right) {
            ui.open_popup(IDENTITY);
        }
        if let Some(_menu) = ui.popup_menu(IDENTITY)
            && (ui.menu_row("Close Tabs") || ui.menu_row("Close All"))
        {
            actions.extend(tab_closes(state, None));
        }
    }
    fn items(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        row: &DocumentInfo,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if ui.menu_row_config("Close").shortcut("Ctrl+W").build() {
            actions.push(close(row.id));
        }
        if ui.menu_row("Close Tabs") {
            actions.extend(tab_closes(state, Some(row.id)));
        }
        if ui.menu_row("Close All") {
            actions.extend(tab_closes(state, None));
        }
        self.save_and_properties(ui, state, row, actions);
    }
    fn save_and_properties(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        row: &DocumentInfo,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if ui.menu_row_config("Save").shortcut("Ctrl+S").build() {
            actions.extend((state.document != Some(row.id)).then(|| activate(row.id)));
            actions.push(GuiShellAction::Save);
        }
        if ui.menu_row("Properties") {
            self.properties.request(state, row.id);
        }
    }
}
fn tab_closes(state: &GuiCommandState, keep: Option<u64>) -> Vec<GuiShellAction> {
    visible(state)
        .filter(|row| Some(row.id) != keep)
        .map(|row| close(row.id))
        .collect()
}
/// Keyboard routes to the same commands as the tab strip; a dialog or menu above keeps the keys.
/// Example: `document_keys(ui, switch_requested, state, actions)` once per frame.
pub(crate) fn document_keys(
    ui: &Ui,
    switch_requested: Option<DocumentStep>,
    home_active: bool,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    if crate::widget_abi::any_popup_open(ui) {
        return;
    }
    let close_w = ui.io().key_ctrl && ui.is_key_pressed(imgui::Key::W);
    if close_w && !state.transaction_open && !home_active {
        actions.extend(state.document.map(close));
    }
    close_window_key(ui, home_active, state, actions);
    if let Some(step) = switch_requested {
        let neighbor = neighbor_tab(state, step, home_active);
        actions.extend(neighbor.filter(|action| action.dispatchable(state)));
    }
}
/// Control+F4 closes the window in front; a document's last window closes the document.
fn close_window_key(
    ui: &Ui,
    home_active: bool,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    if !ui.io().key_ctrl || !ui.is_key_pressed(imgui::Key::F4) || home_active {
        return;
    }
    let rows = windows::tab_rows(state);
    let Some(tab) = rows
        .iter()
        .find(|tab| windows::is_active_window(state, tab))
    else {
        return;
    };
    actions.push(tab.close());
}
/// Which way Control+Tab moves through the tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DocumentStep {
    Next,
    Previous,
}
/// The tab beside the active one, wrapping past either end; Home is the strip's first tab.
fn neighbor_tab(
    state: &GuiCommandState,
    step: DocumentStep,
    home_active: bool,
) -> Option<GuiShellAction> {
    let rows = windows::tab_rows(state);
    let active = active_strip_position(state, &rows, home_active)?;
    let tabs = rows.len() + 1;
    let offset = match step {
        DocumentStep::Next => 1,
        DocumentStep::Previous => tabs - 1,
    };
    Some(match (active + offset) % tabs {
        0 => GuiShellAction::ShowHome,
        index => {
            let tab = &rows[index - 1];
            windows::activation(state, tab).unwrap_or_else(|| activate(tab.row.id))
        }
    })
}
fn active_strip_position(
    state: &GuiCommandState,
    rows: &[windows::TabRow<'_>],
    home_active: bool,
) -> Option<usize> {
    if rows.is_empty() {
        return None;
    }
    if home_active {
        return Some(0);
    }
    rows.iter()
        .position(|tab| windows::is_active_window(state, tab))
        .map(|pos| pos + 1)
}
#[cfg(test)]
mod tests;
