// SPDX-License-Identifier: GPL-2.0-only
//! Route native dock-tab actions to their window owners.
use crate::application::workspace_layout::panel_tabs::DockPanel;
use crate::widget_abi::DockTabAction;

pub(crate) struct DockTabOwners<'a> {
    pub workspace: &'a mut crate::application::workspace_layout::WorkspaceLayout,
    pub parameters: &'a mut crate::parameters::GuiParameterEditor,
    pub selection: &'a mut crate::selection_filter::SelectionFilterPanel,
    pub history: &'a mut crate::history_browser::HistoryBrowser,
}

pub(crate) fn draw(
    ui: &imgui::Ui,
    browser_available: bool,
    workspace_area: Option<crate::application::document_creation::workspaces::WorkspaceArea>,
    owners: DockTabOwners<'_>,
) -> Option<crate::GuiShellAction> {
    let (tab_action, ink_changed) = crate::widget_abi::dock_tab_action(ui);
    owners.workspace.pending_layout |= ink_changed;
    record_tabs(ui);
    record_dock_chrome_metrics(ui);
    let launcher_action = workspace_area
        .filter(|_| browser_available)
        .and_then(|area| owners.workspace.empty_browser_menu(ui, area));
    // After the launcher: it adds its own control while no panel is open.
    record_buttons(ui);
    let action = tab_action.or(launcher_action);
    let request = action.and_then(asset_window);
    apply(action, browser_available, owners);
    request
}

const DOCK_TAB_TITLES: [&std::ffi::CStr; 5] = [
    c"Model",
    c"Log",
    c"Favorites",
    c"Material Browser",
    c"Appearance Browser",
];

/// Tell the tabs of the panels, which ImGui draws itself. A floating panel has its title bar.
fn record_tabs(ui: &imgui::Ui) {
    for title in DOCK_TAB_TITLES {
        let Some(bounds) = crate::widget_abi::panel_tab(ui, title) else {
            continue;
        };
        let name = title.to_str().unwrap_or_default();
        let role = crate::GuiAccessibleRole::Tab;
        let front = Some(crate::widget_abi::dock_tab_is_selected(ui, title));
        crate::accessibility::record_widget_with_checked(role, name, bounds, true, false, front);
    }
}

fn dock_chrome_metrics_value(scrollbar_size: f32, scrollbar_rounding: f32) -> String {
    format!(
        "scrollbar={}px rounding={}px",
        scrollbar_size.round() as i32,
        scrollbar_rounding.round() as i32,
    )
}

fn record_dock_chrome_metrics(ui: &imgui::Ui) {
    let style = ui.clone_style();
    let value = dock_chrome_metrics_value(style.scrollbar_size, style.scrollbar_rounding);
    crate::declarative::accessible_values::record_annotation(
        "Dock Chrome Metrics",
        &value,
        [0., 0., 1., 1.],
        None,
    );
}

/// The bit that the native side adds for the panel menu and its rows.
const PANEL_MENU: u32 = 1 << 16;
/// The rows of the panel menu, in the order of their bits.
const PANEL_ROWS: [&str; 8] = [
    "Model Browser",
    "Log Panel",
    "Favorites",
    "Material Browser",
    "Appearance Browser",
    "Parameters",
    "Selection Filter",
    "History Browser",
];

/// Tell the name and the place of each control beside the dock tabs, which show only an icon,
/// and of the open panel menu.
fn record_buttons(ui: &imgui::Ui) {
    let controls = (0..).map_while(|index| crate::widget_abi::dock_tab_button(ui, index));
    for (action, bounds) in controls {
        let (role, name) = dock_control(action);
        crate::accessibility::record_widget(role, name, bounds, true, false);
    }
}

fn dock_control(action: u32) -> (crate::GuiAccessibleRole, &'static str) {
    use crate::GuiAccessibleRole::{Button, ListItem, Menu};
    if action == PANEL_MENU {
        return (Menu, "Menu");
    }
    if action & PANEL_MENU != 0 {
        let row = (action & !PANEL_MENU).trailing_zeros() as usize;
        return (ListItem, PANEL_ROWS.get(row).copied().unwrap_or_default());
    }
    let name = match action {
        256 => "Find in Model Browser",
        512 => "Model Browser menu",
        _ => "Open dockable windows",
    };
    (Button, name)
}

