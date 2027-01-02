// SPDX-License-Identifier: GPL-2.0-only
//! The windows, task panels, and dialogs that the add-ins declare (#4411).
//!
//! The add-in describes the content and the host draws it with its own controls. The description
//! stays in the workspace; this module keeps only what the window needs between two frames.

mod browser_pane;
mod canvas;
mod containers;
mod dialogs;
pub(super) mod file_dialog;
mod front_modal;
mod grid_layout;
mod inputs;
mod layout_places;
mod lists;
mod mini_toolbar;
mod notices;
mod pen;
mod plot;
mod plot_points;
mod plot_scale;
mod prompts;
mod readouts;
#[cfg(test)]
mod tests;
mod text_drafts;
mod windows;

use self::{
    browser_pane::PanePlace, front_modal::FrontModal, layout_places::LayoutPlaces,
    text_drafts::TextDrafts, windows::AddInWindow,
};
use super::{DeclarativeGuiEvent, ShellDockEdge};
use crate::{GuiFrameEngine, dockable_lifecycle::DockRegistry, widget_abi::DockSide};
use imgui::Ui;
use oblikovati_api::wire::MiniToolbarSpec;
use oblikovati_command_core::{AddInPanelSpecs, CommandCatalog};
use std::collections::{BTreeMap, BTreeSet};

/// The add-in panels of one main window.
#[derive(Default)]
pub(crate) struct AddInPanels {
    specs: AddInPanelSpecs,
    windows: BTreeMap<String, AddInWindow>,
    panes: BTreeMap<String, PanePlace>,
    layout: LayoutPlaces,
    drafts: TextDrafts,
    front: FrontModal,
    /// Left, top, right, and bottom of the 3D view.
    area: [f32; 4],
    /// The pixels of the toolbars that follow a point of the model.
    toolbar_pixels: BTreeMap<String, [i32; 2]>,
}

impl AddInPanels {
    fn set_specs(
        &mut self,
        specs: AddInPanelSpecs,
        registry: &mut DockRegistry,
    ) -> Result<(), String> {
        self.sync_windows(&specs, registry)?;
        let kept = |id: &String| specs.browser_panes.iter().any(|pane| pane.id == *id);
        self.panes.retain(|id, _| kept(id));
        if specs.layout != self.specs.layout {
            self.layout = LayoutPlaces::of(&specs, self.area[2] - self.area[0]);
        }
        self.specs = specs;
        let open = draft_owners(&self.specs);
        self.drafts.keep_panels(|id| open.contains(id));
        Ok(())
    }

    fn sync_windows(
        &mut self,
        specs: &AddInPanelSpecs,
        registry: &mut DockRegistry,
    ) -> Result<(), String> {
        let shown = |id: &str| specs.windows.iter().any(|window| window.id == id);
        self.windows.retain(|id, _| shown(id));
        for spec in &specs.windows {
            if let Some(window) = self.windows.get(&spec.id) {
                window.set_title(spec)?;
            } else {
                let window = AddInWindow::registered(spec, registry)?;
                self.windows.insert(spec.id.clone(), window);
            }
        }
        Ok(())
    }

    pub(crate) fn set_area(&mut self, area: [f32; 4]) {
        self.area = area;
    }

    /// Give each new window its first place, before ImGui draws the dock areas.
    pub(crate) fn sync_before_docking(&mut self) {
        for spec in &self.specs.windows {
            if let Some(window) = self.windows.get_mut(&spec.id) {
                window.place(spec, &self.specs.windows);
            }
        }
        for spec in &self.specs.browser_panes {
            self.panes.entry(spec.id.clone()).or_default().follow(spec);
        }
        self.layout.follow();
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        commands: Option<&CommandCatalog>,
        out: &mut Vec<DeclarativeGuiEvent>,
    ) {
        let area = self.area;
        for spec in &self.specs.windows {
            if let Some(window) = self.windows.get(&spec.id) {
                let focused = self.layout.focuses(&windows::window_title(spec));
                window.draw(ui, (spec, focused, area), (commands, &mut self.drafts), out);
            }
        }
        for panel in &self.specs.task_panels {
            dialogs::draw_task_panel(ui, panel, (commands, &mut self.drafts), out);
        }
        self.draw_over_view(ui, out);
        self.front.draw(ui, &self.specs, &mut self.drafts, out);
    }

