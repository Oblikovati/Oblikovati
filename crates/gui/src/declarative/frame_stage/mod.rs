// SPDX-License-Identifier: GPL-2.0-only
//! The stages that draw one frame of the shell, in the order that Dear ImGui needs: a later window
//! is in front of an earlier one, and it reads what the earlier one decided.

mod completion;
mod document_view;
mod owner_panels;
mod shell_bands;

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::application::workspace_layout::{ToolVisibility, WorkspaceLayout};
use crate::{GuiFrameRequest, GuiShellAction};
use imgui::Ui;

/// What the engine reads before Dear ImGui opens the frame.
pub(crate) struct FrameStart {
    pub seed_asset_dock: bool,
    pub keys: crate::frame_keys::FrameKeys,
    /// The tool windows that were open before the ribbon could change them.
    pub was_open: ToolVisibility,
}

/// The parts of the engine that draw in a frame. The Dear ImGui context is not one of them,
/// because `ui` borrows it until the frame ends.
pub(crate) struct FrameStage<'a> {
    pub ui: &'a Ui,
    pub request: &'a GuiFrameRequest,
    pub actions: Vec<GuiShellAction>,
    pub declarative_events: Vec<super::DeclarativeGuiEvent>,
    pub icons: &'a crate::icons::GuiRibbonIcons,
    pub dock_lifecycle: &'a mut crate::dockable_lifecycle::DockRegistry,
    pub workspace: &'a mut WorkspaceLayout,
    pub files: &'a mut crate::files::GuiDocumentFiles,
    pub home: &'a mut crate::application::home_recent_documents::HomeWorkspace,
    pub ribbon: &'a mut crate::ribbon::DocumentRibbon,
    pub surfaces: &'a mut super::EngineDeclarativeDocks,
    pub parameters: &'a mut crate::parameters::GuiParameterEditor,
    pub theme_editor: &'a mut crate::theme_editor::GuiThemeEditor,
    pub preferences: &'a mut crate::ui_scale::GuiScalePreferences,
    pub quick_access: &'a mut crate::application::quick_access_toolbar::QuickAccessToolbar,
    pub command_search: &'a mut crate::declarative::CatalogCommandSearch,
    pub plane_selection:
        &'a mut crate::application::quick_access_toolbar::plane_selection::PlaneSelection,
    pub selection_filter: &'a mut crate::selection_filter::SelectionFilterPanel,
    pub history: &'a mut crate::history_browser::HistoryBrowser,
    pub metadata: &'a mut crate::application::document_metadata::MetadataEditor,
    pub tabs: &'a mut crate::document_tabs::DocumentTabs,
    pub workspaces: &'a mut crate::application::document_creation::workspaces::DocumentWorkspaces,
    pub orientation: &'a mut crate::application::viewport_orientation::OrientationControl,
    pub dimension_editor: &'a mut crate::sketch::dimension_edit::GuiDimensionValueEditor,
    pub window_frame: &'a mut crate::window_frame::FrameInteraction,
    pub accessible_focus: &'a mut Option<crate::GuiAccessibleFocus>,
    pub selector_gesture: &'a mut bool,
    pub extrusion_shortcut: &'a mut bool,
    pub popup_was_open: &'a mut bool,
}

/// The place of the document in this frame.
#[derive(Clone, Copy)]
struct FrameAreas {
    /// The area between the docks, for all windows.
    whole: WorkspaceArea,
    /// The part of the window in front.
    front: WorkspaceArea,
}

/// The state of the shell before a control of this frame changes it.
#[derive(Clone, Copy)]
struct EarlierState {
    home_active: bool,
    selector_gesture: bool,
}

/// What the bands around the document leave for it.
struct DrawnShell {
    window_action: Option<crate::GuiWindowAction>,
    window_controls: crate::GuiWindowControls,
    band_height: f32,
    areas: FrameAreas,
}

/// What the stages of the document view give to later stages and to the host.
struct DrawnView {
    dimension_positions: Vec<Option<crate::dimension_labels::LabelPosition>>,
    sketch_marks: Vec<crate::GuiSketchMark>,
    parameter_actions: Vec<crate::GuiParameterAction>,
}

/// The result of all stages, for the output of the engine.
pub(crate) struct DrawnFrame {
    pub window_action: Option<crate::GuiWindowAction>,
    pub window_controls: crate::GuiWindowControls,
    pub actions: Vec<GuiShellAction>,
    pub declarative_events: Vec<super::DeclarativeGuiEvent>,
    pub parameter_actions: Vec<crate::GuiParameterAction>,
    pub sketch_marks: Vec<crate::GuiSketchMark>,
    pub sketch_double_click: bool,
    pub popup_open: bool,
    pub cancelled_pick: bool,
    pub docks_changed: bool,
    pub home_was_active: bool,
    pub area: WorkspaceArea,
}

impl FrameStage<'_> {
    /// Draw all stages. Example: `engine.frame_stage(request, actions).draw(start, None)?`.
    pub(crate) fn draw(
        mut self,
        start: &FrameStart,
        context: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> Result<DrawnFrame, String> {
        let earlier = self.open()?;
        let shell = self.draw_shell(start, earlier, context)?;
        let front = shell.areas.front;
        let view = self.draw_document_view(shell.areas, shell.band_height, earlier);
        self.draw_owner_panels(front, &view.dimension_positions, &start.keys)?;
        let (events, flags) = self.finish_frame(front, context)?;
        Ok(build_drawn_frame(
            (earlier, shell, view),
            (self.actions, events),
            flags,
        ))
    }

    fn finish_frame(
        &mut self,
        front: WorkspaceArea,
        context: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> Result<(Vec<crate::DeclarativeGuiEvent>, FinishFlags), String> {
        let cancelled_pick = self.settle_actions();
        let dialogs = self.draw_dialogs();
        let mut events = std::mem::take(&mut self.declarative_events);
        events.extend(self.draw_surfaces(front, context));
        let docks_changed = self.dock_lifecycle.reconcile_native_tabs(self.ui)?;
        Ok((events, (cancelled_pick, dialogs, docks_changed)))
    }

    fn draw_shell(
        &mut self,
        start: &FrameStart,
        earlier: EarlierState,
        context: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> Result<DrawnShell, String> {
        self.ribbon.panels.command_panel = self.surfaces.property_panel.bounds();
        let band_height = self.draw_ribbon(context);
        self.follow_tool_windows(start.was_open);
        let (window_action, window_controls) = self.draw_window_frame();
        self.answer_quick_access();
        self.draw_status(earlier.home_active);
        let areas = self.dock_workspace(earlier, band_height, start.seed_asset_dock)?;
        Ok(DrawnShell {
            window_action,
            window_controls,
            band_height,
            areas,
        })
    }
}

fn build_drawn_frame(
    (earlier, shell, view): (EarlierState, DrawnShell, DrawnView),
    (actions, declarative_events): (Vec<GuiShellAction>, Vec<crate::DeclarativeGuiEvent>),
    (cancelled_pick, (popup_open, sketch_double_click), docks_changed): (bool, (bool, bool), bool),
) -> DrawnFrame {
    DrawnFrame {
        window_action: shell.window_action,
        window_controls: shell.window_controls,
        actions,
        declarative_events,
        parameter_actions: view.parameter_actions,
        sketch_marks: view.sketch_marks,
        sketch_double_click,
        popup_open,
        cancelled_pick,
        docks_changed,
        home_was_active: earlier.home_active,
        area: shell.areas.front,
    }
}

type FinishFlags = (bool, (bool, bool), bool);
