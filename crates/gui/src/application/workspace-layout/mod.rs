// SPDX-License-Identifier: GPL-2.0-only
//! Panel visibility and the model browser's dock; the viewport fills whatever they leave free.
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Ui, WindowFlags};

pub(crate) mod body_properties;
pub(crate) mod browser_feature;
pub(crate) mod browser_origin;
#[path = "browser_view.rs"]
pub(crate) mod browser_view;
pub(crate) mod document_dock_tabs;
mod menus;
pub(crate) mod object_visibility;
#[path = "panel_tabs.rs"]
pub(crate) mod panel_tabs;
#[path = "status_bar.rs"]
pub(crate) mod status_bar;
/// The document tab row and the gap above it.
use crate::document_tabs::TAB_STRIP_HEIGHT;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ToolVisibility {
    pub material: bool,
    pub appearance: bool,
    pub parameters: bool,
    pub selection_filter: bool,
    pub history: bool,
    pub command_window: bool,
    pub rule_automation: bool,
}

#[derive(Debug, Default)]
pub(crate) struct WorkspaceDockMetrics {
    outer_center: Option<WorkspaceArea>,
    outer_bottom_docked: bool,
    pub(crate) outer_bottom_span: Option<[f32; 2]>,
    pub(crate) outer_dock_anchor: u32,
    origin_selection_document: Option<u64>,
    /// What a docked ribbon takes from each side of the window.
    ribbon_left: f32,
    ribbon_right: f32,
}