    fn draw_over_view(&mut self, ui: &Ui, out: &mut Vec<DeclarativeGuiEvent>) {
        let (specs, area, drafts) = (&self.specs, self.area, &mut self.drafts);
        for pane in &specs.browser_panes {
            let focused = self.layout.focuses(&browser_pane::window_title(pane));
            browser_pane::draw(ui, pane, focused, area, drafts, out);
        }
        for toolbar in &specs.mini_toolbars {
            let pixel = self.toolbar_pixels.get(&toolbar.id);
            if let Some(place) = toolbar_place(ui, toolbar, pixel, area) {
                mini_toolbar::draw(ui, toolbar, place, drafts, out);
            }
        }
        notices::draw_messages(ui, specs.messages.as_ref(), (drafts, out));
        notices::draw_tips(ui, &specs.balloon_tips, area, (drafts, out));
        notices::draw_progress(ui, &specs.progress, area, (drafts, out));
    }
}

/// The names of the panels that can have text drafts.
fn draft_owners(specs: &AddInPanelSpecs) -> BTreeSet<String> {
    let windows = specs.windows.iter().map(|panel| panel.id.clone());
    let tasks = specs.task_panels.iter().map(|panel| panel.id.clone());
    let modals = specs.modals.iter().map(|panel| panel.id.clone());
    let toolbars = specs.mini_toolbars.iter();
    let toolbars = toolbars.map(|toolbar| mini_toolbar::draft_name(&toolbar.id));
    let panes = specs.browser_panes.iter();
    let panes = panes.map(|pane| browser_pane::draft_name(&pane.id));
    let own = windows.chain(tasks).chain(modals);
    own.chain(toolbars).chain(panes).collect()
}

/// A toolbar whose model point is not in the view has no place.
fn toolbar_place(
    ui: &Ui,
    spec: &MiniToolbarSpec,
    pixel: Option<&[i32; 2]>,
    [left, top, ..]: [f32; 4],
) -> Option<[f32; 2]> {
    let scale = ui.io().display_framebuffer_scale;
    if spec.anchor.is_some() {
        let [x, y] = *pixel?;
        return Some([x as f32 / scale[0], y as f32 / scale[1]]);
    }
    let [x, y] = [spec.screen_x as f32, spec.screen_y as f32];
    Some([left + x / scale[0], top + y / scale[1]])
}

impl GuiFrameEngine {
    /// Show the panels of the add-ins from the next frame on.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_command_core::AddInPanelSpecs;
    /// use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.set_addin_panels(AddInPanelSpecs::default()).unwrap();
    /// ```
    pub fn set_addin_panels(&mut self, specs: AddInPanelSpecs) -> Result<(), String> {
        let (panels, registry) = self.addin_panel_owners();
        panels.set_specs(specs, registry)
    }

    /// Give the window pixels of the mini-toolbars that follow a point of the model. A toolbar
    /// with a point and without a pixel is hidden.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.set_mini_toolbar_pixels([("offset".to_owned(), [320, 200])].into());
    /// ```
    pub fn set_mini_toolbar_pixels(&mut self, pixels: BTreeMap<String, [i32; 2]>) {
        self.addin_panel_owners().0.toolbar_pixels = pixels;
    }

    /// Move the Model browser to an edge of the window in the next frame.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_gui::{GuiFrameEngine, ShellDockEdge};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.dock_model_browser(ShellDockEdge::Right);
    /// ```
    pub fn dock_model_browser(&mut self, edge: ShellDockEdge) {
        let (side, size) = match edge {
            ShellDockEdge::Left => (DockSide::Left, 280.),
            ShellDockEdge::Right => (DockSide::Right, 280.),
            ShellDockEdge::Bottom => (DockSide::Bottom, 200.),
        };
        self.addin_panel_owners().0.layout.move_browser(side, size);
    }
}
