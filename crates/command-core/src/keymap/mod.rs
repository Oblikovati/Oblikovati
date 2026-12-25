// SPDX-License-Identifier: GPL-2.0-only
//! Ordered command bindings and validated customization overlays.
mod action_ids;
mod chord;
mod keyboard;
mod overlay;
use crate::router::{BindableOperation, BindingScope, KeyboardRouter, ShortcutChord};
pub use chord::{format_chord, parse_chord};
pub use keyboard::PhysicalKey;
use oblikovati_api::{
    types::{SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT},
    wire::{BindingInfo, KeymapExport},
};
use std::collections::{BTreeMap, BTreeSet};

/// Authoring context that limits where a keyboard shortcut works.
pub type KeymapContext = crate::cmdline::CommandContext;

/// Desktop keyboard preferences, including the separate default alias choice.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeymapPreferences {
    pub delta: KeymapExport,
    pub default_aliases: bool,
}

/// Storage for the user's keymap delta.
pub trait KeymapPreferenceAccess {
    /// Read the loaded delta; example: `store.keymap()`.
    fn keymap(&self) -> KeymapExport;
    /// Store a validated delta; example: `store.set_keymap(&map.export())?`.
    fn set_keymap(&mut self, delta: &KeymapExport) -> Result<(), String>;
    /// Read the desktop preference; for example, enable aliases when `store.default_aliases()`.
    fn default_aliases(&self) -> bool {
        false
    }
    /// Save the bindings and desktop preference together, as in `store.set_preferences(&map.preferences())?`.
    fn set_preferences(&mut self, preferences: &KeymapPreferences) -> Result<(), String> {
        if self.default_aliases() != preferences.default_aliases {
            return Err("keymap storage does not support changing default aliases".into());
        }
        self.set_keymap(&preferences.delta)
    }
}

/// A registered action and its defaults; example: `KeymapAction::builtin("edit.undo", "Undo", "Ctrl+Z")?`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeymapAction {
    id: String,
    name: String,
    kind: String,
    default: String,
    context: KeymapContext,
}
impl KeymapAction {
    /// Define a built-in action; example: `KeymapAction::builtin("edit.undo", "Undo", "Ctrl+Z")?`.
    pub fn builtin(id: &str, name: &str, default: &str) -> Result<Self, String> {
        Self::new(id, name, "builtin", default)
    }
    /// Define a registered command; example: `KeymapAction::command("draw.line", "Line", "")?`.
    pub fn command(id: &str, name: &str, default: &str) -> Result<Self, String> {
        Self::new(id, name, "command", default)
    }
    fn of_operation(operation: &BindableOperation) -> Result<Self, String> {
        let default = operation.default_chord;
        let default = default.map_or_else(String::new, |chord| chord.to_string());
        let id = action_ids::action_id(&operation.operation_id);
        let is_builtin = id != operation.operation_id;
        let kind = if is_builtin { "builtin" } else { "command" };
        let action = Self::new(id, &operation.display_name, kind, &default)?;
        Ok(action.with_context(context_of(&operation.scope)))
    }
    /// Scope this action to a specific authoring context; example: `action.with_context(KeymapContext::Sketch2D)`.
    pub fn with_context(mut self, context: KeymapContext) -> Self {
        self.context = context;
        self
    }
    /// Read the authoring context of this action.
    pub fn context(&self) -> KeymapContext {
        self.context
    }
    fn new(id: &str, name: &str, kind: &str, default: &str) -> Result<Self, String> {
        if id.is_empty() || name.is_empty() {
            return Err(format!(
                "keymap action id={id:?} name={name:?}: expected nonempty values"
            ));
        }
        let default = validate_optional_chord(default)?;
        Ok(Self {
            id: id.into(),
            name: name.into(),
            kind: kind.into(),
            default,
            context: KeymapContext::Global,
        })
    }
}

