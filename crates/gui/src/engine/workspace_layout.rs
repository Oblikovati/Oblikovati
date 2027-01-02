// SPDX-License-Identifier: GPL-2.0-only
//! Restore and capture the desktop workspace arrangement.
use super::{GuiFrameEngine, GuiFrameRequest, GuiInputEvent};
use crate::application::workspace_docking::persistence::WorkspaceDockSettings;

impl GuiFrameEngine {
    /// Ask for the plane of a new sketch, as Start 2D Sketch does when no plane is selected.
    ///
    /// # Examples
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.ask_for_plane();
    /// assert!(engine.cancel_plane_choice());
    /// ```
    pub fn ask_for_plane(&mut self) {
        self.panels.plane_selection.active = true;
    }

    /// Stop the choice of a plane for a new sketch; false when the window does not ask for one.
    /// The host takes the Escape key, thus the window does not see it.
    ///
    /// # Examples
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// assert!(!engine.cancel_plane_choice());
    /// ```
    pub fn cancel_plane_choice(&mut self) -> bool {
        std::mem::take(&mut self.panels.plane_selection.active)
    }

    /// Keep a window's picture for its tab; example: after each completed presentation.
    pub fn note_presented_frame(&mut self, extent: [u32; 2], rgba: &[u8]) {
        self.panels.document_tabs.previews.note_frame(extent, rgba);
    }
    /// Report the visible workspace for the native window title.
    pub fn home_in_front(&self) -> bool {
        self.panels.home.active
    }
    /// Update the workspace and report whether it needs the fresh profile's asset dock.
    /// Example: `let seed_asset_dock = engine.prepare_workspace_frame(&request.commands)`.
    pub(super) fn prepare_workspace_frame(&mut self, commands: &crate::GuiCommandState) -> bool {
        self.panels.plane_selection.synchronize(commands);
        let first_home = self.panels.home.observe_document(commands.document);
        self.workspace.pending_layout = self.workspace.document_dock_tabs.synchronize(
            &self.context,
            commands,
            self.panels.home.active,
        );
        let menu_shown = self.declarative.operation_dialogs.viewport_menu_shown();
        self.workspace.part_context_open = menu_shown && commands.model_face_chosen;
        let _ = first_home;
        false
    }

    pub(super) fn sync_tool_visibility(&mut self, commands: &crate::GuiCommandState) {
        let appearance = commands.appearance.as_ref();
        self.workspace.tool_visibility = crate::application::workspace_layout::ToolVisibility {
            material: self.active_shell_panel()
                == Some(crate::ShellPanelKind::MaterialAppearanceBrowser),
            appearance: appearance.is_some_and(|windows| windows.browser.is_some()),
            parameters: self.parameter_editor.is_open(),
            selection_filter: self.panels.selection_filter.is_open(),
            history: self.panels.history_browser.is_open(),
            command_window: self.declarative.command_window.is_open(),
            rule_automation: self.workspace.tool_visibility.rule_automation,
        };
    }

    pub(super) fn workspace_needs_frame(&self, home_was_active: bool) -> bool {
        self.orientation.needs_frame()
            || self.ribbon.panels.pending_layout
            || self.ribbon.needs_frame()
            || self.ribbon.customization.needs_frame()
            || self.workspace.pending_layout
            || self.panels.home.active != home_was_active
            || self.panels.home.hover_changed
            || self.panels.document_files.needs_frame()
            || self.panels.document_tabs.needs_frame()
            || self.frame_state.workspaces.needs_frame()
            || self.workspace.switcher.needs_frame()
            || self.panels.document_tabs.menu.properties.needs_frame()
    }

    /// Restore workspace docking before the first frame.
    /// Example: `engine.load_workspace_layout(&saved_bytes)?` at desktop startup.
    pub fn load_workspace_layout(&mut self, bytes: &[u8]) -> Result<(), String> {
        let settings = WorkspaceDockSettings::decode(bytes)?;
        if !settings.imgui_ini.is_empty() {
            self.context.load_ini_settings(&settings.imgui_ini);
        }
        self.restore_workspace_panels(&settings);
        self.frame_state.workspace_layout_restored = true;
        Ok(())
    }

    fn restore_workspace_panels(&mut self, settings: &WorkspaceDockSettings) {
        self.restore_workspace_flags(settings);
        self.parameter_editor.set_open(settings.parameters);
        if settings.selection_filter {
            self.panels.selection_filter.open();
        }
        if settings.history_browser {
            self.panels.history_browser.open();
        }
        if settings.command_bar {
            self.declarative.command_window.set_open(true);
        }
        if let Some(browser) = &settings.browser_panels {
            self.workspace.panels.restore(browser);
        }
    }

