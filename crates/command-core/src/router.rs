// SPDX-License-Identifier: GPL-2.0-only
//! Feature-declared `BindableOperation`, `BindingScope`, and deterministic 5-level `KeyboardRouter`.

mod chord;

pub use chord::{
    BindingError, ShortcutChord, is_dimension_input_key, is_modifier_key, is_printable_key,
};

use crate::{keymap::PhysicalKey, slice::CommandSlice, tool::InteractiveTool};
use oblikovati_api::types::{BASE_ENVIRONMENT, Environment, SKETCH_ENVIRONMENT};
use std::collections::BTreeMap;

/// Scope in which a [`BindableOperation`] chord is active.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BindingScope {
    Global,
    Environment(Environment),
    ActiveTool(String),
}

/// How holding/repeating a bound key fires its operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TriggerMode {
    PressOnce,
    HoldContinuous,
    Repeatable,
}

/// One feature-declared bindable keyboard operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindableOperation {
    pub operation_id: String,
    pub command_id: String,
    pub display_name: String,
    pub scope: BindingScope,
    pub trigger: TriggerMode,
    pub default_chord: Option<ShortcutChord>,
}

/// Normalized keyboard modifiers emitted by a viewport or host adapter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub super_key: bool,
}

impl KeyModifiers {
    pub const fn any_shortcut_modifier(self) -> bool {
        self.ctrl || self.alt || self.shift || self.super_key
    }
}

/// Raw normalized key event emitted by `oblikovati-viewport` into [`KeyboardRouter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyInputEvent {
    pub key: PhysicalKey,
    pub modifiers: KeyModifiers,
    pub text: Option<char>,
    pub pressed: bool,
    pub repeat: bool,
}

/// Focus and active-mode state consulted by [`KeyboardRouter::route`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouterContext {
    pub modal_text_focus: bool,
    pub popup_open: bool,
    pub in_canvas_dimension_focus: bool,
    pub ribbon_keytips_active: bool,
    pub active_tool: Option<String>,
    pub active_environment: Environment,
}

impl Default for RouterContext {
    fn default() -> Self {
        Self {
            modal_text_focus: false,
            popup_open: false,
            in_canvas_dimension_focus: false,
            ribbon_keytips_active: false,
            active_tool: None,
            active_environment: BASE_ENVIRONMENT,
        }
    }
}

impl RouterContext {
    /// Populate `active_tool` and `in_canvas_dimension_focus` directly from an active [`InteractiveTool`].
    pub fn with_active_tool(mut self, tool: &dyn InteractiveTool) -> Self {
        self.active_tool = Some(tool.command_id().to_owned());
        self.in_canvas_dimension_focus = tool.dimension_input_focused();
        self
    }
}

/// Deterministic routing decision returned by [`KeyboardRouter::route`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteDecision {
    /// Level 1: focused modal/panel text widget (Search Bar, dialog text field, script editor).
    ModalTextWidget,
    /// Level 2: active tool's focused in-canvas dimension input box (digits, expressions, Tab/Enter/Backspace).
    InCanvasDimensionInput,
    /// Level 3: active Ribbon KeyTips sequence (`Alt` mode).
    RibbonKeyTip,
    /// Level 4: resolved shortcut chord or non-printable key (`ActiveTool -> Environment -> Global`).
    InvokeOperation {
        operation_id: String,
        command_id: String,
        scope: BindingScope,
        trigger: TriggerMode,
        pressed: bool,
    },
    /// Level 5: unmodified printable key focuses and seeds the Command Bar.
    BeginCommandTyping { seed: Option<char> },
    /// Unbound non-printable / modified key or key release without hold semantics.
    Unhandled,
}

/// Authoritative scoped keyboard router enforcing ADR-0048's 5-level precedence chain.
#[derive(Clone, Debug, Default)]
pub struct KeyboardRouter {
    order: Vec<String>,
    operations: BTreeMap<String, BindableOperation>,
    overrides: BTreeMap<String, Option<ShortcutChord>>,
}

