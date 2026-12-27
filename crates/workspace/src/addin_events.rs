// SPDX-License-Identifier: GPL-2.0-only
//! The events of the workspace and of the window as the JSON that `ObkAddInNotify` gets (#4387).
//!
//! A handler has no path to an add-in, because the add-ins run on a different thread. Each event
//! thus waits here until the window delivers it, in the order of its cause.

use crate::{
    events::{DomainEvent, DomainEventBus, EventSubscription},
    session::OpenDocument,
    workspace::Workspace,
    workspace_state::WorkspaceState,
};
use oblikovati_api::wire::{
    CommandStartedEvent, EVENT_COMMAND_ENDED, EVENT_COMMAND_STARTED, EVENT_DOCUMENT_ACTIVATED,
    EVENT_DOCUMENT_CLOSED, EVENT_DOCUMENT_CREATED, EVENT_DOCUMENT_OPENED,
    EVENT_ENVIRONMENT_CHANGED, EVENT_MODEL_CHANGED, EVENT_SELECTION_CHANGED,
    EnvironmentChangedEvent, ExecuteCommandArgs, ModelChangedEvent, SelectionChangedEvent,
};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};

/// A host without a window delivers no events, thus the queue must have a limit.
const MAX_WAITING_EVENTS: usize = 1024;

/// The events that wait for the add-ins.
#[derive(Default)]
pub(crate) struct AddInEventQueue {
    waiting: VecDeque<Value>,
    seen: EventSubscription,
    /// The names of the open documents. The event of a closed document needs its last name.
    names: BTreeMap<DocumentId, String>,
}

fn selection_changed(count: usize) -> Value {
    json!(SelectionChangedEvent {
        type_: EVENT_SELECTION_CHANGED.into(),
        count: i64::try_from(count).unwrap_or(i64::MAX),
    })
}

fn command_started(command: &str) -> Value {
    json!(CommandStartedEvent {
        type_: EVENT_COMMAND_STARTED.into(),
        command: command.to_owned(),
    })
}

/// The contract has no type for this event; the names are those of the first host.
fn command_ended(command: &str, committed: bool) -> Value {
    json!({"type": EVENT_COMMAND_ENDED, "command": command, "failed": !committed})
}

impl AddInEventQueue {
    fn push(&mut self, event: Value) {
        if self.waiting.len() == MAX_WAITING_EVENTS {
            self.waiting.pop_front();
        }
        self.waiting.push_back(event);
    }

    /// Append the domain events that came after the last call.
    fn follow(&mut self, bus: &DomainEventBus, documents: &BTreeMap<DocumentId, OpenDocument>) {
        for (id, document) in documents {
            self.names.insert(*id, document.display_name().to_owned());
        }
        for event in bus.drain_for(&mut self.seen) {
            if let Some(event) = self.addin_event(&event, documents) {
                self.push(event);
            }
        }
        self.names.retain(|id, _| documents.contains_key(id));
    }

    fn addin_event(
        &self,
        event: &DomainEvent,
        documents: &BTreeMap<DocumentId, OpenDocument>,
    ) -> Option<Value> {
        Some(match event {
            DomainEvent::DocumentOpened { id, .. } => {
                let stored = documents.get(id).is_some_and(|open| open.path().is_some());
                self.document_event(opened_event(stored), id)
            }
            DomainEvent::DocumentClosed { id, .. } => {
                self.document_event(EVENT_DOCUMENT_CLOSED, id)
            }
            DomainEvent::ActiveDocumentChanged { current, .. } => {
                self.document_event(EVENT_DOCUMENT_ACTIVATED, current.as_ref()?)
            }
            DomainEvent::DocumentCommitted { id, .. } => self.model_changed(id),
            other => command_or_selection_event(other)?,
        })
    }

    fn document_event(&self, kind: &str, id: &DocumentId) -> Value {
        json!({"type": kind, "document": self.names.get(id), "id": id.raw()})
    }