    fn restore_workspace_flags(&mut self, settings: &WorkspaceDockSettings) {
        self.workspace.view_cube_visible = settings.view_cube_visible;
        self.workspace.navigation_bar_visible = settings.navigation_bar_visible;
        self.workspace.status_bar_visible = settings.status_bar_visible;
        self.workspace.marking_menu_enabled = settings.marking_menu_enabled;
        self.workspace.selection_toolbar_visible = settings.selection_toolbar_visible;
        self.workspace.dock.outer_dock_anchor = settings.outer_dock_anchor.unwrap_or_default();
        self.workspace
            .set_auto_expand_representations(settings.auto_expand_representations);
    }

    /// Capture the current workspace arrangement for atomic host storage.
    /// Example: `let bytes = engine.save_workspace_layout()?` before GUI shutdown.
    pub fn save_workspace_layout(&mut self) -> Result<Vec<u8>, String> {
        let mut ini = String::new();
        self.context.save_ini_settings(&mut ini);
        let mut settings = WorkspaceDockSettings::new(ini);
        self.fill_workspace_settings(&mut settings);
        settings.encode()
    }

    fn fill_workspace_settings(&self, settings: &mut WorkspaceDockSettings) {
        settings.material_browser = false;
        settings.appearance_browser = false;
        settings.parameters = self.parameter_editor.is_open();
        settings.selection_filter = self.panels.selection_filter.is_open();
        settings.history_browser = self.panels.history_browser.is_open();
        settings.command_bar = self.declarative.command_window.is_open();
        settings.browser_panels = Some(self.workspace.panels.settings());
        settings.outer_dock_anchor =
            Some(self.workspace.dock.outer_dock_anchor).filter(|&a| a != 0);
        settings.auto_expand_representations = self.workspace.auto_expand_representations();
        settings.view_cube_visible = self.workspace.view_cube_visible;
        settings.navigation_bar_visible = self.workspace.navigation_bar_visible;
        settings.status_bar_visible = self.workspace.status_bar_visible;
        settings.marking_menu_enabled = self.workspace.marking_menu_enabled;
        settings.selection_toolbar_visible = self.workspace.selection_toolbar_visible;
    }
}

