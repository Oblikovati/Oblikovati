// SPDX-License-Identifier: GPL-2.0-only
//! Typed synchronous [`DomainEvent`] bus for cross-context notifications.

use oblikovati_foundation::{DocumentId, DocumentKind};
use serde::{Deserialize, Serialize};

/// Strongly typed workspace domain event emitted on every lifecycle and model transition.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DomainEvent {
    DocumentOpened {
        id: DocumentId,
        kind: DocumentKind,
    },
    DocumentClosed {
        id: DocumentId,
        kind: DocumentKind,
    },
    DocumentCommitted {
        id: DocumentId,
        kind: DocumentKind,
        generation: u64,
    },
    ActiveDocumentChanged {
        previous: Option<DocumentId>,
        current: Option<DocumentId>,
    },
    SelectionChanged {
        count: usize,
    },
    CommandStarted {
        command_id: String,
    },
    CommandEnded {
        command_id: String,
        committed: bool,
    },
    DownstreamInvalidated {
        source: DocumentId,
        source_generation: u64,
        affected: Vec<DocumentId>,
    },
}

/// The log keeps at least this number of the last events. A session has no upper limit of events,
/// thus a log without a limit would grow until the end of the application.
const KEPT_EVENTS: usize = 4096;

/// Cursor token allowing independent subscribers to drain unseen [`DomainEvent`]s.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EventSubscription {
    cursor: usize,
}

impl EventSubscription {
    /// Return the current event cursor position for this subscription.
    pub const fn cursor(self) -> usize {
        self.cursor
    }
}

/// Ordered synchronous event log and subscriber fan-out owned by [`crate::Workspace`].
#[derive(Clone, Debug, Default)]
pub struct DomainEventBus {
    events: Vec<DomainEvent>,
    /// The number of events that left the log. A cursor counts from the first event of the session.
    dropped: usize,
}

impl DomainEventBus {
    /// Create an empty synchronous domain event bus.
    pub fn new() -> Self {
        Self::default()
    }

    /// Publish one typed [`DomainEvent`] to the bus.
    pub fn publish(&mut self, event: DomainEvent) {
        if self.events.len() == 2 * KEPT_EVENTS {
            self.events.drain(..KEPT_EVENTS);
            self.dropped += KEPT_EVENTS;
        }
        self.events.push(event);
    }

    /// Create a subscription starting at the current end of the bus.
    pub fn subscribe(&self) -> EventSubscription {
        EventSubscription { cursor: self.end() }
    }

    fn end(&self) -> usize {
        self.dropped + self.events.len()
    }

    /// Create a subscription starting at event index 0 to replay all events of the log.
    pub fn subscribe_from_start(&self) -> EventSubscription {
        EventSubscription { cursor: 0 }
    }

    /// Read all events published since `sub`'s last drain and advance its cursor.
    pub fn drain_for(&self, sub: &mut EventSubscription) -> Vec<DomainEvent> {
        let start = sub.cursor.saturating_sub(self.dropped);
        let start = start.min(self.events.len());
        let slice = self.events[start..].to_vec();
        sub.cursor = self.end();
        slice
    }

    /// Inspect the complete chronological event log.
    pub fn events(&self) -> &[DomainEvent] {
        &self.events
    }

    /// Clear accumulated historical events.
    pub fn clear(&mut self) {
        self.dropped = self.end();
        self.events.clear();
    }
}
