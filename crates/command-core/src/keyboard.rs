// SPDX-License-Identifier: GPL-2.0-only
//! Scope-aware Global Keyboard Router, mandatory modifier chord validation,
//! and deterministic 5-level input precedence chain (ADR-0048).

use oblikovati_api::types::Environment;
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt};

/// Scope in which a `BindableOperation` chord is active.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum BindingScope {
    Global,
    Environment(u8),
    ActiveTool(String),
}

impl BindingScope {
    pub fn environment(env: Environment) -> Self {
        Self::Environment(env.0)
    }
}

/// Trigger behavior for a bound keyboard operation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum TriggerMode {
    PressOnce,
    HoldContinuous,
    Repeatable,
}

/// Normalized platform-agnostic key code emitted by `oblikovati-viewport` and tests.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum KeyCode {
    Char(char),
    F(u8),
    Escape,
    Enter,
    Tab,
    Backspace,
    Delete,
    Space,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
}

impl KeyCode {
    pub fn is_printable(self) -> bool {
        matches!(self, Self::Char(ch) if !ch.is_control())
    }

    pub fn is_dimension_edit_key(self) -> bool {
        matches!(
            self,
            Self::Tab | Self::Enter | Self::Backspace | Self::Delete | Self::Left | Self::Right
        ) || matches!(self, Self::Char(ch) if ch.is_ascii_alphanumeric() || "+-*/.(), ".contains(ch))
    }

    fn normalized(self) -> Self {
        match self {
            Self::Char(ch) => Self::Char(ch.to_ascii_uppercase()),
            other => other,
        }
    }
}

/// Modifier key bitset.
#[derive(
    Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize,
)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

impl Modifiers {
    pub const NONE: Self = Self {
        ctrl: false,
        alt: false,
        shift: false,
        meta: false,
    };

    pub const fn ctrl() -> Self {
        Self {
            ctrl: true,
            ..Self::NONE
        }
    }

    pub const fn alt() -> Self {
        Self {
            alt: true,
            ..Self::NONE
        }
    }

    pub const fn shift() -> Self {
        Self {
            shift: true,
            ..Self::NONE
        }
    }

    pub const fn has_shortcut_modifier(self) -> bool {
        self.ctrl || self.alt || self.shift
    }
}

/// Validated keyboard shortcut chord. Printable single-key chords MUST include
/// at least one of `Shift`, `Ctrl`, or `Alt` (bare letters are Command Bar Aliases).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct ShortcutChord {
    pub key: KeyCode,
    pub modifiers: Modifiers,
}

impl ShortcutChord {
    pub fn try_new(key: KeyCode, modifiers: Modifiers) -> Result<Self, DomainError> {
        let chord = Self {
            key: key.normalized(),
            modifiers,
        };
        chord.validate()?;
        Ok(chord)
    }

    pub fn parse(spec: &str) -> Result<Self, DomainError> {
        let trimmed = spec.trim();
        if trimmed.is_empty() {
            return Err(DomainError::invalid_key(
                "ShortcutChord",
                spec,
                "a non-empty shortcut chord such as Ctrl+Z or Shift+E",
            ));
        }
        let mut modifiers = Modifiers::NONE;
        let parts: Vec<&str> = trimmed.split('+').map(str::trim).collect();
        let Some((last, prefix)) = parts.split_last() else {
            return Err(DomainError::invalid_key(
                "ShortcutChord",
                spec,
                "a key token",
            ));
        };
        for token in prefix {
            match token.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => modifiers.ctrl = true,
                "alt" | "option" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                "meta" | "cmd" | "super" => modifiers.meta = true,
                _ => {
                    return Err(DomainError::invalid_key(
                        "ShortcutChord",
                        spec,
                        "modifiers Ctrl, Alt, Shift, or Meta before the key",
                    ));
                }
            }
        }
        let key = parse_key_token(last, spec)?;
        Self::try_new(key, modifiers)
    }

    pub fn validate(self) -> Result<(), DomainError> {
        if self.key.is_printable() && !self.modifiers.has_shortcut_modifier() {
            return Err(DomainError::InvariantViolation {
                subject: "ShortcutChord",
                detail: format!(
                    "bare printable shortcut {self:?} is forbidden: printable shortcuts must include Shift, Ctrl, or Alt (use a Command Bar alias instead)"
                ),
            });
        }
        Ok(())
    }
}

