// SPDX-License-Identifier: GPL-2.0-only
//! Centralized `DockableWindow` lifecycle management guaranteeing active-tab restoration
//! on close for EVERY registered dockable window (D4, T10 #4273).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Exhaustive registry of every dockable desktop tool window.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum DockableWindowId {
    ModelBrowser,
    CommandWindow,
    PropertyPanel,
    Parameters,
    MaterialBrowser,
    AppearanceBrowser,
    OutputLog,
}

impl DockableWindowId {
    pub const ALL: &'static [Self] = &[
        Self::ModelBrowser,
        Self::CommandWindow,
        Self::PropertyPanel,
        Self::Parameters,
        Self::MaterialBrowser,
        Self::AppearanceBrowser,
        Self::OutputLog,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::ModelBrowser => "Model",
            Self::CommandWindow => "Command",
            Self::PropertyPanel => "Properties",
            Self::Parameters => "Parameters",
            Self::MaterialBrowser => "Materials",
            Self::AppearanceBrowser => "Appearances",
            Self::OutputLog => "Output",
        }
    }
}

/// Centralized dock layout state tracking open panels and active-tab focus stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DockLayoutState {
    open: BTreeMap<DockableWindowId, bool>,
    tab_stack: Vec<DockableWindowId>,
    active_tab: Option<DockableWindowId>,
    viewport_focus_restored_count: usize,
}

impl Default for DockLayoutState {
    fn default() -> Self {
        let mut open = BTreeMap::new();
        for &id in DockableWindowId::ALL {
            let default_open = matches!(
                id,
                DockableWindowId::ModelBrowser | DockableWindowId::CommandWindow
            );
            open.insert(id, default_open);
        }
        Self {
            open,
            tab_stack: vec![
                DockableWindowId::ModelBrowser,
                DockableWindowId::CommandWindow,
            ],
            active_tab: Some(DockableWindowId::ModelBrowser),
            viewport_focus_restored_count: 0,
        }
    }
}

impl DockLayoutState {
    pub fn is_open(&self, id: DockableWindowId) -> bool {
        self.open.get(&id).copied().unwrap_or(false)
    }

    pub fn active_tab(&self) -> Option<DockableWindowId> {
        self.active_tab
    }

    pub fn viewport_focus_restored_count(&self) -> usize {
        self.viewport_focus_restored_count
    }

    pub fn open_and_focus(&mut self, id: DockableWindowId) {
        self.open.insert(id, true);
        self.tab_stack.retain(|t| *t != id);
        self.tab_stack.push(id);
        self.active_tab = Some(id);
    }

    pub fn request_close(&mut self, id: DockableWindowId) {
        self.open.insert(id, false);
    }

    fn on_window_closed(&mut self, id: DockableWindowId) {
        self.tab_stack.retain(|t| *t != id);
        if self.active_tab == Some(id) {
            self.active_tab = self
                .tab_stack
                .iter()
                .rev()
                .copied()
                .find(|cand| self.is_open(*cand));
            self.viewport_focus_restored_count =
                self.viewport_focus_restored_count.saturating_add(1);
        }
    }
}

/// Single centralized dockable window wrapper. Every dockable window MUST render through
/// `DockableWindow::dockable_window` so close -> active-tab restoration is never opt-in (D4).
pub struct DockableWindow;

impl DockableWindow {
    /// Execute `render_body` when `id` is open; detect close transitions once centrally and
    /// restore the previous active dock tab automatically.
    pub fn dockable_window<R>(
        id: DockableWindowId,
        layout: &mut DockLayoutState,
        user_clicked_close: bool,
        render_body: impl FnOnce(&str) -> R,
    ) -> Option<R> {
        let was_open = layout.is_open(id);
        if !was_open {
            return None;
        }
        if user_clicked_close {
            layout.request_close(id);
        }
        let still_open = layout.is_open(id);
        if !still_open {
            layout.on_window_closed(id);
            return None;
        }
        Some(render_body(id.title()))
    }
}
