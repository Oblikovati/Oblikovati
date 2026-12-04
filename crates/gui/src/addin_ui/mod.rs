// SPDX-License-Identifier: GPL-2.0-only
//! Host-rendered add-in UI extension state for Parallel Environments, clamped 1+1+1 workspace
//! layouts, declarative dockables/task panels/modals, and 2D viewport legends (`v0.168.0`, #4261).

mod legend;
mod widgets;

pub use legend::{LegendCardLayout, layout_viewport_legend, sample_builtin_colormap};
pub use widgets::{is_v0_168_panel_widget, is_valid_docking_state, overlay_role_rgba};

use oblikovati_api::{
    types::BASE_ENVIRONMENT,
    wire::{
        DockableWindowSpec, EVENT_ENVIRONMENT_CHANGED, EVENT_MODAL_DIALOG_ACTION,
        EVENT_MODAL_DIALOG_CLOSED, EVENT_PANEL_BREADCRUMB_CLICKED, EVENT_TASK_PANEL_APPLIED,
        EVENT_THEME_CHANGED, EnvironmentChangedEvent, EnvironmentSpec, LogLineSpec,
        ModalDialogActionEvent, ModalDialogClosedEvent, ModalDialogSpec,
        PanelBreadcrumbClickedEvent, PanelControlSpec, TaskPanelAppliedEvent, TaskPanelSpec,
        ThemeChangedEvent, ThemeView, ViewportLegendSpec, WorkspaceLayoutSpec,
    },
};

/// Outbound host-to-add-in UI events emitted by v0.168.0 add-in surfaces.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiAddInUiEvent {
    EnvironmentChanged(EnvironmentChangedEvent),
    BreadcrumbClicked(PanelBreadcrumbClickedEvent),
    TaskPanelApplied(TaskPanelAppliedEvent),
    ModalAction(ModalDialogActionEvent),
    ModalClosed(ModalDialogClosedEvent),
    ThemeChanged(ThemeChangedEvent),
}

/// GUI-side state container for all v0.168.0 add-in UI surfaces and layouts.
#[derive(Default)]
pub struct GuiAddInUiState {
    parallel_environments: Vec<EnvironmentSpec>,
    active_parallel_env: Option<String>,
    workspace_layout: WorkspaceLayoutSpec,
    saved_layout: Option<WorkspaceLayoutSpec>,
    dockable_windows: Vec<DockableWindowSpec>,
    task_panels: Vec<TaskPanelSpec>,
    modal_dialogs: Vec<ModalDialogSpec>,
    legends: Vec<ViewportLegendSpec>,
    pending_events: Vec<GuiAddInUiEvent>,
}

impl GuiAddInUiState {
    /// Register or update a string-keyed Parallel Environment workbench.
    pub fn register_parallel_environment(&mut self, spec: EnvironmentSpec) {
        if let Some(existing) = self
            .parallel_environments
            .iter_mut()
            .find(|env| env.id == spec.id)
        {
            *existing = spec;
        } else {
            self.parallel_environments.push(spec);
        }
    }

    /// Enter a registered Parallel Environment, clamping its optional layout to `frame_size`.
    pub fn activate_parallel_environment(&mut self, id: &str, frame_size: [i64; 2]) -> bool {
        let Some(spec) = self
            .parallel_environments
            .iter()
            .find(|env| env.id == id)
            .cloned()
        else {
            return false;
        };
        if self.active_parallel_env.is_none() {
            self.saved_layout = Some(self.workspace_layout.clone());
        }
        self.active_parallel_env = Some(spec.id.clone());
        if let Some(layout) = spec.layout {
            self.set_workspace_layout(&layout, frame_size);
        }
        self.workspace_layout.environment_id = spec.id.clone();
        self.pending_events
            .push(GuiAddInUiEvent::EnvironmentChanged(
                EnvironmentChangedEvent {
                    type_: EVENT_ENVIRONMENT_CHANGED.into(),
                    environment: BASE_ENVIRONMENT,
                    id: spec.id,
                },
            ));
        true
    }

