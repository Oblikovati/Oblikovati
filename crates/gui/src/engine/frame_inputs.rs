// SPDX-License-Identifier: GPL-2.0-only
//! Inspect frame navigation input without changing keyboard capture.
use super::*;

pub(super) fn draw_status_and_update_triggers(
    ui: &imgui::Ui,
    request: &GuiFrameRequest,
    home_was_active: bool,
    status_args: (Option<&str>, Option<&str>),
    workspace: &crate::application::workspace_layout::WorkspaceLayout,
    declarative: &mut crate::declarative::EngineDeclarativeDocks,
    files: &mut crate::files::GuiDocumentFiles,
) {
    let update_badge = declarative.status_bar_update_badge();
    let badge_clicked = workspace.draw_status(
        ui,
        request,
        home_was_active,
        status_args,
        update_badge.as_deref(),
    );
    declarative.handle_update_triggers(ui, files.take_check_updates_request(), badge_clicked);
}
/// The operation window that the user asks for.
pub(super) fn draw_utility_panels(
    ui: &imgui::Ui,
    commands: &GuiCommandState,
    panels: (
        &mut crate::application::document_metadata::MetadataEditor,
        &mut crate::history_browser::HistoryBrowser,
        &mut crate::selection_filter::SelectionFilterPanel,
    ),
    selected: &mut Vec<GuiShellAction>,
) -> Option<crate::declarative::operation_dialogs::OperationWindow> {
    let (metadata, history_browser, selection_filter) = panels;
    let opened = super::model_click::take_utility_panel_actions(
        (metadata, history_browser, selection_filter),
        commands,
        selected,
    );
    metadata.panel(ui, commands, selected);
    selection_filter.draw(ui, commands, selected);
    history_browser.draw(ui, commands, selected);
    opened
}
pub(super) fn draw_document_panels(
    ui: &imgui::Ui,
    request: &GuiFrameRequest,
    area: crate::application::document_creation::workspaces::WorkspaceArea,
    home_active: bool,
    panels: (
        &mut crate::files::GuiDocumentFiles,
        &mut crate::ui_scale::GuiScalePreferences,
        &mut crate::document_tabs::DocumentTabs,
    ),
    owners: (
        &mut crate::application::workspace_layout::WorkspaceLayout,
        &mut crate::parameters::GuiParameterEditor,
        &mut crate::selection_filter::SelectionFilterPanel,
        &mut crate::history_browser::HistoryBrowser,
    ),
    selected: &mut Vec<GuiShellAction>,
) -> Result<(), String> {
    let (files, preferences, tabs) = panels;
    let (workspace, parameters, selection, history) = owners;
    super::dock_tab_actions::draw_document_properties_and_dock_tabs(
        ui,
        request,
        area,
        super::dock_tab_actions::DocumentPanels {
            home_active,
            files,
            preferences,
            tabs,
        },
        super::dock_tab_actions::DockTabOwners {
            workspace,
            parameters,
            selection,
            history,
        },
        selected,
    )
}
pub(super) fn status_prompt<'a>(
    workspace: (
        &'a crate::application::document_creation::workspaces::DocumentWorkspaces,
        &'a crate::parameters::GuiParameterEditor,
    ),
) -> Option<&'a str> {
    let (workspaces, params) = workspace;
    workspaces
        .status_prompt()
        .or_else(|| params.status_prompt())
}
impl GuiFrameEngine {
    pub(super) fn prepare_control_inputs(
        &mut self,
        request: &GuiFrameRequest,
    ) -> crate::frame_keys::FrameKeys {
        prepare_frame_inputs(
            &mut self.context,
            request,
            &mut self.modifiers_held,
            self.ribbon.display.retain_appearance_on_escape
                && request.commands.authoring == crate::GuiAuthoringContext::Sketch,
        )
    }
}
pub(super) fn sketch_activation(
    ui: &imgui::Ui,
    request: &GuiFrameRequest,
    popup_was_open: &mut bool,
) -> (bool, bool) {
    let now_open = crate::widget_abi::any_popup_open(ui);
    let popup = std::mem::replace(popup_was_open, now_open) || now_open;
    let activation = request.commands.sketch_at_ready
        && !request.commands.transaction_open
        && !popup
        && !ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel())
        && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
    (popup, activation)
}

fn has_press(request: &GuiFrameRequest, keys: &[crate::GuiKey]) -> bool {
    request.events.iter().any(
        |event| matches!(event, GuiInputEvent::Key { key, pressed: true } if keys.contains(key)),
    )
}

pub(super) fn has_arrow_press(request: &GuiFrameRequest) -> bool {
    use crate::GuiKey::{DownArrow, LeftArrow, RightArrow, UpArrow};
    has_press(request, &[LeftArrow, RightArrow, UpArrow, DownArrow])
}

/// Escape in an open menu closes one level, and the row below the pointer must not open it again.
pub(super) fn close_menu_level(ui: &imgui::Ui, request: &GuiFrameRequest, popup_was_open: bool) {
    if popup_was_open && has_press(request, &[crate::GuiKey::Escape]) {
        crate::widget_abi::rest_pointer_hover(ui);
    }
}

/// Select a frame-control focus request; example: `frame_focus(Some(GuiAccessibleFocus::Frame(1)))`.
pub(super) fn frame_focus(focus: Option<crate::GuiAccessibleFocus>) -> Option<usize> {
    match focus {
        Some(crate::GuiAccessibleFocus::Frame(index)) => Some(index),
        _ => None,
    }
}

impl super::GuiFrameEngine {
    pub(super) fn update_keyboard_capture(
        &self,
        capture: &mut crate::GuiInputCapture,
        request: &crate::GuiFrameRequest,
        flags: [bool; 2],
    ) {
        let [popup, pending_nav] = flags;
        let browser_arrow = self.workspace.browser_consumed_arrow();
        capture.arrows = self.workspace.browser_has_arrows();
        capture.keyboard = (capture.keyboard & (capture.text || self.context.io().nav_visible))
            || popup
            || self.ribbon.tips.consumed
            || browser_arrow
            || self.ribbon.customization.navigation_consumed;
        if has_arrow_press(request) {
            capture.keyboard |= pending_nav || self.workspace.feature_keyboard_focus();
            if self.ribbon.tips.active() && !capture.text && !popup && !browser_arrow {
                capture.keyboard = false;
            }
        }
    }
}

#[cfg(test)]
mod focus_tests {
    #[test]
    fn selects_only_frame_controls() {
        assert_eq!(
            super::frame_focus(Some(crate::GuiAccessibleFocus::Frame(2))),
            Some(2)
        );
        assert_eq!(
            super::frame_focus(Some(crate::GuiAccessibleFocus::ClosePrompt(
                crate::GuiClosePromptChoice::Cancel
            ))),
            None
        );
        assert_eq!(super::frame_focus(None), None);
    }
}