/// The context of a scope. A chord in one part context is not free in the other part contexts.
fn context_of(scope: &BindingScope) -> KeymapContext {
    match scope {
        BindingScope::Environment(SKETCH_ENVIRONMENT) => KeymapContext::Sketch2D,
        BindingScope::Environment(SKETCH3_D_ENVIRONMENT) => KeymapContext::Sketch3D,
        BindingScope::Environment(_) => KeymapContext::Part,
        BindingScope::Global | BindingScope::ActiveTool(_) => KeymapContext::Global,
    }
}

pub(super) fn validate_optional_chord(raw: &str) -> Result<String, String> {
    if raw.trim().is_empty() {
        return Ok(String::new());
    }
    ShortcutChord::parse(raw)
        .map(|chord| chord.to_string())
        .map_err(|err| err.to_string())
}

/// Application binding state; it owns no I/O and can be staged before persistence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keymap {
    actions: Vec<KeymapAction>,
    chords: BTreeMap<String, String>,
    aliases: BTreeMap<String, String>,
    default_aliases: bool,
}
impl Keymap {
    /// The shortcuts of the operations that the router has without the commands of the documents.
    /// Example: `Keymap::desktop_defaults()`.
    pub fn desktop_defaults() -> Self {
        let router = KeyboardRouter::with_canonical_defaults();
        Self::of_router(&router).expect("the default operations of the router are conflict-free")
    }
    /// The keymap of all operations of `router`, so that each action in the list has real work.
    /// Example: `Keymap::of_router(&KeyboardRouter::with_canonical_defaults())?`.
    pub fn of_router(router: &KeyboardRouter) -> Result<Self, String> {
        let operations = router.search_operations("").into_iter();
        let actions = operations.map(KeymapAction::of_operation);
        Self::new(actions.collect::<Result<_, _>>()?)
    }
    /// Give the chords of the user to `router`, which finds the command of each key.
    /// Example: `keymap.apply_to(&mut router)?`.
    pub fn apply_to(&self, router: &mut KeyboardRouter) -> Result<(), String> {
        let known = self.chords.iter().filter(|(id, _)| self.has_action(id));
        let chords = known.map(|(id, chord)| {
            let chord = (!chord.is_empty()).then(|| ShortcutChord::parse(chord));
            let chord = chord.transpose().map_err(|cause| cause.to_string())?;
            Ok((action_ids::operation_id(id).to_owned(), chord))
        });
        let chords = chords.collect::<Result<BTreeMap<_, _>, String>>()?;
        router
            .set_overrides(&chords)
            .map_err(|cause| cause.to_string())
    }
    /// The action of an operation of the router; example: `Keymap::action_of("Edit.Undo")`.
    pub fn action_of(operation: &str) -> &str {
        action_ids::action_id(operation)
    }
    /// Construct a catalog with unique actions and default chords.
    /// Example: `Keymap::new(vec![KeymapAction::builtin("edit.undo", "Undo", "Ctrl+Z")?])?`.
    pub fn new(actions: Vec<KeymapAction>) -> Result<Self, String> {
        let mut ids = BTreeSet::new();
        for action in &actions {
            if !ids.insert(&action.id) {
                return Err(format!(
                    "keymap action {:?}: expected a unique id",
                    action.id
                ));
            }
        }
        let keymap = Self {
            actions,
            chords: BTreeMap::new(),
            aliases: BTreeMap::new(),
            default_aliases: true,
        };
        keymap.check_conflicts()?;
        Ok(keymap)
    }
    /// List effective bindings in registration order; example: `keymap.catalog()`.
    pub fn catalog(&self) -> Vec<BindingInfo> {
        self.actions
            .iter()
            .map(|action| BindingInfo {
                action_id: action.id.clone(),
                display_name: action.name.clone(),
                kind: action.kind.clone(),
                chord: self.effective(action).to_owned(),
                default_chord: action.default.clone(),
                alias: self.aliases.get(&action.id).cloned().unwrap_or_default(),
                customized: self.chords.contains_key(&action.id)
                    || self.aliases.contains_key(&action.id),
            })
            .collect()
    }
    fn effective<'a>(&'a self, action: &'a KeymapAction) -> &'a str {
        self.chords
            .get(&action.id)
            .map_or(action.default.as_str(), String::as_str)
    }
    /// The command that the user gave this word to; example: `keymap.command_of_alias("L")`.
    pub fn command_of_alias(&self, word: &str) -> Option<&str> {
        let mut aliases = self.aliases.iter();
        let (id, _) =
            aliases.find(|(id, alias)| self.has_action(id) && alias.eq_ignore_ascii_case(word))?;
        Some(action_ids::operation_id(id))
    }
    /// Replace one shortcut if it passes `ShortcutChord` validation and is unoccupied.
    /// Example: `keymap.set_chord("edit.undo", "Ctrl+U")?`.
    pub fn set_chord(&mut self, id: &str, chord: &str) -> Result<(), String> {
        self.require_action(id)?;
        let formatted = validate_optional_chord(chord)?;
        let mut candidate = self.clone();
        candidate.chords.insert(id.into(), formatted);
        candidate.check_conflicts()?;
        *self = candidate;
        Ok(())
    }
    /// Set a user Command Bar alias (1+ characters or empty to clear); example: `keymap.set_alias("draw.line", "L")?`.
    pub fn set_alias(&mut self, id: &str, alias: &str) -> Result<(), String> {
        self.require_action(id)?;
        if let Some((other, _)) = self.aliases.iter().find(|(other, value)| {
            other.as_str() != id && !alias.is_empty() && value.eq_ignore_ascii_case(alias)
        }) {
            return Err(format!(
                "keymap alias {alias:?}: expected an alias not owned by {other:?}"
            ));
        }
        if alias.is_empty() {
            self.aliases.remove(id);
        } else {
            self.aliases.insert(id.into(), alias.into());
        }
        Ok(())
    }
    /// Restore one action to its defaults; example: `keymap.reset("edit.undo")?`.
    pub fn reset(&mut self, id: &str) -> Result<(), String> {
        self.require_action(id)?;
        let mut candidate = self.clone();
        candidate.chords.remove(id);
        candidate.aliases.remove(id);
        candidate.check_conflicts()?;
        *self = candidate;
        Ok(())
    }
    /// Restore all defaults; example: `keymap.reset_all()`.
    pub fn reset_all(&mut self) {
        self.chords.clear();
        self.aliases.clear();
    }
    /// Restore shortcuts without changing aliases; example: `keymap.reset_all_chords()`.
    pub fn reset_all_chords(&mut self) {
        self.chords.clear();
    }
    /// Copy the public customization delta; example: `let saved = keymap.export()`.
    pub fn export(&self) -> KeymapExport {
        KeymapExport {
            chords: (!self.chords.is_empty()).then(|| self.chords.clone()),
            aliases: (!self.aliases.is_empty()).then(|| self.aliases.clone()),
        }
    }
    /// Copy bindings with desktop settings, as in `store.set_preferences(&keymap.preferences())?`.
    pub fn preferences(&self) -> KeymapPreferences {
        KeymapPreferences {
            delta: self.export(),
            default_aliases: self.default_aliases,
        }
    }
    /// Read the default alias choice, as in `let enabled = keymap.default_aliases()`.
    pub fn default_aliases(&self) -> bool {
        self.default_aliases
    }
    /// Enable default aliases without replacing user bindings, as in `keymap.enable_default_aliases(true)`.
    pub fn enable_default_aliases(&mut self, enabled: bool) {
        self.default_aliases = enabled;
    }
    pub(super) fn has_action(&self, id: &str) -> bool {
        self.actions.iter().any(|action| action.id == id)
    }
    pub(super) fn require_action(&self, id: &str) -> Result<(), String> {
        if self.has_action(id) {
            Ok(())
        } else {
            Err(format!(
                "keymap action {id:?}: expected a registered action"
            ))
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