    /// Leave the active Parallel Environment and restore the prior workspace layout.
    pub fn exit_parallel_environment(&mut self) -> bool {
        if self.active_parallel_env.take().is_none() {
            return false;
        }
        if let Some(prior) = self.saved_layout.take() {
            self.workspace_layout = prior;
        }
        self.pending_events
            .push(GuiAddInUiEvent::EnvironmentChanged(
                EnvironmentChangedEvent {
                    type_: EVENT_ENVIRONMENT_CHANGED.into(),
                    environment: BASE_ENVIRONMENT,
                    id: String::new(),
                },
            ));
        true
    }

    /// Return the active Parallel Environment spec, if one is active.
    pub fn active_parallel_environment(&self) -> Option<&EnvironmentSpec> {
        let id = self.active_parallel_env.as_deref()?;
        self.parallel_environments.iter().find(|env| env.id == id)
    }

    /// Apply and clamp a `WorkspaceLayoutSpec` to the host's 45% side / 35% bottom bounds.
    pub fn set_workspace_layout(&mut self, layout: &WorkspaceLayoutSpec, frame_size: [i64; 2]) {
        self.workspace_layout = clamp_gui_workspace_layout(layout, frame_size[0], frame_size[1]);
    }

    /// Read the active host-clamped workspace layout.
    pub fn workspace_layout(&self) -> &WorkspaceLayoutSpec {
        &self.workspace_layout
    }

    /// Upsert a dockable window spec.
    pub fn set_dockable_window(&mut self, window: DockableWindowSpec) {
        if let Some(existing) = self
            .dockable_windows
            .iter_mut()
            .find(|item| item.id == window.id)
        {
            *existing = window;
        } else {
            self.dockable_windows.push(window);
        }
    }

    /// Patch controls inside a dockable window by `control.id`.
    pub fn patch_dockable_controls(&mut self, window_id: &str, patches: &[PanelControlSpec]) {
        if let Some(window) = self
            .dockable_windows
            .iter_mut()
            .find(|item| item.id == window_id)
        {
            widgets::patch_window_controls(window, patches);
        }
    }

    /// Append log lines to a `PanelLogView` inside a dockable window.
    pub fn append_dockable_log(
        &mut self,
        window_id: &str,
        control_id: &str,
        lines: &[LogLineSpec],
        clear: bool,
    ) -> bool {
        let Some(window) = self
            .dockable_windows
            .iter_mut()
            .find(|item| item.id == window_id)
        else {
            return false;
        };
        widgets::append_window_log(window, control_id, lines, clear)
    }

    /// Record a user click on a dockable inspector breadcrumb segment.
    pub fn click_breadcrumb(&mut self, window_id: &str, breadcrumb_id: &str) {
        self.pending_events.push(GuiAddInUiEvent::BreadcrumbClicked(
            PanelBreadcrumbClickedEvent {
                type_: EVENT_PANEL_BREADCRUMB_CLICKED.into(),
                window_id: window_id.into(),
                breadcrumb_id: breadcrumb_id.into(),
            },
        ));
    }

    /// Show or update a floating task panel (clamping width to `264..=360`).
    pub fn upsert_task_panel(&mut self, mut panel: TaskPanelSpec) {
        if panel.width_px != 0 {
            panel.width_px = panel.width_px.clamp(264, 360);
        }
        if let Some(existing) = self.task_panels.iter_mut().find(|item| item.id == panel.id) {
            *existing = panel;
        } else {
            self.task_panels.push(panel);
        }
    }

    /// Fire a `taskPanel.applied` ("+") event for an open task panel without closing it.
    pub fn apply_task_panel(&mut self, id: &str) {
        self.pending_events
            .push(GuiAddInUiEvent::TaskPanelApplied(TaskPanelAppliedEvent {
                type_: EVENT_TASK_PANEL_APPLIED.into(),
                id: id.into(),
            }));
    }

    /// Show or update a declarative centered modal dialog.
    pub fn upsert_modal_dialog(&mut self, dialog: ModalDialogSpec) {
        if let Some(existing) = self
            .modal_dialogs
            .iter_mut()
            .find(|item| item.id == dialog.id)
        {
            *existing = dialog;
        } else {
            self.modal_dialogs.push(dialog);
        }
    }

    /// Fire a non-closing modal action (`"apply"`, `"reset"`, or `"pageChanged"`).
    pub fn trigger_modal_action(&mut self, id: &str, action: &str, page_id: &str) {
        if action == "pageChanged"
            && let Some(modal) = self.modal_dialogs.iter_mut().find(|m| m.id == id)
        {
            modal.active_page_id = page_id.into();
        }
        self.pending_events
            .push(GuiAddInUiEvent::ModalAction(ModalDialogActionEvent {
                type_: EVENT_MODAL_DIALOG_ACTION.into(),
                id: id.into(),
                action: action.into(),
                page_id: page_id.into(),
            }));
    }

