// SPDX-License-Identifier: GPL-2.0-only
//! The Home page and the windows for files, options, and properties, with the keys that belong to
//! no window.

use super::FrameStage;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dimension_labels::LabelPosition;
use crate::engine::dock_tab_actions::{self, DockTabOwners};
use crate::frame_keys::FrameKeys;

impl FrameStage<'_> {
    pub(super) fn draw_owner_panels(
        &mut self,
        front: WorkspaceArea,
        dimension_positions: &[Option<LabelPosition>],
        keys: &FrameKeys,
    ) -> Result<(), String> {
        self.draw_home(front);
        self.draw_options();
        self.dimension_editor.panel(
            self.ui,
            self.request,
            dimension_positions,
            &mut self.actions,
        );
        self.take_document_keys(keys);
        self.draw_document_properties()?;
        self.draw_dock_tabs(front);
        Ok(())
    }

    fn draw_home(&mut self, front: WorkspaceArea) {
        let (ui, commands) = (self.ui, &self.request.commands);
        self.home
            .panel(ui, commands, front, &mut self.actions, self.icons);
        let requests = std::mem::take(&mut self.home.requests);
        if requests.new_document {
            self.files.request_new();
        }
        if requests.open_document {
            self.files.request_open();
        }
        if let Some(path) = requests.file_properties {
            self.tabs.menu.properties.request_file(&path);
        }
    }

    fn draw_options(&mut self) {
        let (ui, commands, icons) = (self.ui, &self.request.commands, self.icons);
        self.files.panel(ui, commands, &mut self.actions, icons);
        self.preferences
            .panel(ui, commands, &mut self.actions, self.home.active, icons);
        let interface = (&*self.quick_access, &*self.workspace);
        self.ribbon
            .customization_panel(ui, commands, &mut self.actions, interface, false);
    }

    fn take_document_keys(&mut self, keys: &FrameKeys) {
        let (ui, commands) = (self.ui, &self.request.commands);
        crate::sketch_delete::key(ui, commands, self.home, self.workspace, &mut self.actions);
        crate::application::document_tabs::document_keys(
            ui,
            keys.switch_document,
            self.home.active,
            commands,
            &mut self.actions,
        );
        self.workspace
            .switcher
            .panel(ui, commands, &mut self.actions);
    }

    fn draw_document_properties(&mut self) -> Result<(), String> {
        let (ui, commands) = (self.ui, &self.request.commands);
        if self.files.take_options_request() {
            self.preferences.request();
        }
        let properties = &mut self.tabs.menu.properties;
        if self.files.take_properties_request()
            && let Some(id) = commands.document
        {
            properties.request(commands, id);
        }
        properties.panel(ui, commands)?;
        self.files.closing_panel(ui, commands, &mut self.actions);
        Ok(())
    }

    fn draw_dock_tabs(&mut self, front: WorkspaceArea) {
        let owners = DockTabOwners {
            workspace: self.workspace,
            parameters: self.parameters,
            selection: self.selection_filter,
            history: self.history,
        };
        let has_browser = self.request.commands.browser.is_some();
        let area = (!self.home.active).then_some(front);
        self.actions
            .extend(dock_tab_actions::draw(self.ui, has_browser, area, owners));
    }
}