impl KeyboardRouter {
    /// Construct an empty router.
    pub fn new() -> Self {
        Self::default()
    }

    /// Construct a router pre-loaded with canonical desktop bindings (zero bare printable chords).
    pub fn with_canonical_defaults() -> Self {
        let mut router = Self::new();
        for op in canonical_default_operations() {
            router
                .register_operation(op)
                .expect("canonical default operations are conflict-free");
        }
        router
    }

    /// Register one [`BindableOperation`], rejecting duplicate IDs and scope collisions.
    pub fn register_operation(&mut self, op: BindableOperation) -> Result<(), BindingError> {
        if self.operations.contains_key(&op.operation_id) {
            return Err(BindingError::DuplicateOperation {
                operation_id: op.operation_id,
            });
        }
        if let Some(chord) = op.default_chord {
            self.check_conflict(&op.operation_id, &op.scope, chord)?;
        }
        self.order.push(op.operation_id.clone());
        self.operations.insert(op.operation_id.clone(), op);
        Ok(())
    }

    /// Register all [`BindableOperation`] items declared by any [`CommandSlice`] (including [`crate::FeatureSlice`]).
    pub fn register_slice(&mut self, slice: &dyn CommandSlice) -> Result<(), BindingError> {
        if let Some(ops) = slice.bindable_operations().into_option() {
            for op in ops {
                self.register_operation(op)?;
            }
        }
        Ok(())
    }

    /// Customize one registered operation's shortcut chord with scope conflict verification.
    pub fn rebind(
        &mut self,
        operation_id: &str,
        chord: Option<ShortcutChord>,
    ) -> Result<(), BindingError> {
        let Some(op) = self.operations.get(operation_id) else {
            return Err(BindingError::UnknownOperation {
                operation_id: operation_id.to_owned(),
            });
        };
        if let Some(next_chord) = chord {
            self.check_conflict(operation_id, &op.scope, next_chord)?;
        }
        self.overrides.insert(operation_id.to_owned(), chord);
        Ok(())
    }

    /// Read the active effective chord for an operation, if any.
    pub fn effective_chord(&self, operation_id: &str) -> Option<ShortcutChord> {
        if let Some(override_chord) = self.overrides.get(operation_id) {
            return *override_chord;
        }
        self.operations.get(operation_id)?.default_chord
    }

