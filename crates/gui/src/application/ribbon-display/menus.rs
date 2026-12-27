// SPDX-License-Identifier: GPL-2.0-only
//! Context, display, panel-visibility, and floating-title menus for the ribbon.
use super::context_bounds::submenu_row_pressed;
use super::{CONTEXT_MENU, RibbonDisplay, RibbonDisplayState, RibbonPlacement, SHOW_PANELS};
use crate::accessible_controls::AccessibleControls;
use crate::ribbon::RibbonTab;
use crate::ribbon_panels::RibbonPanel;
use imgui::Ui;

const DOCK_POSITIONS: [(&str, RibbonPlacement); 3] = [
    ("Dock to Top", RibbonPlacement::Top),
    ("Dock to Left", RibbonPlacement::Left),
    ("Dock to Right", RibbonPlacement::Right),
];

const DISPLAY_MODES: [RibbonDisplay; 3] = [
    RibbonDisplay::Tabs,
    RibbonDisplay::PanelTitles,
    RibbonDisplay::PanelButtons,
];

type ToolbarRef<'a> = (
    &'a crate::GuiCommandState,
    &'a mut crate::application::quick_access_toolbar::QuickAccessToolbar,
);
type Customization = crate::application::ribbon_customization::RibbonCustomization;

impl RibbonDisplayState {
    /// Opened by a click, not by hovering: Escape closes this list alone, and a pointer still
    /// resting on the row must not reopen it on the next frame.
    pub(super) fn show_panels_menu(
        &mut self,
        ui: &Ui,
        tab: RibbonTab,
        panels: &[RibbonPanel],
        submenu_open: bool,
    ) {
        if submenu_row_pressed(ui, "Show Panels", submenu_open) {
            ui.open_popup(SHOW_PANELS);
        }
        let at = [ui.item_rect_max()[0], ui.item_rect_min()[1]];
        crate::widget_abi::next_window_position(ui, at);
        let Some(_list) = ui.popup_menu(SHOW_PANELS) else {
            return;
        };
        self.capture_submenu_bounds(ui);
        self.show_panels_rows(ui, tab, panels);
    }

    fn show_panels_rows(&mut self, ui: &Ui, tab: RibbonTab, panels: &[RibbonPanel]) {
        for panel in panels {
            let shown = !self.hidden_panels.contains(&(tab, *panel));
            if ui.menu_row_config(panel.label()).selected(shown).build() {
                self.toggle_panel(tab, *panel);
                self.finish_title_context_selection();
                if self.mode == RibbonDisplay::Tabs {
                    self.temporary = None;
                }
            }
        }
    }

    /// Draw the context menu that any of the ribbon's windows can ask for.
    pub(crate) fn context_menu(
        &mut self,
        ui: &Ui,
        tab: RibbonTab,
        panels: &[RibbonPanel],
        customizable: bool,
        customization: &mut Customization,
        toolbar: ToolbarRef<'_>,
    ) {
        self.internal.retain_appearance_on_escape = false;
        let opened = std::mem::take(&mut self.internal.context_requested);
        if opened {
            ui.open_popup(CONTEXT_MENU);
        }
        let Some(_menu) = ui.popup_menu(CONTEXT_MENU) else {
            return self.reset_context_menu_state();
        };
        let target = (tab, panels, customizable);
        self.draw_context_menu_body(ui, opened, target, customization, toolbar);
    }

    fn reset_context_menu_state(&mut self) {
        self.internal.context_title = None;
        self.internal.context_expansion = None;
        self.internal.context_command = None;
        self.internal.context_had_submenu = false;
        self.internal.context_bounds = None;
        self.internal.submenu_bounds = None;
        self.internal.docking_open = false;
        self.internal.docking_hover_blocked = false;
    }

    fn draw_context_menu_body(
        &mut self,
        ui: &Ui,
        opened: bool,
        (tab, panels, customizable): (RibbonTab, &[RibbonPanel], bool),
        customization: &mut Customization,
        toolbar: ToolbarRef<'_>,
    ) {
        let submenu_open = self.internal.submenu_bounds.is_some();
        self.capture_context_bounds(ui);
        if opened {
            ui.set_keyboard_focus_here();
        }
        self.appearance_menu(ui, submenu_open, customization);
        if self.internal.context_command.is_some() {
            self.expanded_command_menu(ui, customization, toolbar);
        }
        self.show_panels_menu(ui, tab, panels, submenu_open);
        self.draw_context_menu_toggles(ui, customizable);
    }

    fn draw_context_menu_toggles(&mut self, ui: &Ui, customizable: bool) {
        if ui
            .menu_row_config("Show Panel Titles")
            .selected(self.show_panel_titles)
            .build()
        {
            self.show_panel_titles = !self.show_panel_titles;
        }
        if ui
            .menu_row_config("Customize User Commands")
            .enabled(customizable)
            .build()
        {
            self.internal.customize_requested = true;
        }
        self.draw_context_menu_docking(ui);
    }

    fn draw_context_menu_docking(&mut self, ui: &Ui) {
        self.docking_menu(ui);
        if std::mem::take(&mut self.internal.close_context_menu) {
            ui.close_current_popup();
        }
        let floating = self.placement == RibbonPlacement::Floating;
        if ui
            .menu_row_config("Undock Ribbon")
            .enabled(!floating)
            .build()
        {
            self.place(RibbonPlacement::Floating);
        }
    }

    /// Dock a floating ribbon from its title-bar menu.
    pub(crate) fn floating_title_menu(&mut self, ui: &Ui) {
        if floating_title_hovered(ui) && ui.is_mouse_clicked(imgui::MouseButton::Right) {
            ui.open_popup("##floating-ribbon-dock");
        }
        let Some(_menu) = ui.popup_menu("##floating-ribbon-dock") else {
            return;
        };
        for (label, position) in DOCK_POSITIONS {
            if ui.menu_row(label) {
                self.place(position);
            }
        }
    }

    pub(super) fn menu(&mut self, ui: &Ui) {
        let selected = self.display_menu_keyboard(ui);
        for (index, choice) in DISPLAY_MODES.into_iter().enumerate() {
            self.display_mode_row(ui, index, choice, selected);
        }
        if self.internal.display_menu_cursor == Some(3) {
            ui.set_keyboard_focus_here();
        }
        let cycling = self.internal.minimized.0.is_none();
        let row = ui
            .menu_row_config("Cycle through All")
            .selected(cycling)
            .build();
        if row || selected == Some(3) {
            self.cycle_through_all();
            ui.close_current_popup();
        }
    }

    fn display_mode_row(
        &mut self,
        ui: &Ui,
        index: usize,
        choice: RibbonDisplay,
        selected: Option<usize>,
    ) {
        if self.internal.display_menu_cursor == Some(index) {
            ui.set_keyboard_focus_here();
        }
        let label = choice.menu_label().unwrap_or_default();
        let checked = self.internal.minimized.0 == Some(choice);
        if ui.menu_row_config(label).selected(checked).build() || selected == Some(index) {
            self.choose(choice);
            ui.close_current_popup();
        }
    }
}

fn floating_title_hovered(ui: &Ui) -> bool {
    let [left, top] = ui.window_pos();
    let right = left + ui.window_size()[0];
    let bottom = top + ui.frame_height();
    let [x, y] = ui.io().mouse_pos;
    x >= left && x < right && y >= top && y < bottom && ui.is_window_hovered()
}
