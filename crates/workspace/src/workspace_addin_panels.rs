// SPDX-License-Identifier: GPL-2.0-only
//! The add-in panels for the window, and the way back of what a person does in them (#4411).

use crate::{workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::wire::WorkspaceLayoutSpec;
use oblikovati_command_core::{AddInPanelEvent, AddInPanelSpecs};
use oblikovati_storage::DocumentFiles;

/// The state of the add-in panels at one time. Two equal values show the same panels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AddInPanelRevision {
    changes: u64,
    environment: Option<String>,
    layout: WorkspaceLayoutSpec,
}

impl WorkspaceState {
    /// Give the events of the panel store to the add-ins.
    pub(crate) fn tell_panel_events(&mut self) {
        for event in self.wire_extensions.panels.take_events() {
            self.publish_addin_event(&event);
        }
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The panels that the window must draw, or `None` when `known` is still correct.
    /// A table can have many rows, thus the window must not copy the panels for each frame.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{AddInPanelRevision, MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.addin_panels(&AddInPanelRevision::default()).is_none());
    /// ```
    pub fn addin_panels(
        &mut self,
        known: &AddInPanelRevision,
    ) -> Option<(AddInPanelRevision, AddInPanelSpecs)> {
        let state = &mut self.state;
        let tool = state.repl.active_tool().map(|tool| tool.command_id());
        if state.wire_extensions.panels.follow_tool(tool) {
            state.wire_extensions.scene_gizmos.drop_command_gizmos();
        }
        let current = current_panel_revision(state);
        if *known == current {
            return None;
        }
        let mut specs = state
            .wire_extensions
            .panels
            .shown(current.environment.as_deref());
        specs.layout.clone_from(&current.layout);
        Some((current, specs))
    }
}

fn current_panel_revision(state: &crate::workspace_state::WorkspaceState) -> AddInPanelRevision {
    let panels = &state.wire_extensions.panels;
    let stores = &state.shell.stores;
    let environment = &stores.active_parallel_env;
    // A layout can belong to one environment only.
    let here = |id: &str| id.is_empty() || environment.as_deref() == Some(id);
    let layout = Some(&stores.workspace_layout).filter(|one| here(&one.environment_id));
    AddInPanelRevision {
        changes: panels.revision(),
        environment: environment.clone(),
        layout: layout.cloned().unwrap_or_default(),
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// Apply what a person did in an add-in panel, and tell it to the add-ins.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::AddInPanelEvent;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let closed = AddInPanelEvent::WindowClosed { window: "absent".into() };
    /// assert!(workspace.apply_addin_panel_event(closed).is_err());
    /// ```
    pub fn apply_addin_panel_event(&mut self, event: AddInPanelEvent) -> Result<(), String> {
        let state = &mut self.state;
        if let AddInPanelEvent::HelpRequested { context } = &event {
            let help = &mut state.wire_extensions.host_services;
            return help
                .request_context_help(context)
                .map_err(|cause| cause.to_string());
        }
        let selected = state.selection.items();
        let done = state.wire_extensions.panels.apply(event, selected);
        state.tell_panel_events();
        done.map_err(|cause| cause.to_string())
    }

    /// The help page that an add-in or a person asked for; the window opens it one time.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(workspace.take_help_address(), None);
    /// ```
    pub fn take_help_address(&mut self) -> Option<String> {
        self.state.wire_extensions.host_services.take_help_address()
    }
}
