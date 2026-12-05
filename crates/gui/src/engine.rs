// SPDX-License-Identifier: GPL-2.0-only
//! Top-level `GuiFrameEngine` composing Ribbon, QAT, Marking Menu, Global Search Bar,
//! Docked Command Window, Model Browser, generic Property Panel, and centralized `DockableWindow`.

use crate::{
    browser::ModelBrowserState,
    chrome::{
        CustomizeDialogState, GlobalSearchBar, MarkingMenuModel, QuickAccessToolbar, RibbonModel,
    },
    command_window::CommandWindowState,
    docking::{DockLayoutState, DockableWindow, DockableWindowId},
    property_panel::{PropertyPanelRenderer, RenderedPropertyPanel},
};
use oblikovati_api::types::Environment;
use oblikovati_command_core::{CommandCatalog, CommandLine, KeyRouteDecision, PropertyPanelSpec};
use oblikovati_foundation::FeatureId;

/// User intent emitted by the GUI layer for the thin desktop host to execute on `Workspace`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiIntent {
    ExecuteCommand(String),
    SubmitCommandLine(String),
    EditFeature(FeatureId),
    ToggleSuppressFeature { id: FeatureId, suppressed: bool },
    DeleteFeature(FeatureId),
    PanelFieldEdit { field: String, value: String },
    ToolConfirm,
    ToolApplyAndNew,
    ToolCancel,
    RestoreViewportFocus,
}

/// Complete declarative snapshot of one rendered desktop UI frame.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiFrameSnapshot {
    pub ribbon: RibbonModel,
    pub marking_menu: MarkingMenuModel,
    pub open_windows: Vec<DockableWindowId>,
    pub active_dock_tab: Option<DockableWindowId>,
    pub property_panel: Option<RenderedPropertyPanel>,
}

/// Stateful desktop UI frame engine backed strictly by `oblikovati-command-core`.
#[derive(Clone, Debug)]
pub struct GuiFrameEngine {
    pub dock: DockLayoutState,
    pub qat: QuickAccessToolbar,
    pub search: GlobalSearchBar,
    pub command_window: CommandWindowState,
    pub browser: ModelBrowserState,
    pub customize: CustomizeDialogState,
}

impl Default for GuiFrameEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl GuiFrameEngine {
    pub fn new() -> Self {
        Self {
            dock: DockLayoutState::default(),
            qat: QuickAccessToolbar::default(),
            search: GlobalSearchBar::new(),
            command_window: CommandWindowState::default(),
            browser: ModelBrowserState::default(),
            customize: CustomizeDialogState::default(),
        }
    }

    /// Translate a `KeyboardRouter` decision into GUI focus updates and/or `GuiIntent`s.
    pub fn handle_key_decision(
        &mut self,
        decision: KeyRouteDecision,
        cmdline: &CommandLine,
        catalog: &CommandCatalog,
    ) -> Option<GuiIntent> {
        match decision {
            KeyRouteDecision::InvokeOperation { command_id, .. } => {
                Some(GuiIntent::ExecuteCommand(command_id))
            }
            KeyRouteDecision::BeginCommandTyping(ch) => {
                self.dock.open_and_focus(DockableWindowId::CommandWindow);
                self.command_window.seed_typing(ch, cmdline, catalog);
                None
            }
            KeyRouteDecision::RouteToModalText
            | KeyRouteDecision::RouteToToolDimensionBox
            | KeyRouteDecision::RouteToKeyTips
            | KeyRouteDecision::Unhandled => None,
        }
    }

    /// Build one complete declarative UI frame via centralized `DockableWindow::dockable_window`.
    pub fn build_frame(
        &mut self,
        catalog: &CommandCatalog,
        cmdline: &CommandLine,
        environment: Environment,
        active_panel: Option<&PropertyPanelSpec>,
        closing_window: Option<DockableWindowId>,
    ) -> GuiFrameSnapshot {
        self.command_window.sync_from_cmdline(cmdline, catalog);
        if active_panel.is_some() && closing_window != Some(DockableWindowId::PropertyPanel) {
            self.dock.open_and_focus(DockableWindowId::PropertyPanel);
        }

        let mut open_windows = Vec::new();
        let mut rendered_panel = None;

        for &id in DockableWindowId::ALL {
            let close_this = closing_window == Some(id);
            let shown = DockableWindow::dockable_window(id, &mut self.dock, close_this, |_| {
                if id == DockableWindowId::PropertyPanel {
                    rendered_panel = active_panel.map(PropertyPanelRenderer::render);
                }
            });
            if shown.is_some() {
                open_windows.push(id);
            }
        }

        GuiFrameSnapshot {
            ribbon: RibbonModel::from_catalog(catalog, environment),
            marking_menu: MarkingMenuModel::from_catalog(catalog, environment),
            open_windows,
            active_dock_tab: self.dock.active_tab(),
            property_panel: rendered_panel,
        }
    }
}