    /// Close a declarative modal dialog and queue its `modalDialog.closed` event.
    pub fn close_modal_dialog(&mut self, id: &str, accepted: bool) {
        self.modal_dialogs.retain(|m| m.id != id);
        self.pending_events
            .push(GuiAddInUiEvent::ModalClosed(ModalDialogClosedEvent {
                type_: EVENT_MODAL_DIALOG_CLOSED.into(),
                id: id.into(),
                accepted,
            }));
    }

    /// Create or update a 2D viewport scalar colorbar legend HUD card.
    pub fn set_legend(&mut self, legend: ViewportLegendSpec) {
        if let Some(existing) = self.legends.iter_mut().find(|item| item.id == legend.id) {
            *existing = legend;
        } else {
            self.legends.push(legend);
        }
    }

    /// Remove a 2D viewport legend HUD card by id.
    pub fn delete_legend(&mut self, id: &str) {
        self.legends.retain(|item| item.id != id);
    }

    /// Compute safe screen-space card placements for all visible viewport legends.
    pub fn legend_layouts(&self, viewport_size: [f32; 2]) -> Vec<LegendCardLayout> {
        self.legends
            .iter()
            .filter(|legend| legend.visible.as_deref().copied().unwrap_or(true))
            .enumerate()
            .map(|(idx, legend)| layout_viewport_legend(legend, viewport_size, idx))
            .collect()
    }

    /// Record a live theme switch so add-ins receive `EventThemeChanged`.
    pub fn notify_theme_changed(&mut self, theme: ThemeView) {
        self.pending_events
            .push(GuiAddInUiEvent::ThemeChanged(ThemeChangedEvent {
                type_: EVENT_THEME_CHANGED.into(),
                theme,
            }));
    }

    /// Inspect registered dockable windows.
    pub fn dockable_windows(&self) -> &[DockableWindowSpec] {
        &self.dockable_windows
    }

    /// Inspect open floating task panels.
    pub fn task_panels(&self) -> &[TaskPanelSpec] {
        &self.task_panels
    }

    /// Inspect open declarative modal dialogs.
    pub fn modal_dialogs(&self) -> &[ModalDialogSpec] {
        &self.modal_dialogs
    }

    /// Drain queued host-to-add-in UI events.
    pub fn drain_events(&mut self) -> Vec<GuiAddInUiEvent> {
        std::mem::take(&mut self.pending_events)
    }
}

/// Clamp `WorkspaceLayoutSpec` to host viewport safety bounds (side <= 45%, bottom <= 35%).
pub fn clamp_gui_workspace_layout(
    layout: &WorkspaceLayoutSpec,
    frame_width_px: i64,
    frame_height_px: i64,
) -> WorkspaceLayoutSpec {
    let mut clamped = layout.clone();
    let max_side = (frame_width_px * 45) / 100;
    let max_combined = (frame_width_px * 70) / 100;
    let max_bottom = (frame_height_px * 35) / 100;
    if clamped.left_width_px > 0 {
        clamped.left_width_px = clamped.left_width_px.clamp(160, max_side.max(160));
    }
    if clamped.right_width_px > 0 {
        clamped.right_width_px = clamped.right_width_px.clamp(200, max_side.max(200));
    }
    if clamped.left_width_px > 0
        && clamped.right_width_px > 0
        && clamped.left_width_px + clamped.right_width_px > max_combined
        && max_combined > 0
    {
        let total = clamped.left_width_px + clamped.right_width_px;
        clamped.left_width_px = (clamped.left_width_px * max_combined) / total;
        clamped.right_width_px = max_combined - clamped.left_width_px;
    }
    if clamped.bottom_height_px > 0 {
        clamped.bottom_height_px = clamped.bottom_height_px.clamp(100, max_bottom.max(100));
    }
    if clamped.viewport_split_ratio != 0.0 {
        clamped.viewport_split_ratio = clamped.viewport_split_ratio.clamp(0.2, 0.8);
    }
    clamped
}

#[cfg(test)]
mod tests;
