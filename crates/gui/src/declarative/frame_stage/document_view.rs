// SPDX-License-Identifier: GPL-2.0-only
//! The document area: the marks over the model, the tabs, the browser, and the view controls.

use super::{DrawnView, EarlierState, FrameAreas, FrameStage};
use crate::GuiShellAction;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::application::document_tabs::previews::{PreviewKey, front_key};
use crate::application::viewport_orientation::ViewControlVisibility;
use crate::declarative::{operation_dialogs::OperationWindow, source_breadcrumb};

/// The distance of the source breadcrumb from the corner of the document area.
const SOURCE_MARGIN: f32 = 8.0;

impl FrameStage<'_> {
    pub(super) fn draw_document_view(
        &mut self,
        areas: FrameAreas,
        band_height: f32,
        earlier: EarlierState,
    ) -> DrawnView {
        let visibility = &self.workspace.object_visibility;
        let dimension_positions =
            visibility.dimension_positions(self.ui, self.request, areas.front);
        let sketch_marks =
            crate::sketch::draw_viewport_overlays(self.ui, self.request, &dimension_positions);
        let parameter_actions = self.draw_document_panels(areas, band_height, earlier);
        DrawnView {
            dimension_positions,
            sketch_marks,
            parameter_actions,
        }
    }

    fn draw_document_panels(
        &mut self,
        areas: FrameAreas,
        band_height: f32,
        earlier: EarlierState,
    ) -> Vec<crate::GuiParameterAction> {
        self.draw_tabs(areas.whole);
        self.draw_utility_panels();
        let aux = (!self.panels.home.active).then_some(areas.whole);
        self.ribbon
            .draw_aux_docks(self.ui, self.request, (band_height, aux), &mut self.actions);
        let parameter_actions = self.parameters.panel(self.ui);
        self.draw_browser(areas.front, earlier.selector_gesture);
        self.draw_view_controls(areas.front);
        self.draw_document_windows(areas.front);
        self.draw_viewport_tools(areas.front);
        parameter_actions
    }

    fn draw_tabs(&mut self, whole: WorkspaceArea) {
        self.panels
            .document_tabs
            .previews
            .synchronize(&self.request.commands);
        self.panels.document_tabs.panel(
            self.ui,
            self.request,
            self.workspace,
            (whole, self.icons),
            &mut self.panels.home,
            &mut self.actions,
        );
    }

    fn draw_utility_panels(&mut self) {
        self.take_close_requests();
        let opened = self.take_utility_requests();
        let (ui, commands) = (self.ui, &self.request.commands);
        self.panels.metadata.panel(ui, commands, &mut self.actions);
        self.panels
            .selection_filter
            .draw(ui, commands, &mut self.actions);
        self.panels
            .history_browser
            .draw(ui, commands, &mut self.actions);
        if let Some(window) = opened {
            self.surfaces.operation_dialogs.open(window);
        }
    }

    /// Take the actions that only open a window of the GUI, and return the operation window.
    fn take_utility_requests(&mut self) -> Option<OperationWindow> {
        let (mut opened, commands) = (None, &self.request.commands);
        self.actions.retain(|action| {
            match action {
                GuiShellAction::OpenSpatialCurveStyle(shown) => {
                    self.workspace.view.geometry.request_curves(shown.clone());
                }
                GuiShellAction::OpenInferenceScope | GuiShellAction::OpenPreciseInput => {
                    opened = operation_window(action);
                }
                GuiShellAction::OpenIProperties => self.panels.metadata.open(commands),
                GuiShellAction::OpenHistoryBrowser => self.panels.history_browser.open(),
                GuiShellAction::OpenSelectionFilter => self.panels.selection_filter.open(),
                _ => return true,
            }
            false
        });
        opened
    }

    /// The host closes a window of the GUI, for example with an option of a tool panel.
    fn take_close_requests(&mut self) {
        let is_close = |action: &GuiShellAction| *action == GuiShellAction::ClosePreciseInput;
        if self.actions.iter().any(is_close) {
            self.actions.retain(|action| !is_close(action));
            self.surfaces.operation_dialogs.close_precise_input();
        }
    }

    fn draw_browser(&mut self, front: WorkspaceArea, selector_gesture: bool) {
        let status = self.request.status.as_deref();
        self.workspace.panels.record_status(status);
        self.workspace.view_clicks_taken = self.orientation.owns_view_clicks();
        self.workspace.browser_panel(
            self.ui,
            &self.request.commands,
            (front, self.icons),
            selector_gesture,
            &mut self.actions,
        );
    }

    fn draw_view_controls(&mut self, front: WorkspaceArea) {
        if self.panels.home.active {
            return self.orientation.set_suspended(true);
        }
        if let Some(zoom) = self.ribbon.customization.pending_zoom.take() {
            self.orientation
                .run_zoom(zoom, self.request, &mut self.actions);
        }
        let shown = ViewControlVisibility {
            cube: self.workspace.view_cube_visible,
            navigation: self.workspace.navigation_bar_visible,
        };
        let (ui, icons, request) = (self.ui, self.icons, self.request);
        self.orientation
            .panel(ui, icons, request, front, &mut self.actions, shown);
    }

    fn draw_document_windows(&mut self, front: WorkspaceArea) {
        let (ui, commands) = (self.ui, &self.request.commands);
        let panels = &mut self.panels;
        if !panels.home.active {
            let detached = panels.document_tabs.is_detached(commands.document);
            self.state
                .workspaces
                .panel(ui, commands, front, detached, &mut self.actions);
        }
        panels
            .document_tabs
            .tiles
            .panel(ui, commands, &mut self.actions);
        self.draw_plane_selection_and_preview(front);
    }

    fn draw_plane_selection_and_preview(&mut self, front: WorkspaceArea) {
        let (ui, commands, scale) = (self.ui, &self.request.commands, self.request.layout_scale());
        let ps = &mut self.panels.plane_selection;
        ps.take_browser_choice(self.workspace, commands, &mut self.actions);
        ps.panel(ui, commands, scale, front, &mut self.actions);
        let showing = self.picture_of_front(front);
        let doc = commands.document.filter(|_| !self.panels.home.active);
        let previews = &mut self.panels.document_tabs.previews;
        previews.showing = showing;
        previews.showing_document = doc;
    }

    /// What the workspace shows, and where in window pixels, for the picture kept for its tab.
    fn picture_of_front(&self, area: WorkspaceArea) -> Option<(PreviewKey, [[f32; 2]; 2])> {
        let [x, y] = self.request.layout_scale();
        let bounds = [
            [area.left * x, area.top * y],
            [area.right * x, area.bottom * y],
        ];
        front_key(&self.request.commands, self.panels.home.active).map(|key| (key, bounds))
    }

    fn draw_viewport_tools(&mut self, front: WorkspaceArea) {
        if self.panels.home.active {
            return;
        }
        let (ui, request, actions) = (self.ui, self.request, &mut self.actions);
        crate::declarative::select_other::draw(ui, &request.commands, front, actions);
        crate::declarative::sketch_pick_cue::draw(ui, request, front, actions);
        let events = &mut self.declarative_events;
        crate::declarative::sketch3d_panels::transform_bar::draw(ui, request, front, events);
        self.surfaces
            .measure
            .draw(ui, &request.commands, front, actions);
        self.surfaces
            .subdiv_check
            .draw(ui, &request.commands, front, actions);
        self.workspace.selection_toolbar(ui, request, actions);
        let corner = [front.left, front.top].map(|side| side + SOURCE_MARGIN);
        source_breadcrumb::draw_over_sketch(ui, &request.commands, corner, actions);
    }
}

fn operation_window(action: &GuiShellAction) -> Option<OperationWindow> {
    match action {
        GuiShellAction::OpenInferenceScope => Some(OperationWindow::InferenceScope),
        GuiShellAction::OpenPreciseInput => Some(OperationWindow::PreciseInput),
        _ => None,
    }
}
