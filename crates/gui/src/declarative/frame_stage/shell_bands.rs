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
        close_menu_level(ui, request, *self.popup_was_open);
        self.dock_lifecycle.reconcile_native_tabs(ui)?;
        self.workspace
            .sync_origin_document(request.commands.document);
        self.workspace.draw_origin_items(ui, request);
        self.files.home_in_front = self.home.active;
        Ok(EarlierState {
            home_active: self.home.active,
            selector_gesture: self.follow_selector_gesture(),
        })
    }

    /// The selector can close before the same gesture releases over the viewport.
    fn follow_selector_gesture(&mut self) -> bool {
        let right = imgui::MouseButton::Right;
        if self.ui.is_mouse_clicked(right) {
            *self.selector_gesture = self.ribbon.display.selector_open;
        }
        let gesture = *self.selector_gesture;
        *self.selector_gesture &= self.ui.is_mouse_down(right);
        gesture
    }

    /// Draw the ribbon, and return the height of its band.
    pub(super) fn draw_ribbon(
        &mut self,
        context: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> f32 {
        self.ribbon.panels.command_panel = self.surfaces.property_panel.bounds();
        let catalog =
            context.map_or_else(|| self.surfaces.standalone_repl.catalog(), |c| c.catalog);
        let owners = crate::chrome::RibbonDrawOwners {
            home_active: self.home.active,
            icons: self.icons,
            ribbon: self.ribbon,
            parameters: self.parameters,
            files: self.files,
            theme_editor: self.theme_editor,
            preferences: self.preferences,
            workspace: self.workspace,
            quick_access: self.quick_access,
            command_search: self.command_search,
            catalog,
            router: context.map(|c| c.router),
            declarative_events: &mut self.declarative_events,
            plane_selection_active: self.plane_selection.active,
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
        self.selection_filter.set_open(now.selection_filter);
        self.history.set_open(now.history);
        self.surfaces.command_window.set_open(now.command_window);
    }

    pub(super) fn draw_window_frame(
        &mut self,
    ) -> (Option<crate::GuiWindowAction>, crate::GuiWindowControls) {
        let focus = self.accessible_focus.take();
        if let Some(GuiAccessibleFocus::ClosePrompt(choice)) = focus {
            self.files.focus_close_prompt(choice);
        }
        crate::window_frame::draw(
            self.ui,
            self.request,
            crate::chrome::application_bar_height(self.icons),
            &mut self.actions,
            self.window_frame,
            frame_focus(focus),
        )
    }

    /// The toolbar and the ribbon ask; the owners that can answer are other parts of the engine.
    pub(super) fn answer_quick_access(&mut self) {
        if std::mem::take(self.extrusion_shortcut) {
            self.actions.push(GuiShellAction::OpenExtrude);
        }
        let requests = self.quick_access.take_requests();
        if requests.new_document {
            self.files.request_new();
        }
        if requests.open_document {
            self.files.request_open();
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

    /// A plane that is already selected needs no choice.
    fn start_plane_choice(&mut self) {
        let selected = self.workspace.take_selected_origin_plane();
        self.plane_selection.active = selected.is_none();
        self.actions
            .extend(selected.map(GuiShellAction::StartSketchOn));
    }

    pub(super) fn draw_status(&mut self, home_was_active: bool) {
        let workspaces = self.workspaces.status_prompt();
        let prompt = workspaces.or_else(|| self.parameters.status_prompt());
        let badge = self.surfaces.status_bar_update_badge();
        let badge_clicked = self.workspace.draw_status(
            self.ui,
            self.request,
            home_was_active,
            (self.surfaces.command_window.typed_alias(), prompt),
            badge.as_deref(),
        );
        let menu = self.files.take_check_updates_request();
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
        self.dock_lifecycle.reconcile_native_tabs(self.ui)?;
        let whole = self.draw_dock_root(band_height, seed_asset_dock);
        let front = self.tabs.place_windows(whole, commands, self.home.active);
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
