// SPDX-License-Identifier: GPL-2.0-only
//! Import/restore validation and conflict checking for `Keymap` overlays.
use super::{Keymap, KeymapContext, chord, format_chord, parse_chord};
use oblikovati_api::wire::KeymapExport;
use std::collections::{BTreeMap, BTreeSet};

impl Keymap {
    /// Replace the complete delta atomically; example: `keymap.import(&saved)?`.
    pub fn import(&mut self, delta: &KeymapExport) -> Result<(), String> {
        let mut candidate = Self::new(self.actions.clone())?;
        candidate.default_aliases = self.default_aliases;
        for (id, chord) in delta.chords.iter().flatten() {
            candidate.require_action(id)?;
            let chord = parse_chord(chord)?;
            chord::require_supported(&chord)?;
            if chord::reserved_bare(&chord) {
                return Err(format!(
                    "key chord {:?}: expected a modifier on an alphanumeric key",
                    format_chord(&chord)
                ));
            }
            candidate.chords.insert(id.clone(), format_chord(&chord));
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
            let chord = parse_chord(value)?;
            chord::require_supported(&chord)?;
            self.chords.insert(id.clone(), format_chord(&chord));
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
            let defaults = std::iter::once(&action.default).chain(&action.extra);
            if defaults
                .filter(|chord| !chord.is_empty())
                .any(|chord| owned.contains(&chord::comparison(chord)))
            {
                self.chords.insert(action.id.clone(), String::new());
            }
        }
    }

    pub(super) fn check_conflicts(&self) -> Result<(), String> {
        let mut seen: BTreeMap<(KeymapContext, String), &str> = BTreeMap::new();
        for action in &self.actions {
            let chords = std::iter::once(self.effective(action)).chain(
                action
                    .extra
                    .iter()
                    .filter(|_| !self.chords.contains_key(&action.id))
                    .map(String::as_str),
            );
            for chord in chords.filter(|chord| !chord.is_empty()) {
                let norm = chord::comparison(chord);
                for (existing_ctx, existing_norm) in seen.keys() {
                    if existing_norm == &norm && contexts_overlap(*existing_ctx, action.context) {
                        let previous = seen[&(*existing_ctx, existing_norm.clone())];
                        if previous != action.id {
                            return Err(format!(
                                "key chord {chord:?}: expected no conflict with action {previous:?}"
                            ));
                        }
                    }
                }
                seen.insert((action.context, norm), action.id.as_str());
            }
        }
        Ok(())
    }
}

fn contexts_overlap(a: KeymapContext, b: KeymapContext) -> bool {
    if a == b || a == KeymapContext::Global || b == KeymapContext::Global {
        return true;
    }
    let is_part_family = |ctx| {
        matches!(
            ctx,
            KeymapContext::Part | KeymapContext::Sketch2D | KeymapContext::Sketch3D
        )
    };
    is_part_family(a) && is_part_family(b)
}
