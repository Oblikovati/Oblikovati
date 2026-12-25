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
    record_buttons(ui);
    let launcher_action = workspace_area
        .filter(|_| browser_available)
        .and_then(|area| owners.workspace.empty_browser_menu(ui, area));
    let action = tab_action.or(launcher_action);
    let request = action.and_then(asset_window);
    apply(action, browser_available, owners);
    request
}

unsafe extern "C" {
    fn oblikovati_gui_dock_tab_button(index: u32, bounds: *mut f32) -> u32;
}

/// Tell the name and the place of each control beside the dock tabs, which show only an icon.
fn record_buttons(ui: &imgui::Ui) {
    let mut bounds = [0.; 4];
    for index in 0.. {
        // SAFETY: the native side writes four numbers, and only while the control exists.
        let action = unsafe { oblikovati_gui_dock_tab_button(index, bounds.as_mut_ptr()) };
        let name = match action {
            0 => return,
            256 => "Find in Model Browser",
            512 => "Model Browser menu",
            _ => "Open dockable windows",
        };
        let role = crate::GuiAccessibleRole::Button;
        crate::accessibility::record_widget(ui, role, name, bounds, true, false);
    }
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
