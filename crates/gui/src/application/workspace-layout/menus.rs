// SPDX-License-Identifier: GPL-2.0-only
//! Browser panel dock windows and User Interface checklist menu for WorkspaceLayout.
use super::{WorkspaceLayout, browser_origin, panel_launcher_flags, panel_tabs};
use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_window::TabbedDockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};

impl WorkspaceLayout {
    /// Draw the browser in its dock and route pointer input in the document area.
    pub(crate) fn browser_panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        presentation: (WorkspaceArea, &crate::icons::GuiRibbonIcons),
        selector_context_gesture: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.prepare_browser_view(presentation);
        let (open, view) = (self.part_context_open, &mut self.view);
        browser_origin::follow_view_click(ui, state, view, open, selector_context_gesture, actions);
        self.draw_docked_browser_tabs(ui, state, actions);
        self.draw_find(ui, state, actions);
        self.draw_browser_dialogs(ui, state, actions);
    }

    fn prepare_browser_view(
        &mut self,
        presentation: (WorkspaceArea, &crate::icons::GuiRibbonIcons),
    ) {
        self.pending_layout |= self.panels.visibility_changed_since_layout();
        self.view.arrow_consumed = false;
        self.view.picked_plane_reference = None;
        self.view.picked_axis_reference = None;
        self.view.feature_keyboard_focus = false;
        self.view.origin_keyboard_focus = false;
        self.view.document_area = Some(presentation.0);
        self.view.icons = Some(presentation.1.clone());
        self.view.view_clicks_taken = self.view_clicks_taken;
    }

    fn draw_docked_browser_tabs(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let focus = self.panels.take_tab_focus();
        if let Some(title) = focus.and_then(panel_tabs::DockPanel::follower) {
            crate::widget_abi::follow_tab_group(title, "Model");
        }
        self.draw_model_browser_tab(ui, state, focus, actions);
        self.draw_log_panel_tab(ui, focus);
        self.draw_favorites_panel_tab(ui, focus);
    }

    fn draw_model_browser_tab(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        focus: Option<panel_tabs::DockPanel>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.panels.model_visible() {
            return;
        }
        let mut open = true;
        let focused = focus == Some(panel_tabs::DockPanel::Model)
            || (state.browser.is_some() && self.view.focus_search);
        panel_tabs::ModelBrowserWindow::tabbed_dockable_window(ui, "Model", "Model", &mut open)
            .flags(WindowFlags::NO_FOCUS_ON_APPEARING)
            .focused(focused)
            .build(|| self.draw_model_browser_body(ui, state, actions));
        self.panels.set_open(panel_tabs::DockPanel::Model, open);
    }

    fn draw_model_browser_body(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        crate::browser::browser_contents(ui, state, &mut self.view, actions);
        self.pending_layout |= self.view.needs_frame();
    }

    fn draw_log_panel_tab(&mut self, ui: &Ui, focus: Option<panel_tabs::DockPanel>) {
        if !self.panels.log_open {
            return;
        }
        let mut open = true;
        panel_tabs::LogPanelWindow::tabbed_dockable_window(ui, "Log", "Model", &mut open)
            .flags(WindowFlags::NO_FOCUS_ON_APPEARING)
            .focused(focus == Some(panel_tabs::DockPanel::Log))
            .build(|| self.panels.log_area(ui));
        self.panels.set_open(panel_tabs::DockPanel::Log, open);
    }

    fn draw_favorites_panel_tab(&mut self, ui: &Ui, focus: Option<panel_tabs::DockPanel>) {
        if !self.panels.favorites_visible() {
            return;
        }
        let mut open = true;
        panel_tabs::FavoritesPanelWindow::tabbed_dockable_window(
            ui,
            "Favorites",
            "Model",
            &mut open,
        )
        .flags(WindowFlags::NO_FOCUS_ON_APPEARING)
        .focused(focus == Some(panel_tabs::DockPanel::Favorites))
        .build(|| self.panels.favorites.panel(ui));
        self.panels.set_open(panel_tabs::DockPanel::Favorites, open);
    }

    /// Keep the panel menu available after the last browser tab closes.
    /// Example: `layout.empty_browser_menu(ui, document_area)` before rendering.
    pub(crate) fn empty_browser_menu(
        &self,
        ui: &Ui,
        area: WorkspaceArea,
    ) -> Option<crate::widget_abi::DockTabAction> {
        if self.panels.any_open() {
            return None;
        }
        let _padding = crate::widget_abi::window_padding(ui, [3., 3.]);
        let _minimum = crate::widget_abi::window_min_size(ui, [1., 1.]);
        let side = ui.frame_height() + 6.;
        let pos = [area.left + 8., area.top + 4.];
        crate::widget_abi::window_geometry(ui, pos, [side, side], Condition::Always);
        ui.window("##panel-plus")
            .flags(panel_launcher_flags())
            .build(|| crate::widget_abi::workspace_panel_menu(ui))
            .flatten()
    }

    /// Draw the View tab's panel checklist; example: `layout.user_interface_menu(ui, [108., 18.], None)`.
    pub(crate) fn user_interface_menu(
        &mut self,
        ui: &Ui,
        size: [f32; 2],
        icons: Option<&crate::icons::GuiRibbonIcons>,
    ) {
        if user_interface_button(ui, size, icons) {
            ui.open_popup("##user-interface");
        }
        if let Some(_menu) = ui.popup_menu("##user-interface") {
            self.draw_ui_visibility_rows(ui);
            ui.separator();
            self.draw_tool_visibility_rows(ui);
        }
    }

    fn draw_ui_visibility_rows(&mut self, ui: &Ui) {
        ui.check_row("ViewCube", &mut self.view_cube_visible);
        ui.check_row("Navigation Bar", &mut self.navigation_bar_visible);
        ui.check_row("Mini-Toolbar", &mut self.selection_toolbar_visible);
        ui.check_row("Status Bar", &mut self.status_bar_visible);
        ui.check_row("Marking Menu", &mut self.marking_menu_enabled);
        self.draw_dock_panel_rows(ui);
    }

    fn draw_dock_panel_rows(&mut self, ui: &Ui) {
        let model = self.panels.model_open;
        self.toggle_dock_panel_row(ui, "Model Browser", panel_tabs::DockPanel::Model, model);
        let log = self.panels.log_open;
        self.toggle_dock_panel_row(ui, "Rule Log", panel_tabs::DockPanel::Log, log);
        ui.check_row("Rule Automation", &mut self.tool_visibility.rule_automation);
        ui.check_row("Document Tabs", &mut self.tabs_visible);
        let mut favorites = self.panels.favorites_visible();
        if ui.check_row("Favorites", &mut favorites) {
            self.panels.toggle_favorites();
        }
    }

    fn toggle_dock_panel_row(
        &mut self,
        ui: &Ui,
        label: &str,
        panel: panel_tabs::DockPanel,
        mut open: bool,
    ) {
        if ui.check_row(label, &mut open) {
            self.panels.set_open(panel, open);
        }
    }

    fn draw_tool_visibility_rows(&mut self, ui: &Ui) {
        let tv = &mut self.tool_visibility;
        for (label, flag) in [
            ("Material Browser", &mut tv.material),
            ("Appearance Browser", &mut tv.appearance),
            ("Parameters", &mut tv.parameters),
            ("Selection Filter", &mut tv.selection_filter),
            ("History Browser", &mut tv.history),
            ("Command Window", &mut tv.command_window),
        ] {
            ui.check_row(label, flag);
        }
    }
}

fn user_interface_button(
    ui: &Ui,
    size: [f32; 2],
    icons: Option<&crate::icons::GuiRibbonIcons>,
) -> bool {
    match icons {
        Some(i) => i.button(
            ui,
            "User Interface",
            crate::icons::IconGlyph::UserInterface,
            size,
        ),
        None => crate::widget_abi::button(ui, "User Interface", size),
    }
}