    /// Search registered operations for Keyboard Customize UI.
    pub fn search_operations(&self, query: &str) -> Vec<&BindableOperation> {
        let q = query.trim().to_ascii_lowercase();
        self.order
            .iter()
            .filter_map(|id| self.operations.get(id))
            .filter(|op| {
                q.is_empty()
                    || op.operation_id.to_ascii_lowercase().contains(&q)
                    || op.command_id.to_ascii_lowercase().contains(&q)
                    || op.display_name.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    /// Route one raw normalized key event through the strict 5-level precedence chain.
    pub fn route(&self, event: &KeyInputEvent, ctx: &RouterContext) -> RouteDecision {
        if let Some(early) = self.route_focus_levels(event, ctx) {
            return early;
        }
        if is_modifier_key(event.key) {
            return RouteDecision::Unhandled;
        }
        if event.modifiers.any_shortcut_modifier() || !is_printable_key(event.key) {
            return self.route_chord(event, ctx);
        }
        if event.pressed && !event.repeat && !event.modifiers.super_key && event.text.is_some() {
            return RouteDecision::BeginCommandTyping { seed: event.text };
        }
        RouteDecision::Unhandled
    }

    fn route_focus_levels(
        &self,
        event: &KeyInputEvent,
        ctx: &RouterContext,
    ) -> Option<RouteDecision> {
        if ctx.modal_text_focus {
            return Some(self.route_modal_focus(event, ctx));
        }
        // An open menu or dialog owns Escape, Enter, and letters: they must not run a command
        // behind it and leave it open (#4308).
        if ctx.popup_open && !event.modifiers.ctrl && !event.modifiers.super_key {
            return Some(RouteDecision::ModalTextWidget);
        }
        if ctx.in_canvas_dimension_focus
            && let Some(decision) = self.route_dimension_focus(event, ctx)
        {
            return Some(decision);
        }
        ctx.ribbon_keytips_active
            .then_some(RouteDecision::RibbonKeyTip)
    }

    fn route_modal_focus(&self, event: &KeyInputEvent, ctx: &RouterContext) -> RouteDecision {
        let escape_allowed = !ctx.popup_open && event.key == PhysicalKey::Escape;
        let global_ctrl = !ctx.popup_open && (event.modifiers.ctrl || event.modifiers.super_key);
        if (escape_allowed || global_ctrl)
            && let Some(decision) = self.try_global_chord(event)
        {
            return decision;
        }
        RouteDecision::ModalTextWidget
    }

    fn route_dimension_focus(
        &self,
        event: &KeyInputEvent,
        ctx: &RouterContext,
    ) -> Option<RouteDecision> {
        if event.modifiers.ctrl || event.modifiers.alt || event.modifiers.super_key {
            return None;
        }
        if event.modifiers.shift
            && let Some(decision) = self.try_scoped_chord(event, ctx)
        {
            return Some(decision);
        }
        is_dimension_input_key(event.key).then_some(RouteDecision::InCanvasDimensionInput)
    }

    fn try_global_chord(&self, event: &KeyInputEvent) -> Option<RouteDecision> {
        let chord = event_chord(event)?;
        let op = self.find_in_scope(chord, &BindingScope::Global)?;
        Some(fire_or_unhandled(event, op))
    }

    fn try_scoped_chord(
        &self,
        event: &KeyInputEvent,
        ctx: &RouterContext,
    ) -> Option<RouteDecision> {
        let chord = event_chord(event)?;
        let op = self.resolve_scoped(chord, ctx)?;
        Some(fire_or_unhandled(event, op))
    }

    fn route_chord(&self, event: &KeyInputEvent, ctx: &RouterContext) -> RouteDecision {
        self.try_scoped_chord(event, ctx)
            .unwrap_or(RouteDecision::Unhandled)
    }

    fn resolve_scoped(
        &self,
        chord: ShortcutChord,
        ctx: &RouterContext,
    ) -> Option<&BindableOperation> {
        if let Some(tool) = ctx.active_tool.as_deref()
            && let Some(op) = self.find_in_scope(chord, &BindingScope::ActiveTool(tool.to_owned()))
        {
            return Some(op);
        }
        if let Some(op) =
            self.find_in_scope(chord, &BindingScope::Environment(ctx.active_environment))
        {
            return Some(op);
        }
        self.find_in_scope(chord, &BindingScope::Global)
    }

    fn find_in_scope(
        &self,
        chord: ShortcutChord,
        scope: &BindingScope,
    ) -> Option<&BindableOperation> {
        self.order
            .iter()
            .filter_map(|id| self.operations.get(id))
            .find(|op| &op.scope == scope && self.effective_chord(&op.operation_id) == Some(chord))
    }

    fn check_conflict(
        &self,
        incoming_id: &str,
        incoming_scope: &BindingScope,
        chord: ShortcutChord,
    ) -> Result<(), BindingError> {
        let conflict = self.operations.values().find(|existing| {
            existing.operation_id != incoming_id
                && self.effective_chord(&existing.operation_id) == Some(chord)
                && scopes_conflict(&existing.scope, incoming_scope)
        });
        if let Some(existing) = conflict {
            return Err(BindingError::ScopeConflict {
                chord: chord.to_string(),
                existing_operation: existing.operation_id.clone(),
                incoming_operation: incoming_id.to_owned(),
            });
        }
        Ok(())
    }
}

fn event_chord(event: &KeyInputEvent) -> Option<ShortcutChord> {
    let ctrl = event.modifiers.ctrl || event.modifiers.super_key;
    ShortcutChord::try_new(event.key, ctrl, event.modifiers.alt, event.modifiers.shift).ok()
}

fn fire_or_unhandled(event: &KeyInputEvent, op: &BindableOperation) -> RouteDecision {
    if should_fire(event, op.trigger) {
        invoke_decision(op, event.pressed)
    } else {
        RouteDecision::Unhandled
    }
}

fn should_fire(event: &KeyInputEvent, trigger: TriggerMode) -> bool {
    match trigger {
        TriggerMode::PressOnce => event.pressed && !event.repeat,
        TriggerMode::Repeatable => event.pressed,
        TriggerMode::HoldContinuous => true,
    }
}

fn scopes_conflict(left: &BindingScope, right: &BindingScope) -> bool {
    left == right || matches!(left, BindingScope::Global) || matches!(right, BindingScope::Global)
}

fn invoke_decision(op: &BindableOperation, pressed: bool) -> RouteDecision {
    RouteDecision::InvokeOperation {
        operation_id: op.operation_id.clone(),
        command_id: op.command_id.clone(),
        scope: op.scope.clone(),
        trigger: op.trigger,
        pressed,
    }
}

const DEFAULT_GLOBAL_OPS: &[(&str, &str, &str, TriggerMode, &str)] = &[
    (
        "Edit.Undo",
        "Edit.Undo",
        "Undo",
        TriggerMode::Repeatable,
        "Ctrl+Z",
    ),
    (
        "Edit.Redo",
        "Edit.Redo",
        "Redo",
        TriggerMode::Repeatable,
        "Ctrl+Y",
    ),
    (
        "Edit.RedoAlt",
        "Edit.Redo",
        "Redo (Alt)",
        TriggerMode::Repeatable,
        "Ctrl+Shift+Z",
    ),
    (
        "File.Save",
        "File.Save",
        "Save",
        TriggerMode::PressOnce,
        "Ctrl+S",
    ),
    (
        "Tool.Cancel",
        "Tool.Cancel",
        "Cancel",
        TriggerMode::PressOnce,
        "Escape",
    ),
    (
        "View.Pan",
        "View.Pan",
        "Pan",
        TriggerMode::HoldContinuous,
        "F2",
    ),
    (
        "View.Zoom",
        "View.Zoom",
        "Zoom",
        TriggerMode::HoldContinuous,
        "F3",
    ),
    (
        "View.Orbit",
        "View.Orbit",
        "Orbit",
        TriggerMode::HoldContinuous,
        "F4",
    ),
    (
        "View.Previous",
        "View.Previous",
        "Previous View",
        TriggerMode::PressOnce,
        "F5",
    ),
    (
        "View.Home",
        "View.Home",
        "Home View",
        TriggerMode::PressOnce,
        "F6",
    ),
];

fn canonical_default_operations() -> Vec<BindableOperation> {
    let mut ops: Vec<BindableOperation> = DEFAULT_GLOBAL_OPS
        .iter()
        .map(|&(id, cmd, name, trigger, chord)| {
            bind(id, cmd, name, BindingScope::Global, trigger, chord)
        })
        .collect();
    ops.push(bind(
        "Sketch.Line",
        "Sketch.Line",
        "Line",
        BindingScope::Environment(SKETCH_ENVIRONMENT),
        TriggerMode::PressOnce,
        "Shift+L",
    ));
    ops
}

fn bind(
    operation_id: &str,
    command_id: &str,
    display_name: &str,
    scope: BindingScope,
    trigger: TriggerMode,
    chord: &str,
) -> BindableOperation {
    BindableOperation {
        operation_id: operation_id.into(),
        command_id: command_id.into(),
        display_name: display_name.into(),
        scope,
        trigger,
        default_chord: Some(ShortcutChord::parse(chord).expect("valid default chord")),
    }
}
