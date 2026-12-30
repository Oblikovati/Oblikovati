// SPDX-License-Identifier: GPL-2.0-only
//! The parts of the shell around the document: the ribbon, the window frame, the status bar, and
//! the docks.

use super::{EarlierState, FrameAreas, FrameStage};
use crate::application::workspace_layout::ToolVisibility;
use crate::engine::frame_inputs::{close_menu_level, frame_focus};
use crate::{GuiAccessibleFocus, GuiAppearanceAction, GuiShellAction, ShellPanelKind};

impl FrameStage<'_> {
    pub(super) fn open(&mut self) -> Result<EarlierState, String> {
        let (ui, request) = (self.ui, self.request);
        close_menu_level(ui, request, self.state.popup_was_open);
        self.panels.dock_lifecycle.reconcile_native_tabs(ui)?;
        self.workspace
            .sync_origin_document(request.commands.document);
        self.workspace.draw_origin_items(ui, request);
        self.panels.document_files.home_in_front = self.panels.home.active;
        Ok(EarlierState {
            home_active: self.panels.home.active,
            selector_gesture: self.follow_selector_gesture(),
        })
    }

    /// The selector can close before the same gesture releases over the viewport.
    fn follow_selector_gesture(&mut self) -> bool {
        let right = imgui::MouseButton::Right;
        if self.ui.is_mouse_clicked(right) {
            self.state.selector_context_gesture = self.ribbon.display.selector_open;
        }
        let gesture = self.state.selector_context_gesture;
        self.state.selector_context_gesture &= self.ui.is_mouse_down(right);
        gesture
    }

    /// Draw the ribbon, and return the height of its band.
    pub(super) fn draw_ribbon(&mut self, ctx: Option<&crate::DeclarativeFrameContext<'_>>) -> f32 {
        let catalog = ctx.map_or_else(|| self.surfaces.standalone_repl.catalog(), |c| c.catalog);
        let owners = crate::chrome::RibbonDrawOwners {
            home_active: self.panels.home.active,
            icons: self.icons,
            ribbon: self.ribbon,
            parameters: self.parameters,
            files: &mut self.panels.document_files,
            theme_editor: &mut self.panels.theme_editor,
            preferences: &mut self.panels.preferences,
            workspace: self.workspace,
            quick_access: self.quick_access,
            command_search: self.command_search,
            catalog,
            router: ctx.map(|c| c.router),
            declarative_events: &mut self.declarative_events,
            plane_selection_active: self.panels.plane_selection.active,
        };
        crate::chrome::ribbon_band(self.ui, self.request, owners, &mut self.actions)
    }

    /// The menu of the ribbon opens and closes the tool windows by their visibility.
    pub(super) fn follow_tool_windows(&mut self, was_open: ToolVisibility) {
        let now = self.workspace.tool_visibility;
        let appearance = GuiAppearanceAction::toggled(was_open.appearance, now.appearance);
        self.actions.extend(appearance);
        let material = ShellPanelKind::MaterialAppearanceBrowser;
        self.actions
            .extend(material.toggled(was_open.material, now.material));
        self.parameters.set_open(now.parameters);
        self.panels.selection_filter.set_open(now.selection_filter);
        self.panels.history_browser.set_open(now.history);
        self.surfaces.command_window.set_open(now.command_window);
    }

    pub(super) fn draw_window_frame(
        &mut self,
    ) -> (Option<crate::GuiWindowAction>, crate::GuiWindowControls) {
        let focus = self.state.accessible_focus.take();
        if let Some(GuiAccessibleFocus::ClosePrompt(choice)) = focus {
            self.panels.document_files.focus_close_prompt(choice);
        }
        crate::window_frame::draw(
            self.ui,
            self.request,
            crate::chrome::application_bar_height(self.icons),
            &mut self.actions,
            &mut self.state.window_frame_interaction,
            frame_focus(focus),
        )
    }

    /// The toolbar and the ribbon ask; the owners that can answer are other parts of the engine.
    pub(super) fn answer_quick_access(&mut self) {
        if std::mem::take(&mut self.state.pending_extrusion_shortcut) {
            self.actions.push(GuiShellAction::OpenExtrude);
        }
        let requests = self.quick_access.take_requests();
        if requests.new_document {
            self.panels.document_files.request_new();
        }
        if requests.open_document {
            self.panels.document_files.request_open();
        }
        if requests.open_parameters {
            self.parameters.open(self.request.commands.document);
        }
        if requests.choose_plane || requests.choose_plane_for_extrude || self.asks_for_plane() {
            self.start_plane_choice();
        }
    }

    fn asks_for_plane(&self) -> bool {
        self.actions.contains(&GuiShellAction::ChooseSketchPlane)
            || self
                .actions
                .contains(&GuiShellAction::ChooseSketchPlaneForExtrude)
    }

    /// The host starts the sketch on a plane or a face that is already selected, and an open
    /// sketch ends the choice. An earlier click in the browser is not a new choice.
    fn start_plane_choice(&mut self) {
        let _ = self.workspace.take_selected_origin_plane();
        self.panels.plane_selection.active = true;
    }

    pub(super) fn draw_status(&mut self, home_was_active: bool) {
        let workspaces = self.state.workspaces.status_prompt();
        let prompt = workspaces.or_else(|| self.parameters.status_prompt());
        let badge = self.surfaces.status_bar_update_badge();
        let status = self.request.status.as_deref();
        let alias = self.surfaces.command_window.shown_alias(status);
        let badge_clicked = self.workspace.draw_status(
            self.ui,
            self.request,
            home_was_active,
            (alias, prompt),
            badge.as_deref(),
        );
        let menu = self.panels.document_files.take_check_updates_request();
        self.surfaces
            .handle_update_triggers(self.ui, menu, badge_clicked);
    }

    pub(super) fn dock_workspace(
        &mut self,
        earlier: EarlierState,
        band_height: f32,
        seed_asset_dock: bool,
    ) -> Result<FrameAreas, String> {
        let commands = &self.request.commands;
        self.workspace
            .sync_before_docking(commands, earlier.home_active);
        self.panels.dock_lifecycle.reconcile_native_tabs(self.ui)?;
        let whole = self.draw_dock_root(band_height, seed_asset_dock);
        let front =
            self.panels
                .document_tabs
                .place_windows(whole, commands, self.panels.home.active);
        Ok(FrameAreas { whole, front })
    }

    fn draw_dock_root(
        &mut self,
        band_height: f32,
        seed_asset_dock: bool,
    ) -> crate::application::document_creation::workspaces::WorkspaceArea {
        let scale = self.request.layout_scale();
        let logical = std::array::from_fn(|axis| self.request.extent[axis] as f32 / scale[axis]);
        let outer = self.workspace.outer_area(logical, band_height);
        crate::application::workspace_docking::draw(
            self.ui,
            outer,
            self.workspace,
            logical,
            band_height,
            seed_asset_dock,
        )
    }
}
