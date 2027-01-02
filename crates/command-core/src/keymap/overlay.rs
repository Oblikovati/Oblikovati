// SPDX-License-Identifier: GPL-2.0-only
//! Import/restore validation and conflict checking for `Keymap` overlays.
use super::{Keymap, KeymapAction, KeymapContext, chord, validate_optional_chord};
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
            chords: filter_known(delta.chords.as_ref(), |id| self.has_action(id)),
            aliases: filter_known(delta.aliases.as_ref(), |id| self.has_action(id)),
        };
        let mut candidate = Self::new(self.actions.clone())?;
        candidate.default_aliases = self.default_aliases;
        candidate.restore_known(&known)?;
        retain_unknown(&mut candidate.chords, delta.chords.as_ref(), |id| {
            self.has_action(id)
        });
        retain_unknown(&mut candidate.aliases, delta.aliases.as_ref(), |id| {
            self.has_action(id)
        });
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
        let mut seen: BTreeMap<(Place, String), &str> = BTreeMap::new();
        for action in &self.actions {
            let chord = self.effective(action);
            if chord.is_empty() {
                continue;
            }
            let norm = chord::comparison(chord);
            if let Some(previous) = find_conflict(&seen, place_of(action), &norm) {
                return Err(format!(
                    "key chord {chord:?} of {:?}: expected no conflict with action {previous:?}",
                    action.id
                ));
            }
            seen.insert((place_of(action), norm), action.id.as_str());
        }
        Ok(())
    }
}

fn filter_known(
    entries: Option<&BTreeMap<String, String>>,
    has_action: impl Fn(&str) -> bool,
) -> Option<BTreeMap<String, String>> {
    entries.map(|map| {
        map.iter()
            .filter(|(id, _)| has_action(id))
            .map(|(id, value)| (id.clone(), value.clone()))
            .collect()
    })
}

fn retain_unknown(
    target: &mut BTreeMap<String, String>,
    entries: Option<&BTreeMap<String, String>>,
    has_action: impl Fn(&str) -> bool,
) {
    for (id, value) in entries
        .iter()
        .copied()
        .flatten()
        .filter(|(id, _)| !has_action(id))
    {
        target.insert(id.clone(), value.clone());
    }
}

/// Where a chord works, and whether the router drops it while a sketch is open.
type Place = (KeymapContext, bool);

fn place_of(action: &KeymapAction) -> Place {
    (action.context, action.stops_in_sketch)
}

fn find_conflict<'a>(
    seen: &BTreeMap<(Place, String), &'a str>,
    context: Place,
    norm: &str,
) -> Option<&'a str> {
    seen.iter()
        .find(|((other_ctx, other), _)| *other == norm && contexts_overlap(*other_ctx, context))
        .map(|(_, &previous)| previous)
}

fn contexts_overlap((a, a_stops): Place, (b, b_stops): Place) -> bool {
    if a == b || a == KeymapContext::Global || b == KeymapContext::Global {
        return true;
    }
    // A part can be active below each sketch, but a 2D and a 3D sketch are never open together.
    let is_sketch = |ctx| matches!(ctx, KeymapContext::Sketch2D | KeymapContext::Sketch3D);
    (a == KeymapContext::Part && !a_stops && is_sketch(b))
        || (b == KeymapContext::Part && !b_stops && is_sketch(a))
}