    fn model_changed(&self, id: &DocumentId) -> Value {
        json!(ModelChangedEvent {
            type_: EVENT_MODEL_CHANGED.into(),
            document: self.names.get(id).cloned().unwrap_or_default(),
            changes: 1,
        })
    }
}

fn command_or_selection_event(event: &DomainEvent) -> Option<Value> {
    Some(match event {
        DomainEvent::SelectionChanged { count } => selection_changed(*count),
        DomainEvent::CommandStarted { command_id } => command_started(command_id),
        DomainEvent::CommandEnded {
            command_id,
            committed,
        } => command_ended(command_id, *committed),
        _ => return None,
    })
}

fn opened_event(stored: bool) -> &'static str {
    match stored {
        true => EVENT_DOCUMENT_OPENED,
        false => EVENT_DOCUMENT_CREATED,
    }
}

impl WorkspaceState {
    /// Queue one event after all events of the workspace that came before it.
    pub(crate) fn publish_addin_event(&mut self, event: &impl Serialize) {
        self.aux.addin_events.follow(&self.events, &self.documents);
        self.aux.addin_events.push(json!(event));
    }

    /// Tell the add-ins which environment is active now.
    pub(crate) fn announce_environment(&mut self) {
        let id = self.shell.stores.active_parallel_env.clone();
        self.publish_addin_event(&EnvironmentChangedEvent {
            type_: EVENT_ENVIRONMENT_CHANGED.into(),
            environment: self.active_environment(),
            id: id.unwrap_or_default(),
        });
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// Queue an event of the window for the add-ins, for example a new value of a panel control.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::{EVENT_TASK_PANEL_CLOSED, TaskPanelClosedEvent};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// workspace.publish_addin_event(&TaskPanelClosedEvent {
    ///     type_: EVENT_TASK_PANEL_CLOSED.into(),
    ///     id: "setup".into(),
    ///     accepted: true,
    /// });
    /// assert_eq!(workspace.take_addin_events()[0]["id"], "setup");
    /// ```
    pub fn publish_addin_event(&mut self, event: &impl Serialize) {
        self.state.publish_addin_event(event);
    }

    /// Take the events that the add-ins did not get yet, the oldest first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.take_addin_events().is_empty());
    /// ```
    pub fn take_addin_events(&mut self) -> Vec<Value> {
        let state = &mut self.state;
        state
            .aux
            .addin_events
            .follow(&state.events, &state.documents);
        state.aux.addin_events.waiting.drain(..).collect()
    }

    /// Start the add-in command `id`, or return `false` when `id` is not an add-in command.
    /// The add-in does the work when it gets `command.started`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert_eq!(workspace.start_addin_command("Create.Extrude"), Ok(false));
    /// ```
    pub fn start_addin_command(&mut self, id: &str) -> Result<bool, String> {
        if !self.is_addin_command(id) {
            return Ok(false);
        }
        self.state
            .run_catalog_command(&ExecuteCommandArgs { id: id.into() })
            .map(|()| true)
            .map_err(|cause| cause.to_string())
    }

    /// True when an add-in made the command `id`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).is_addin_command("File.Save"));
    /// ```
    pub fn is_addin_command(&self, id: &str) -> bool {
        let mut commands = self.state.catalog().descriptors().into_iter();
        commands.any(|command| command.is_addin && command.id == id)
    }

    /// Publish `CommandStarted` and committed `CommandEnded` events after a catalog command succeeds.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.record_catalog_command_executed("View.ZoomAll");
    /// assert_eq!(ws.take_addin_events().len(), 2);
    /// ```
    pub fn record_catalog_command_executed(&mut self, id: &str) {
        self.state
            .events_mut()
            .publish(DomainEvent::CommandStarted {
                command_id: id.to_owned(),
            });
        self.state.events_mut().publish(DomainEvent::CommandEnded {
            command_id: id.to_owned(),
            committed: true,
        });
    }
}
