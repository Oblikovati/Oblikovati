// SPDX-License-Identifier: GPL-2.0-only
//! Route native dock-tab actions to their window owners.
use crate::application::workspace_layout::panel_tabs::DockPanel;
use crate::widget_abi::DockTabAction;

pub(super) struct DockTabOwners<'a> {
    pub workspace: &'a mut crate::application::workspace_layout::WorkspaceLayout,
    pub parameters: &'a mut crate::parameters::GuiParameterEditor,
    pub selection: &'a mut crate::selection_filter::SelectionFilterPanel,
    pub history: &'a mut crate::history_browser::HistoryBrowser,
}

pub(super) fn draw(
    ui: &imgui::Ui,
    browser_available: bool,
    workspace_area: Option<crate::application::document_creation::workspaces::WorkspaceArea>,
    owners: DockTabOwners<'_>,
) -> Option<crate::GuiShellAction> {
    let (tab_action, ink_changed) = crate::widget_abi::dock_tab_action(ui);
    owners.workspace.pending_layout |= ink_changed;
    record_tabs(ui);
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

/// Tell the tabs of the panels, which ImGui draws itself. A floating panel has its title bar.
fn record_tabs(ui: &imgui::Ui) {
    for title in [c"Model", c"Log", c"Favorites"] {
        let Some(bounds) = crate::widget_abi::panel_tab(ui, title) else {
            continue;
        };
        let name = title.to_str().unwrap_or_default();
        let role = crate::GuiAccessibleRole::Tab;
        let front = Some(crate::widget_abi::dock_tab_is_selected(ui, title));
        crate::accessibility::record_widget_with_checked(role, name, bounds, true, false, front);
    }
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

pub(super) struct DocumentPanels<'a> {
    pub home_active: bool,
    pub files: &'a mut crate::files::GuiDocumentFiles,
    pub preferences: &'a mut crate::ui_scale::GuiScalePreferences,
    pub tabs: &'a mut crate::document_tabs::DocumentTabs,
}

impl super::GuiFrameEngine {
    pub(super) fn finalize_frame_activity(
        &mut self,
        request: &crate::GuiFrameRequest,
        flags: [bool; 3],
        over: (bool, bool, bool),
    ) -> Result<(crate::GuiInputCapture, crate::GuiFrameActivity), String> {
        let [popup_open, dock_lifecycle_changed, extra_layout] = flags;
        let mut activity = super::frame_activity()?;
        let mut capture = super::input_capture(self.context.io());
        let kb = [popup_open, activity.pending_navigation];
        self.update_keyboard_capture(&mut capture, request, kb);
        let pop = (popup_open, self.dock_editor_consumed_escape());
        super::draw_controls::feature_actions::finish_frame_capture(
            &mut capture,
            &self.ribbon,
            &request.events,
            pop,
            over,
        );
        activity.pending_layout |=
            dock_lifecycle_changed || extra_layout || self.plane_selection.active;
        Ok((capture, activity))
    }
}

pub(super) fn draw_document_properties_and_dock_tabs(
    ui: &imgui::Ui,
    request: &crate::GuiFrameRequest,
    area: crate::application::document_creation::workspaces::WorkspaceArea,
    panels: DocumentPanels<'_>,
    owners: DockTabOwners<'_>,
    selected: &mut Vec<crate::GuiShellAction>,
) -> Result<(), String> {
    if panels.files.take_options_request() {
        panels.preferences.request();
    }
    if panels.files.take_properties_request()
        && let Some(id) = request.commands.document
    {
        panels.tabs.menu.properties.request(&request.commands, id);
    }
    panels.tabs.menu.properties.panel(ui, &request.commands)?;
    panels.files.closing_panel(ui, &request.commands, selected);
    selected.extend(draw(
        ui,
        request.commands.browser.is_some(),
        (!panels.home_active).then_some(area),
        owners,
    ));
    Ok(())
}

pub(super) fn apply(
    action: Option<DockTabAction>,
    browser_available: bool,
    owners: DockTabOwners<'_>,
) {
    let Some(action) = action else { return };
    owners.workspace.pending_layout = true;
    match action {
        DockTabAction::ModelBrowser => owners.workspace.panels.open_panel(DockPanel::Model),
        DockTabAction::LogPanel => owners.workspace.panels.open_panel(DockPanel::Log),
        DockTabAction::Favorites => owners.workspace.panels.open_panel(DockPanel::Favorites),
        // `asset_window` asks the host for these two.
        DockTabAction::MaterialBrowser | DockTabAction::AppearanceBrowser => {}
        DockTabAction::Parameters => owners.parameters.set_open(true),
        DockTabAction::SelectionFilter => owners.selection.open(),
        DockTabAction::HistoryBrowser => owners.history.open(),
        DockTabAction::Search if browser_available => owners.workspace.request_browser_search(),
        DockTabAction::ModelMenu if browser_available => owners.workspace.request_browser_menu(),
        DockTabAction::Search | DockTabAction::ModelMenu => {}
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
                selection: &mut engine.selection_filter,
                history: &mut engine.history_browser,
            },
        );
        assert!(engine.workspace.panels.favorites_visible());
        assert!(engine.workspace.pending_layout);
    }
}
