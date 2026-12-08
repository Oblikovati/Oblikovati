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
pub(super) fn draw_utility_panels(
    ui: &imgui::Ui,
    commands: &GuiCommandState,
    panels: (
        &mut crate::clear_appearance::ClearAppearance,
        &mut crate::application::document_metadata::MetadataEditor,
        &mut crate::history_browser::HistoryBrowser,
        &mut crate::selection_filter::SelectionFilterPanel,
        &mut crate::command_bar::CommandBarPanel,
        &mut crate::sketch::inference_scope::InferenceScopeDialog,
    ),
    selected: &mut Vec<GuiShellAction>,
) {
    let (clear_appearance, metadata, history_browser, selection_filter, command_bar, inference) =
        panels;
    let open_inference_scope = super::model_click::take_utility_panel_actions(
        (
            clear_appearance,
            metadata,
            history_browser,
            selection_filter,
        ),
        commands,
        selected,
    );
    super::inference_dialog::draw(inference, ui, commands, selected, open_inference_scope);
    metadata.panel(ui, commands, selected);
    clear_appearance.panel(ui, commands, selected);
    selection_filter.draw(ui, commands, selected);
    history_browser.draw(ui, commands, selected);
    command_bar.draw(ui, commands, selected);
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
        &mut crate::material_browser::MaterialBrowser,
        &mut crate::material_browser::MaterialBrowser,
        &mut crate::parameters::GuiParameterEditor,
        &mut crate::selection_filter::SelectionFilterPanel,
        &mut crate::history_browser::HistoryBrowser,
    ),
    selected: &mut Vec<GuiShellAction>,
) -> Result<(), String> {
    let (files, preferences, tabs) = panels;
    let (workspace, material, appearance, parameters, selection, history) = owners;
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
            material,
            appearance,
            parameters,
            selection,
            history,
        },
        selected,
    )
}
pub(super) fn status_prompt<'a>(
    request: &'a GuiFrameRequest,
    feature: (
        &'a crate::extrude_dialog::ExtrudeDialog,
        &'a super::create_dialogs::CreateFeatureDialogs,
        &'a crate::offset_plane::OffsetPlaneDialog,
        &'a crate::direct_edit_dialog::DirectEditDialog,
        &'a crate::blend_dialog::BlendDialog,
    ),
    workspace: (
        &'a crate::application::document_creation::workspaces::DocumentWorkspaces,
        &'a crate::parameters::GuiParameterEditor,
    ),
) -> Option<&'a str> {
    let (extrude, create, offset_plane, direct_edit, blend) = feature;
    let (workspaces, params) = workspace;
    extrude
        .status_prompt(&request.commands)
        .or_else(|| create.status_prompt(&request.commands))
        .or_else(|| offset_plane.status_prompt())
        .or_else(|| direct_edit.status_prompt())
        .or_else(|| blend.status_prompt())
        .or_else(|| workspaces.status_prompt())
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
            self.popup_was_open,
            self.ribbon.tips.active(),
            self.ribbon.display.retain_appearance_on_escape
                && request.commands.authoring == crate::GuiAuthoringContext::Sketch,
            &mut self.widget_keys,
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
    let activation = (request.commands.sketch_at_ready
        || request
            .commands
            .freeform_crease
            .as_ref()
            .is_some_and(|c| c.mode.is_some())
        || request
            .commands
            .spatial_line
            .as_ref()
            .is_some_and(|l| l.curve_on_face.active))
        && !request.commands.transaction_open
        && !popup
        && !ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel())
        && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
    (popup, activation)
}

pub(super) fn has_arrow_press(request: &GuiFrameRequest) -> bool {
    request.events.iter().any(|event| {
        matches!(
            event,
            GuiInputEvent::Key {
                key: crate::GuiKey::LeftArrow
                    | crate::GuiKey::RightArrow
                    | crate::GuiKey::UpArrow
                    | crate::GuiKey::DownArrow,
                pressed: true
            }
        )
    })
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
        flags: [bool; 3],
    ) {
        let [tool_kb, popup, pending_nav] = flags;
        let browser_arrow = self.workspace.browser_consumed_arrow();
        capture.keyboard =
            (capture.keyboard & !tool_kb & (capture.text || self.context.io().nav_visible))
                || popup
                || self.ribbon.tips.consumed
                || browser_arrow
                || self.ribbon.customization.navigation_consumed;
        if has_arrow_press(request) {
            capture.keyboard |=
                (pending_nav && !tool_kb) || self.workspace.feature_keyboard_focus();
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
