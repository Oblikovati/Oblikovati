// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-workspace`: single headless application coordinator, cross-document
//! snapshot propagation, typed `DomainEvent` bus, unified `WorkspaceHost` (`Caller`),
//! and thread-safe `OwnerDispatch` / `QueuedCaller` admission (ADR-0046, T09 #4272).

pub mod dispatch;
mod host;
mod types;
mod workspace;

pub use dispatch::{
    DispatchWakeup, OwnerDispatch, PollingDispatchWakeup, QueuedCaller, decode_wire_arguments,
    encode_wire_reply, owner_dispatch,
};
pub use host::{WorkspaceHost, supported_methods};
pub use types::{
    CameraState, DesignProject, DocumentSession, DomainEvent, OpenDocument, SelectionEngine,
    UserPreferences,
};
pub use workspace::Workspace;