pub(super) fn workspace_pointer(context: &imgui::Context, request: &GuiFrameRequest) -> [f32; 2] {
    request
        .events
        .iter()
        .rev()
        .find_map(|event| match event {
            GuiInputEvent::PointerMoved(position) => Some(std::array::from_fn(|axis| {
                position[axis] / request.layout_scale()[axis]
            })),
            _ => None,
        })
        .unwrap_or(context.io().mouse_pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restored_settings_keep_assets_closed_on_the_first_home_frame() {
        let mut engine = GuiFrameEngine::new().unwrap();
        let settings = WorkspaceDockSettings::new(String::new()).encode().unwrap();
        engine.load_workspace_layout(&settings).unwrap();
        assert!(!engine.prepare_workspace_frame(&crate::GuiCommandState::default()));
        assert!(engine.panels.home.active);
        assert!(!engine.parameter_editor.is_open());
    }

    #[test]
    fn side_docks_keep_the_viewport_wide_and_recover_their_preferred_widths() {
        let mut engine = GuiFrameEngine::new().unwrap();
        let mut request = GuiFrameRequest {
            extent: [1440, 900],
            events: Vec::new(),
            commands: Default::default(),
            status: None,
            delta_seconds: 1. / 60.,
            framebuffer_scale: [1.; 2],
        };
        engine.frame(&request).unwrap();
        request.commands.document = Some(1);
        request.commands.authoring = crate::GuiAuthoringContext::Part;
        for width in [1440, 1100, 780, 1440] {
            request.extent[0] = width;
            let mut frame = engine.frame(&request).unwrap();
            for _ in 0..3 {
                frame = engine.frame(&request).unwrap();
            }
            let [left, _, right, _] = frame.document_area.unwrap();
            assert!(
                right - left >= (width as f32 * 0.55) as u32,
                "{width}: {left}..{right}"
            );
            if width == 1440 {
                assert!(left.abs_diff(width / 4) <= 3, "Model dock edge: {left}");
                assert!(right >= width - 4, "{right}");
            }
        }
    }

    #[test]
    fn home_in_front_of_a_part_releases_and_restores_its_dock_space() {
        let mut engine = GuiFrameEngine::new().unwrap();
        let mut request = GuiFrameRequest {
            extent: [1100, 760],
            events: Vec::new(),
            commands: Default::default(),
            status: None,
            delta_seconds: 1. / 60.,
            framebuffer_scale: [1.; 2],
        };
        engine.frame(&request).unwrap();
        request.commands.document = Some(1);
        request.commands.authoring = crate::GuiAuthoringContext::Part;
        let mut bounds = Vec::new();
        for home in [false, true, false] {
            engine.panels.home.active = home;
            let area = (0..4).map(|_| engine.frame(&request).unwrap().document_area);
            bounds.push(area.last().unwrap().unwrap());
            assert_eq!(engine.workspace.panels.model_visible(), !home);
        }
        assert_eq!(bounds[0], bounds[2]);
        assert_eq!([bounds[1][0], bounds[1][2]], [0, 1100]);
        assert_eq!(bounds[1][1], bounds[0][1]);
    }

    #[test]
    fn visibility_snapshot_tracks_each_tool_after_open_and_close() {
        let mut engine = crate::GuiFrameEngine::new().unwrap();
        engine.parameter_editor.set_open(true);
        engine.panels.selection_filter.set_open(true);
        engine.panels.history_browser.set_open(true);
        engine.sync_tool_visibility(&Default::default());
        let visible = engine.workspace.tool_visibility;
        assert!(visible.parameters && visible.selection_filter && visible.history);
        engine.parameter_editor.set_open(false);
        engine.panels.selection_filter.set_open(false);
        engine.panels.history_browser.set_open(false);
        engine.sync_tool_visibility(&Default::default());
        assert_eq!(engine.workspace.tool_visibility, Default::default());
    }

    #[test]
    fn switching_documents_restores_per_document_left_dock_tab() {
        let mut engine = GuiFrameEngine::new().unwrap();
        let part = |id: u64, name: &str| oblikovati_api::wire::DocumentInfo {
            id,
            name: name.to_owned(),
            type_: "part".to_owned(),
            ..Default::default()
        };
        let mut request = GuiFrameRequest {
            extent: [1280, 800],
            events: Vec::new(),
            commands: crate::GuiCommandState {
                document: Some(1),
                authoring: crate::GuiAuthoringContext::Part,
                documents: vec![part(1, "PartOne"), part(2, "PartTwo")],
                ..Default::default()
            },
            status: None,
            delta_seconds: 1. / 60.,
            framebuffer_scale: [1.; 2],
        };
        let tab_checked = |frame: &crate::GuiFrameOutput, name: &str| {
            frame
                .accessible_widgets
                .iter()
                .find(|w| w.role == crate::GuiAccessibleRole::Tab && w.label == name)
                .and_then(|w| w.checked)
        };
        for _ in 0..3 {
            engine.frame(&request).unwrap();
        }
        engine.workspace.panels.set_open(
            crate::application::workspace_layout::panel_tabs::DockPanel::Log,
            true,
        );
        let mut out = engine.frame(&request).unwrap();
        for _ in 0..3 {
            out = engine.frame(&request).unwrap();
        }
        // Select Log in doc 1 by clicking its tab.
        let log_tab = out
            .accessible_widgets
            .iter()
            .find(|w| w.role == crate::GuiAccessibleRole::Tab && w.label == "Log")
            .expect("Log tab")
            .bounds;
        let click_tab =
            |engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest, bounds: [f32; 4]| {
                let pos = [bounds[0] + 8., (bounds[1] + bounds[3]) * 0.5];
                request.events = vec![GuiInputEvent::PointerMoved(pos)];
                engine.frame(request).unwrap();
                request.events = vec![GuiInputEvent::PointerButton {
                    button: crate::GuiPointerButton::Left,
                    pressed: true,
                }];
                engine.frame(request).unwrap();
                request.events = vec![GuiInputEvent::PointerButton {
                    button: crate::GuiPointerButton::Left,
                    pressed: false,
                }];
                engine.frame(request).unwrap();
                request.events.clear();
                engine.frame(request).unwrap()
            };
        out = click_tab(&mut engine, &mut request, log_tab);
        assert_eq!(tab_checked(&out, "Log"), Some(true), "Log active in doc 1");

        // Switch to doc 2 and select Model.
        request.commands.document = Some(2);
        for _ in 0..2 {
            out = engine.frame(&request).unwrap();
        }
        let model_tab = out
            .accessible_widgets
            .iter()
            .find(|w| w.role == crate::GuiAccessibleRole::Tab && w.label == "Model")
            .expect("Model tab")
            .bounds;
        out = click_tab(&mut engine, &mut request, model_tab);
        assert_eq!(
            tab_checked(&out, "Model"),
            Some(true),
            "Model active in doc 2"
        );

        // Switch back to doc 1: Log must be restored automatically.
        request.commands.document = Some(1);
        for _ in 0..3 {
            out = engine.frame(&request).unwrap();
        }
        assert_eq!(
            tab_checked(&out, "Log"),
            Some(true),
            "expected Log tab restored when returning to doc 1; dock_tabs={:?}",
            engine.workspace.document_dock_tabs
        );
    }
}