#[derive(Debug)]
pub(crate) struct WorkspaceLayout {
    pub panels: panel_tabs::DockPanels,
    pub document_dock_tabs: document_dock_tabs::DocumentDockTabs,
    pub tool_visibility: ToolVisibility,
    pub object_visibility: object_visibility::ObjectVisibility,
    pub tabs_visible: bool,
    pub view_cube_visible: bool,
    pub navigation_bar_visible: bool,
    pub status_bar_visible: bool,
    pub marking_menu_enabled: bool,
    pub selection_toolbar_visible: bool,
    /// GUI frames follow events, and a dropped panel takes its geometry in the next frame.
    pub pending_layout: bool,
    pub switcher: crate::application::document_tabs::WindowSwitcher,
    pub(crate) view: browser_view::BrowserView,
    /// A navigation command owns the next click on the view, not the browser's selection.
    pub view_clicks_taken: bool,
    pub part_context_open: bool,
    pub(crate) dock: WorkspaceDockMetrics,
}
impl Default for WorkspaceLayout {
    fn default() -> Self {
        Self {
            panels: Default::default(),
            document_dock_tabs: Default::default(),
            tool_visibility: Default::default(),
            object_visibility: Default::default(),
            tabs_visible: true,
            view_cube_visible: true,
            navigation_bar_visible: true,
            status_bar_visible: true,
            marking_menu_enabled: true,
            selection_toolbar_visible: true,
            pending_layout: false,
            switcher: Default::default(),
            view: Default::default(),
            view_clicks_taken: false,
            part_context_open: false,
            dock: Default::default(),
        }
    }
}
impl WorkspaceLayout {
    /// Inspect test-only browser geometry; example: `layout.test_browser_view()`.
    #[cfg(test)]
    pub(crate) fn test_browser_view(&self) -> &browser_view::BrowserView {
        &self.view
    }
    pub(crate) fn auto_expand_representations(&self) -> bool {
        self.view.auto_expand_representations()
    }
    pub(crate) fn set_auto_expand_representations(&mut self, enabled: bool) {
        self.view.set_auto_expand_representations(enabled);
    }
    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.panels.register_dockables(registry)?;
        self.view.body_properties.register_dockable(registry)?;
        self.view.feature_properties.register_dockable(registry)?;
        self.view.geometry.register_dockable(registry)?;
        self.view.relationships.register_dockable(registry)?;
        self.view.find.register_dockable(registry)
    }
    /// Clear a browser origin selection when its document changes; example: `layout.sync_origin_document(Some(1))`.
    pub(crate) fn sync_origin_document(&mut self, document: Option<u64>) {
        if self.dock.origin_selection_document != document {
            self.view.selected_origin_row = None;
            self.view.focused_origin_row = None;
            self.view.origin_folder_chosen = false;
            self.dock.origin_selection_document = document;
        }
    }
    /// Let go of the chosen row of the Origin branch; example: `layout.forget_origin_row()`.
    pub(crate) fn forget_origin_row(&mut self) {
        self.view.selected_origin_row = None;
        self.view.focused_origin_row = None;
    }
    /// Consume a selected origin plane; example: `layout.take_selected_origin_plane()`.
    pub(crate) fn take_selected_origin_plane(&mut self) -> Option<crate::GuiOriginPlaneKind> {
        let row = self.view.selected_origin_row?;
        let plane = browser_origin::origin_plane_at_row(row)?;
        self.view.selected_origin_row = None;
        Some(plane)
    }
    /// Open the Model Browser's tree filter; example: `layout.request_browser_search()`.
    pub(crate) fn request_browser_search(&mut self) {
        self.panels.open_panel(panel_tabs::DockPanel::Model);
        self.view.open_search();
        self.pending_layout = true;
    }
    /// True from the frame browser search is requested until the field loses focus (#4447).
    pub(crate) fn search_wants_text(&self) -> bool {
        self.view.search_wants_text()
    }
    pub(crate) fn browser_has_inline_rename(&self) -> bool {
        self.view.has_inline_rename()
    }
    /// Open the tree options from the Model dock tab.
    pub(crate) fn request_browser_menu(&mut self) {
        self.view.menu_requested = true;
        self.pending_layout = true;
    }
    /// Open the Find criteria dialog; example: `layout.request_find()`.
    pub(crate) fn request_find(&mut self) {
        self.view.find.request();
    }
    fn draw_find(&mut self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if let Some(browser) = &state.browser {
            self.view.find.panel(ui, state, browser, actions);
        }
    }
    fn draw_browser_dialogs(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(browser) = &state.browser else {
            return;
        };
        let _document = ui.push_id(format!("document-{:?}", state.document));
        self.view.dialogs(ui, state, browser, actions);
        self.pending_layout |= self.view.needs_frame();
    }
    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState, home_active: bool) {
        if crate::browser::found_row::new_row(state).is_some() {
            self.panels.open_panel(panel_tabs::DockPanel::Model);
        }
        self.panels.sync_dock_states(home_active);
        self.view.sync_before_docking(state);
    }
    pub(crate) fn draw_status(
        &self,
        ui: &Ui,
        request: &crate::GuiFrameRequest,
        home: bool,
        (alias, distance): (Option<&str>, Option<&str>),
        update_badge: Option<&str>,
    ) -> bool {
        if self.status_bar_visible {
            status_bar::status_bar(ui, request, home, alias, distance, update_badge)
        } else {
            false
        }
    }
    pub(crate) fn browser_consumed_arrow(&self) -> bool {
        self.view.arrow_consumed
    }
    pub(crate) fn feature_keyboard_focus(&self) -> bool {
        self.view.feature_keyboard_focus
    }
    /// A chosen row of the browser follows the arrow keys.
    pub(crate) fn browser_has_arrows(&self) -> bool {
        self.view.feature_keyboard_focus || self.view.origin_keyboard_focus
    }
    /// Draw the mini-toolbar when its workspace preference allows it. The menu of a face takes
    /// its place. Example: `layout.selection_toolbar(ui, request, actions)`.
    pub(crate) fn selection_toolbar(
        &self,
        ui: &Ui,
        request: &crate::GuiFrameRequest,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.selection_toolbar_visible && !self.part_context_open {
            browser_feature::selection_toolbar(ui, request, actions);
        }
    }
    /// Show the origin items in the view; example: each frame, under the panels.
    pub(crate) fn draw_origin_items(&mut self, ui: &Ui, request: &crate::GuiFrameRequest) {
        self.view.layout_scale = request.layout_scale();
        let (vis, obj) = (&request.commands.origin_visibility, &self.object_visibility);
        let shown = oblikovati_command_core::OriginItem::ALL
            .into_iter()
            .enumerate()
            .filter(|(row, item)| vis.is_visible(*item) && obj.shows_origin_row(*row))
            .map(|(row, _)| row);
        browser_origin::draw_origin_items(ui, request, shown, &self.view);
    }
    pub(crate) fn reserve_for_ribbon(&mut self, left: f32, right: f32) {
        self.dock.ribbon_left = left;
        self.dock.ribbon_right = right;
    }
    /// The panel dock fills the region below the ribbon and above the status bar.
    /// Example: `layout.outer_area([1440., 900.], 120.)` after reserving ribbon margins.
    pub(crate) fn outer_area(
        &self,
        display: [f32; 2],
        band_height: f32,
    ) -> crate::application::document_creation::workspaces::WorkspaceArea {
        crate::application::document_creation::workspaces::WorkspaceArea {
            left: self.dock.ribbon_left,
            top: band_height,
            right: display[0] - self.dock.ribbon_right,
            bottom: display[1]
                - self.status_height()
                - if self.dock.outer_bottom_docked {
                    self.tab_height()
                } else {
                    0.
                },
        }
    }
    /// Record the outer dock's central area for workspace layout.
    /// Example: `layout.set_outer_center(area, root)` after drawing the outer dock.
    pub(crate) fn set_outer_center(
        &mut self,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
        root: crate::application::document_creation::workspaces::WorkspaceArea,
    ) {
        let bottom_docked = area.bottom < root.bottom - 1.;
        self.pending_layout |= bottom_docked != self.dock.outer_bottom_docked;
        self.dock.outer_bottom_docked = bottom_docked;
        self.dock.outer_center = Some(area);
    }
    /// The horizontal span left by docked panels.
    /// Example: `layout.tab_span(1440.)` after the dockspace has been drawn.
    pub(crate) fn tab_span(&self, display_width: f32) -> (f32, f32) {
        let left = self
            .dock
            .outer_center
            .map_or(self.dock.ribbon_left, |area| area.left);
        let right = self
            .dock
            .outer_center
            .map_or(display_width - self.dock.ribbon_right, |area| area.right);
        (left, (right - left).max(1.))
    }
    /// Align the tab row with the dock directly above it.
    /// Example: `layout.document_tab_span(1440., viewport)` after drawing the dockspaces.
    pub(crate) fn document_tab_span(
        &self,
        display_width: f32,
        viewport: crate::application::document_creation::workspaces::WorkspaceArea,
    ) -> (f32, f32) {
        if self.dock.outer_bottom_docked
            && let Some([left, right]) = self.dock.outer_bottom_span
        {
            let start = left.max(self.dock.ribbon_left);
            let end = right.min(display_width - self.dock.ribbon_right);
            if start < end {
                return (start, end - start);
            }
        }
        (viewport.left, (viewport.right - viewport.left).max(1.))
    }
    /// Reserve the tab row only while tabs are visible; example: `layout.tab_height()`.
    pub(crate) fn tab_height(&self) -> f32 {
        if self.tabs_visible {
            TAB_STRIP_HEIGHT
        } else {
            0.
        }
    }
    /// Reserve space only while the status bar is visible; example: `layout.status_height()`.
    pub(crate) fn status_height(&self) -> f32 {
        if self.status_bar_visible {
            status_bar::STATUS_BAR_HEIGHT
        } else {
            0.
        }
    }
    /// Find the top of the bottom tab row; example: `layout.tab_top(900.)`.
    pub(crate) fn tab_top(&self, height: f32) -> f32 {
        let bottom = if self.dock.outer_bottom_docked {
            height - self.status_height()
        } else {
            self.dock
                .outer_center
                .map_or(height - self.status_height(), |area| area.bottom)
        };
        (bottom - self.tab_height()).max(0.)
    }
    /// The screen area left for a document after the browser, tabs and ribbon band.
    /// Example: `layout.document_area([1440., 900.], 120.)`.
    pub(crate) fn document_area(
        &self,
        display: [f32; 2],
        band_height: f32,
    ) -> crate::application::document_creation::workspaces::WorkspaceArea {
        let (left, width) = self.tab_span(display[0]);
        crate::application::document_creation::workspaces::WorkspaceArea {
            left,
            top: self.dock.outer_center.map_or(band_height, |area| area.top),
            right: left + width,
            bottom: if self.dock.outer_bottom_docked {
                self.dock
                    .outer_center
                    .map_or(self.tab_top(display[1]), |area| area.bottom)
            } else {
                self.tab_top(display[1])
            },
        }
    }
}
fn panel_launcher_flags() -> WindowFlags {
    WindowFlags::NO_DECORATION
        | WindowFlags::NO_BACKGROUND
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_DOCKING
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
}
#[cfg(test)]
mod tests;