impl fmt::Display for ShortcutChord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = Vec::new();
        if self.modifiers.ctrl {
            parts.push("Ctrl".to_owned());
        }
        if self.modifiers.alt {
            parts.push("Alt".to_owned());
        }
        if self.modifiers.shift {
            parts.push("Shift".to_owned());
        }
        if self.modifiers.meta {
            parts.push("Meta".to_owned());
        }
        parts.push(match self.key {
            KeyCode::Char(c) => c.to_string(),
            KeyCode::F(n) => format!("F{n}"),
            other => format!("{other:?}"),
        });
        f.write_str(&parts.join("+"))
    }
}

fn parse_key_token(token: &str, full_spec: &str) -> Result<KeyCode, DomainError> {
    let upper = token.to_ascii_uppercase();
    match upper.as_str() {
        "ESC" | "ESCAPE" => Ok(KeyCode::Escape),
        "ENTER" | "RETURN" => Ok(KeyCode::Enter),
        "TAB" => Ok(KeyCode::Tab),
        "BACKSPACE" => Ok(KeyCode::Backspace),
        "DEL" | "DELETE" => Ok(KeyCode::Delete),
        "SPACE" => Ok(KeyCode::Space),
        "UP" => Ok(KeyCode::Up),
        "DOWN" => Ok(KeyCode::Down),
        "LEFT" => Ok(KeyCode::Left),
        "RIGHT" => Ok(KeyCode::Right),
        "HOME" => Ok(KeyCode::Home),
        "END" => Ok(KeyCode::End),
        _ if upper.starts_with('F') && upper.len() <= 3 => {
            let n = upper[1..].parse::<u8>().map_err(|_| {
                DomainError::invalid_key("ShortcutChord", full_spec, "function key F1..F12")
            })?;
            if (1..=12).contains(&n) {
                Ok(KeyCode::F(n))
            } else {
                Err(DomainError::invalid_key(
                    "ShortcutChord",
                    full_spec,
                    "function key F1..F12",
                ))
            }
        }
        _ => {
            let mut chars = token.chars();
            match (chars.next(), chars.next()) {
                (Some(ch), None) if !ch.is_control() => Ok(KeyCode::Char(ch.to_ascii_uppercase())),
                _ => Err(DomainError::invalid_key(
                    "ShortcutChord",
                    full_spec,
                    "a single printable key or named key token",
                )),
            }
        }
    }
}

/// Feature-declared bindable keyboard operation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BindableOperation {
    pub id: String,
    pub command_id: String,
    pub label: String,
    pub scope: BindingScope,
    pub trigger: TriggerMode,
    pub default_chord: Option<ShortcutChord>,
}

/// Normalized raw key event entering `KeyboardRouter`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyEvent {
    pub key: KeyCode,
    pub modifiers: Modifiers,
    pub text: Option<char>,
}

impl KeyEvent {
    pub const fn new(key: KeyCode, modifiers: Modifiers) -> Self {
        let text = match key {
            KeyCode::Char(ch) if !modifiers.ctrl && !modifiers.alt && !modifiers.meta => Some(ch),
            _ => None,
        };
        Self {
            key,
            modifiers,
            text,
        }
    }
}

/// Active focus and context snapshot queried by `KeyboardRouter::route`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FocusState {
    pub modal_text_widget_focused: bool,
    pub tool_dimension_box_focused: bool,
    pub keytips_active: bool,
    pub active_environment: Environment,
    pub active_tool: Option<String>,
}

impl Default for FocusState {
    fn default() -> Self {
        Self {
            modal_text_widget_focused: false,
            tool_dimension_box_focused: false,
            keytips_active: false,
            active_environment: Environment(0),
            active_tool: None,
        }
    }
}

/// Deterministic routing decision returned by `KeyboardRouter::route`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum KeyRouteDecision {
    RouteToModalText,
    RouteToToolDimensionBox,
    RouteToKeyTips,
    InvokeOperation {
        operation_id: String,
        command_id: String,
        scope: BindingScope,
        trigger: TriggerMode,
    },
    BeginCommandTyping(char),
    Unhandled,
}

