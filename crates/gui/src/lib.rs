// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-gui`: declarative `command-core` UI layer with zero hardcoded command tables,
//! zero bespoke feature dialogs, and centralized `DockableWindow` lifecycle management (T10 #4273).

mod browser;
mod chrome;
mod command_window;
mod docking;
mod engine;
mod property_panel;

pub use browser::{BrowserFeatureRow, ModelBrowserState};
pub use chrome::{
    CustomizeDialogState, GLOBAL_SEARCH_WIDGET_ID, GlobalSearchBar, MarkingMenuModel,
    QuickAccessToolbar, RibbonModel, RibbonPanelView, RibbonTabView, SearchResultItem,
};
pub use command_window::{CommandWindowLine, CommandWindowState};
pub use docking::{DockLayoutState, DockableWindow, DockableWindowId};
pub use engine::{GuiFrameEngine, GuiFrameSnapshot, GuiIntent};
pub use property_panel::{
    PropertyPanelRenderer, RenderedControl, RenderedPropertyPanel, RenderedSection,
};
