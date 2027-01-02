// SPDX-License-Identifier: GPL-2.0-only
//! Register each owner with the GUI-owned dock lifecycle.
use super::{GuiCommandState, GuiFrameEngine, GuiShellAction};

pub(super) fn register(engine: &mut GuiFrameEngine) -> Result<(), String> {
    register_application_windows(engine)?;
    register_model_windows(engine)
}
fn register_application_windows(engine: &mut GuiFrameEngine) -> Result<(), String> {
    let registry = &mut engine.panels.dock_lifecycle;
    engine.parameter_editor.register_dockables(registry)?;
    engine.ribbon.customization.register_dockable(registry)?;
    engine.ribbon.team_web.register_dockable(registry)?;
    engine.panels.preferences.register_dockable(registry)?;
    engine.orientation.register_dockables(registry)?;
    engine.workspace.register_dockables(registry)?;
    Ok(())
}
fn register_model_windows(engine: &mut GuiFrameEngine) -> Result<(), String> {
    let registry = &mut engine.panels.dock_lifecycle;
    engine.panels.document_files.register_dockables(registry)?;
    engine.panels.home.register_dockables(registry)?;
    engine
        .panels
        .document_tabs
        .menu
        .properties
        .register_dockable(registry)?;
    engine
        .frame_state
        .dimension_value_editor
        .register_dockables(registry)?;
    engine.panels.theme_editor.register_dockable(registry)?;
    engine.panels.metadata.register_dockable(registry)?;
    engine.panels.history_browser.register_dockable(registry)?;
    engine.panels.selection_filter.register_dockable(registry)?;
    engine.declarative.register_dockables(registry)
}

#[cfg(test)]
pub(crate) fn owner_types(engine: &GuiFrameEngine) -> std::collections::BTreeSet<&'static str> {
    engine.panels.dock_lifecycle.owner_types()
}

#[cfg(test)]
pub(crate) fn owner_instance_counts(
    engine: &GuiFrameEngine,
) -> std::collections::BTreeMap<&'static str, usize> {
    engine.panels.dock_lifecycle.owner_instance_counts()
}

#[cfg(test)]
pub(crate) fn registered_windows(
    engine: &GuiFrameEngine,
) -> Vec<(
    String,
    &'static str,
    crate::dockable_lifecycle::DockableState,
)> {
    engine.panels.dock_lifecycle.registered_windows()
}

impl GuiFrameEngine {
    pub(super) fn dock_editor_consumed_escape(&self) -> bool {
        self.frame_state.dimension_value_editor.had_keyboard()
            || self.declarative.command_window.had_keyboard()
            || self.workspace.browser_has_inline_rename()
    }

    pub(super) fn prepare_dock_owners(
        &mut self,
        state: &GuiCommandState,
        _actions: &mut Vec<GuiShellAction>,
    ) {
        self.prepare_application_docks(state);
        self.prepare_model_docks(state);
    }
    fn prepare_application_docks(&mut self, state: &GuiCommandState) {
        self.ribbon.customization.sync_before_docking(state);
        self.workspace
            .sync_before_docking(state, self.panels.home.active);
        self.panels.home.sync_before_docking();
        self.panels
            .document_tabs
            .menu
            .properties
            .sync_before_docking(state);
    }
    /// The add-in panels and the registry that must know their windows.
    pub(crate) fn addin_panel_owners(
        &mut self,
    ) -> (
        &mut crate::declarative::AddInPanels,
        &mut crate::dockable_lifecycle::DockRegistry,
    ) {
        (
            &mut self.declarative.addin_panels,
            &mut self.panels.dock_lifecycle,
        )
    }
    pub(crate) fn viewport_legends(&mut self) -> &mut crate::declarative::ViewportLegends {
        &mut self.declarative.viewport_legends
    }
    fn prepare_model_docks(&mut self, state: &GuiCommandState) {
        self.declarative.addin_panels.sync_before_docking();
        self.declarative
            .operation_dialogs
            .sync_before_docking(state);
        self.panels.metadata.sync_before_docking(state);
        self.frame_state
            .dimension_value_editor
            .sync_before_docking(state);
        self.orientation.set_suspended(self.panels.home.active);
        self.panels
            .preferences
            .sync_before_docking(state, self.panels.home.active);
    }
}
