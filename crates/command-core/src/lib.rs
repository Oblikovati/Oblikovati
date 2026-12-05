// SPDX-License-Identifier: GPL-2.0-only
//! Headless vertical-slice, command catalog, global keyboard router,
//! Command Bar REPL, and declarative property panel spine (ADR-0048).

mod catalog;
mod cmdline;
mod keyboard;
mod panel;
mod slice;

pub use catalog::{CommandCatalog, CommandDescriptor, CommandExecution};
pub use cmdline::{CommandLine, LogSeverity, ScrollbackEntry, tokenize_line};
pub use keyboard::{
    BindableOperation, BindingScope, FocusState, KeyCode, KeyEvent, KeyRouteDecision,
    KeyboardRouter, Modifiers, ShortcutChord, TriggerMode,
};
pub use panel::{
    CommandToken, CustomViewId, InteractiveTool, PanelMode, PropertyControlSpec, PropertyPanelSpec,
    PropertySectionSpec, ToolInput, ToolStepOutcome,
};
pub use slice::{CommandGrammar, CommandSlice, FeatureSlice, Surface, WireMethodSpec};
