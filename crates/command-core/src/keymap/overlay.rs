// SPDX-License-Identifier: GPL-2.0-only
//! Import/restore validation and conflict checking for `Keymap` overlays.
use super::{Keymap, KeymapContext, chord, validate_optional_chord};
use oblikovati_api::wire::KeymapExport;
use std::collections::{BTreeMap, BTreeSet};

impl Keymap {
    /// Replace the complete delta atomically; example: `keymap.import(&saved)?`.
    pub fn import(&mut self, delta: &KeymapExport) -> Result<(), String> {
        let mut candidate = Self::new(self.actions.clone())?;
        candidate.default_aliases = self.default_aliases;
        for (id, chord) in delta.chords.iter().flatten() {
            candidate.require_action(id)?;
            let formatted = validate_optional_chord(chord)?;
            candidate.chords.insert(id.clone(), formatted);
        }
        candidate.check_conflicts()?;
        for (id, alias) in delta.aliases.iter().flatten() {
            candidate.set_alias(id, alias)?;
        }
        *self = candidate;
        Ok(())
    }

    /// Restore known bindings while retaining other versions' entries.
    /// Example: `keymap.restore_saved(&store.keymap())?`.
    pub fn restore_saved(&mut self, delta: &KeymapExport) -> Result<(), String> {
        let known = KeymapExport {
            chords: delta.chords.as_ref().map(|entries| {
                entries
                    .iter()
                    .filter(|(id, _)| self.has_action(id))
                    .map(|(id, value)| (id.clone(), value.clone()))
                    .collect()
            }),
            aliases: delta.aliases.as_ref().map(|entries| {
                entries
                    .iter()
                    .filter(|(id, _)| self.has_action(id))
                    .map(|(id, value)| (id.clone(), value.clone()))
                    .collect()
            }),
        };
        let mut candidate = Self::new(self.actions.clone())?;
        candidate.default_aliases = self.default_aliases;
        candidate.restore_known(&known)?;
        for (id, value) in delta
            .chords
            .iter()
            .flatten()
            .filter(|(id, _)| !self.has_action(id))
        {
            candidate.chords.insert(id.clone(), value.clone());
        }
        for (id, value) in delta
            .aliases
            .iter()
            .flatten()
            .filter(|(id, _)| !self.has_action(id))
        {
            candidate.aliases.insert(id.clone(), value.clone());
        }
        *self = candidate;
        Ok(())
    }

    fn restore_known(&mut self, known: &KeymapExport) -> Result<(), String> {
        for (id, value) in known.chords.iter().flatten() {
            let formatted = validate_optional_chord(value)?;
            self.chords.insert(id.clone(), formatted);
        }
        self.disable_defaults_owned_by_saved_chords();
        self.check_conflicts()?;
        for (id, alias) in known.aliases.iter().flatten() {
            self.set_alias(id, alias)?;
        }
        Ok(())
    }

    fn disable_defaults_owned_by_saved_chords(&mut self) {
        let owned: BTreeSet<_> = self
            .chords
            .values()
            .filter(|chord| !chord.is_empty())
            .map(|chord| chord::comparison(chord))
            .collect();
        for action in &self.actions {
            if self.chords.contains_key(&action.id) {
                continue;
            }
            let default = &action.default;
            if !default.is_empty() && owned.contains(&chord::comparison(default)) {
                self.chords.insert(action.id.clone(), String::new());
            }
        }
    }

    pub(super) fn check_conflicts(&self) -> Result<(), String> {
        let mut seen: BTreeMap<(KeymapContext, String), &str> = BTreeMap::new();
        for action in &self.actions {
            let chord = self.effective(action);
            if chord.is_empty() {
                continue;
            }
            let norm = chord::comparison(chord);
            let mut others = seen.iter();
            let conflict = others.find(|((context, other), _)| {
                *other == norm && contexts_overlap(*context, action.context)
            });
            if let Some((_, previous)) = conflict {
                return Err(format!(
                    "key chord {chord:?} of {:?}: expected no conflict with action {previous:?}",
                    action.id
                ));
            }
            seen.insert((action.context, norm), action.id.as_str());
        }
        Ok(())
    }
}

fn contexts_overlap(a: KeymapContext, b: KeymapContext) -> bool {
    if a == b || a == KeymapContext::Global || b == KeymapContext::Global {
        return true;
    }
    // A part can be active below each sketch, but a 2D and a 3D sketch are never open together.
    let is_sketch = |ctx| matches!(ctx, KeymapContext::Sketch2D | KeymapContext::Sketch3D);
    (a == KeymapContext::Part && is_sketch(b)) || (b == KeymapContext::Part && is_sketch(a))
}