/// Scope-aware Global Keyboard Router enforcing ADR-0048 precedence and conflict rules.
#[derive(Clone, Debug, Default)]
pub struct KeyboardRouter {
    operations: BTreeMap<String, BindableOperation>,
    bindings: BTreeMap<(BindingScope, ShortcutChord), String>,
}

impl KeyboardRouter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_operation(&mut self, op: BindableOperation) -> Result<(), DomainError> {
        if self.operations.contains_key(&op.id) {
            return Err(DomainError::Duplicate {
                kind: "BindableOperation",
                key: op.id,
            });
        }
        if let Some(chord) = op.default_chord {
            self.check_binding_conflict(&op.scope, chord, &op.id)?;
            self.bindings
                .insert((op.scope.clone(), chord), op.id.clone());
        }
        self.operations.insert(op.id.clone(), op);
        Ok(())
    }

    pub fn customize_chord(
        &mut self,
        operation_id: &str,
        chord: ShortcutChord,
    ) -> Result<(), DomainError> {
        let scope = self
            .operations
            .get(operation_id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "BindableOperation",
                key: operation_id.to_owned(),
            })?
            .scope
            .clone();
        self.check_binding_conflict(&scope, chord, operation_id)?;
        self.bindings.retain(|_, id| id != operation_id);
        self.bindings
            .insert((scope, chord), operation_id.to_owned());
        Ok(())
    }

    pub fn operations(&self) -> impl Iterator<Item = &BindableOperation> {
        self.operations.values()
    }

    /// Resolve a raw normalized key event according to the 5-level ADR-0048 precedence chain.
    pub fn route(&self, event: KeyEvent, focus: &FocusState) -> KeyRouteDecision {
        // 1. Focused modal or panel text widget takes absolute priority.
        if focus.modal_text_widget_focused {
            return KeyRouteDecision::RouteToModalText;
        }
        // 2. Active tool's focused in-canvas dimension input box outranks Command Bar.
        if focus.tool_dimension_box_focused
            && !event.modifiers.ctrl
            && !event.modifiers.alt
            && event.key.is_dimension_edit_key()
        {
            return KeyRouteDecision::RouteToToolDimensionBox;
        }
        // 3. Active Ribbon KeyTips sequence.
        if focus.keytips_active {
            return KeyRouteDecision::RouteToKeyTips;
        }
        // 4. Modified shortcut chords or non-printable keys: ActiveTool -> Environment -> Global.
        let chord = ShortcutChord {
            key: event.key.normalized(),
            modifiers: event.modifiers,
        };
        if chord.validate().is_ok()
            && let Some(decision) = self.lookup_scoped(chord, focus)
        {
            return decision;
        }
        // 5. Unmodified printable keys always focus and seed the Command Bar.
        if let Some(ch) = event.text
            && !ch.is_control()
        {
            return KeyRouteDecision::BeginCommandTyping(ch);
        }
        KeyRouteDecision::Unhandled
    }

    fn lookup_scoped(&self, chord: ShortcutChord, focus: &FocusState) -> Option<KeyRouteDecision> {
        let mut scopes = Vec::with_capacity(3);
        if let Some(tool) = &focus.active_tool {
            scopes.push(BindingScope::ActiveTool(tool.clone()));
        }
        scopes.push(BindingScope::environment(focus.active_environment));
        scopes.push(BindingScope::Global);
        for scope in scopes {
            if let Some(op_id) = self.bindings.get(&(scope.clone(), chord))
                && let Some(op) = self.operations.get(op_id)
            {
                return Some(KeyRouteDecision::InvokeOperation {
                    operation_id: op.id.clone(),
                    command_id: op.command_id.clone(),
                    scope,
                    trigger: op.trigger,
                });
            }
        }
        None
    }

    fn check_binding_conflict(
        &self,
        scope: &BindingScope,
        chord: ShortcutChord,
        operation_id: &str,
    ) -> Result<(), DomainError> {
        chord.validate()?;
        for ((existing_scope, existing_chord), existing_id) in &self.bindings {
            if *existing_chord != chord || existing_id == operation_id {
                continue;
            }
            let collides = existing_scope == scope
                || *existing_scope == BindingScope::Global
                || *scope == BindingScope::Global;
            if collides {
                return Err(DomainError::Duplicate {
                    kind: "ShortcutChord",
                    key: format!("{chord} in {scope:?} (conflicts with {existing_id})"),
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