/// The host owns the windows for assets, thus a tab menu asks for them.
fn asset_window(action: DockTabAction) -> Option<crate::GuiShellAction> {
    match action {
        DockTabAction::MaterialBrowser => {
            Some(crate::ShellPanelKind::MaterialAppearanceBrowser.open_action())
        }
        DockTabAction::AppearanceBrowser => Some(crate::GuiAppearanceAction::OPEN),
        _ => None,
    }
}

impl super::GuiFrameEngine {
    pub(super) fn finalize_frame_activity(
        &mut self,
        req: &crate::GuiFrameRequest,
        [popup, dock_changed, extra]: [bool; 3],
        over: (bool, bool, bool),
    ) -> Result<(crate::GuiInputCapture, crate::GuiFrameActivity), String> {
        let mut activity = super::frame_activity()?;
        let mut cap = super::input_capture(self.context.io());
        cap.text |= self.workspace.search_wants_text();
        self.update_keyboard_capture(&mut cap, req, [popup, activity.pending_navigation]);
        let pop = (popup, self.dock_editor_consumed_escape());
        use super::draw_controls::feature_actions::finish_frame_capture;
        finish_frame_capture(&mut cap, &self.ribbon, &req.events, pop, over);
        activity.pending_layout |= dock_changed || extra || self.panels.plane_selection.active;
        Ok((cap, activity))
    }
}

pub(super) fn apply(action: Option<DockTabAction>, browser_ok: bool, owners: DockTabOwners<'_>) {
    let Some(action) = action else { return };
    owners.workspace.pending_layout = true;
    match action {
        DockTabAction::ModelBrowser => owners.workspace.panels.open_panel(DockPanel::Model),
        DockTabAction::LogPanel => owners.workspace.panels.open_panel(DockPanel::Log),
        DockTabAction::Favorites => owners.workspace.panels.open_panel(DockPanel::Favorites),
        DockTabAction::Parameters => owners.parameters.set_open(true),
        DockTabAction::SelectionFilter => owners.selection.open(),
        DockTabAction::HistoryBrowser => owners.history.open(),
        DockTabAction::Search if browser_ok => owners.workspace.request_browser_search(),
        DockTabAction::ModelMenu if browser_ok => owners.workspace.request_browser_menu(),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows of the panel menu had no name for a screen reader (#4404).
    #[test]
    fn each_row_of_the_panel_menu_has_the_name_of_its_panel() {
        use crate::GuiAccessibleRole::{Button, ListItem, Menu};
        assert_eq!(dock_control(PANEL_MENU), (Menu, "Menu"));
        for (row, name) in PANEL_ROWS.into_iter().enumerate() {
            assert_eq!(dock_control(PANEL_MENU | 1 << row), (ListItem, name));
        }
        assert_eq!(dock_control(1), (Button, "Open dockable windows"));
    }

    #[test]
    fn the_rows_for_assets_ask_the_host_for_their_window() {
        let material = asset_window(DockTabAction::MaterialBrowser);
        let wanted = crate::GuiShellAction::RunCommand("Shell.MaterialAppearanceBrowser".into());
        assert_eq!(material, Some(wanted));
        let appearance = asset_window(DockTabAction::AppearanceBrowser);
        assert_eq!(appearance, Some(crate::GuiAppearanceAction::OPEN));
        assert_eq!(asset_window(DockTabAction::Parameters), None);
    }

    #[test]
    fn opens_the_selected_browser_panel_and_tool() {
        let mut engine = crate::GuiFrameEngine::new().unwrap();
        apply(
            Some(DockTabAction::Favorites),
            true,
            DockTabOwners {
                workspace: &mut engine.workspace,
                parameters: &mut engine.parameter_editor,
                selection: &mut engine.panels.selection_filter,
                history: &mut engine.panels.history_browser,
            },
        );
        assert!(engine.workspace.panels.favorites_visible());
        assert!(engine.workspace.pending_layout);
    }

    #[test]
    fn dock_chrome_metrics_and_asset_tab_titles_are_exposed() {
        assert_eq!(
            dock_chrome_metrics_value(10.0, 9.0),
            "scrollbar=10px rounding=9px"
        );
        assert!(DOCK_TAB_TITLES.contains(&c"Material Browser"));
        assert!(DOCK_TAB_TITLES.contains(&c"Appearance Browser"));
    }
}
