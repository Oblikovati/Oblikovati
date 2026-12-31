// SPDX-License-Identifier: GPL-2.0-only
//! Generation-checked exact reference bindings for one document evaluation.

use crate::{
    DocumentGuid, EvaluationScope, HasEvaluationScope, ReferenceEnvelope,
    exact_names::{ExactNameTable, decode_envelope},
};
use std::sync::Arc;

/// An immutable exact-name index for one document evaluation. It owns no geometry recovery policy.
#[derive(Clone)]
pub struct ExactReferenceBindings<Entity> {
    document: DocumentGuid,
    scope: EvaluationScope,
    entries: Arc<NamedEntities<Entity>>,
}

/// The names, and the entity of each name at the same place.
struct NamedEntities<Entity> {
    names: ExactNameTable,
    entities: Vec<Entity>,
}

impl<Entity> ExactReferenceBindings<Entity> {
    /// Copy an index while retaining its current generation and document guard.
    pub fn clone_current<H: HasEvaluationScope + ?Sized>(
        &self,
        history: &H,
        document: DocumentGuid,
    ) -> Result<Self, String>
    where
        Entity: Clone,
    {
        self.require_owner(history, document)?;
        let entries = self.entries.clone();
        self.require_owner(history, document)?;
        Ok(Self {
            document: self.document,
            scope: self.scope.clone(),
            entries,
        })
    }

    /// Rebind exact references to a newer generation of the same owning history without copying entries.
    pub fn rebind_scope<H: HasEvaluationScope + ?Sized>(
        &self,
        history: &H,
        document: DocumentGuid,
    ) -> Result<Self, String> {
        if self.document != document {
            return Err(format!(
                "reference document {}: expected {document}",
                self.document
            ));
        }
        if !self.scope.belongs_to(history) {
            return Err("reference evaluation owner: expected its owning history".into());
        }
        Ok(Self {
            document: self.document,
            scope: history.evaluation_scope(),
            entries: Arc::clone(&self.entries),
        })
    }

    /// Admit names and entities together; duplicate names refuse the entire index.
    pub fn from_entries(
        document: DocumentGuid,
        scope: EvaluationScope,
        entries: impl IntoIterator<Item = (Vec<u8>, Entity)>,
    ) -> Result<Self, String> {
        let (names, entities) = entries.into_iter().unzip();
        Self::index(document, scope, names, entities).map(|(bindings, _)| bindings)
    }

    /// Admit names and entities as [`Self::from_entries`], then resolve each name in the finished
    /// index and compare its entity with the given one. Example:
    /// `ExactReferenceBindings::from_verified_entries(doc, (scope, &history), entries, Shape::is_same)?`.
    pub fn from_verified_entries<H: HasEvaluationScope + ?Sized>(
        document: DocumentGuid,
        (scope, history): (EvaluationScope, &H),
        entries: Vec<(Vec<u8>, Entity)>,
        is_same: impl Fn(&Entity, &Entity) -> bool,
    ) -> Result<Self, String>
    where
        Entity: Clone,
    {
        let (names, given): (Vec<_>, Vec<Entity>) = entries.into_iter().unzip();
        let (bindings, places) = Self::index(document, scope, names, given.clone())?;
        bindings.require_owner(history, document)?;
        bindings.require_round_trip(&places, &given, is_same)?;
        Ok(bindings)
    }

    fn require_round_trip(
        &self,
        places: &[usize],
        given: &[Entity],
        is_same: impl Fn(&Entity, &Entity) -> bool,
    ) -> Result<(), String> {
        let NamedEntities { names, entities } = &*self.entries;
        let is_lost = |(place, entity): &(&usize, &Entity)| {
            !names.resolves_to_itself(**place) || !is_same(&entities[**place], entity)
        };
        match places.iter().zip(given).find(is_lost) {
            Some((place, _)) => Err(lost_reference(&names.names()[*place])),
            None => Ok(()),
        }
    }

    fn index(
        document: DocumentGuid,
        scope: EvaluationScope,
        names: Vec<Vec<u8>>,
        entities: Vec<Entity>,
    ) -> Result<(Self, Vec<usize>), String> {
        require_live_scope(&scope)?;
        let (names, places) = ExactNameTable::build(document, names)?;
        let entities = placed(entities, &places);
        require_live_scope(&scope)?;
        let entries = Arc::new(NamedEntities { names, entities });
        let bindings = Self {
            document,
            scope,
            entries,
        };
        Ok((bindings, places))
    }

    /// Resolve only within the current owning history and requested kind.
    pub fn bind<'a, H: HasEvaluationScope + ?Sized>(
        &'a self,
        history: &'a H,
        document: DocumentGuid,
        encoded: &[u8],
        expected_kind: u32,
    ) -> Result<&'a Entity, String> {
        self.require_owner(history, document)?;
        // Admission checked each stored name, so an exact match needs no second full decode (#4410).
        if let Some(place) = self.entries.names.place(encoded) {
            require_kind(&decode_envelope(encoded)?, expected_kind)?;
            return Ok(&self.entries.entities[place]);
        }
        self.bind_canonical(document, encoded, expected_kind)
    }

    fn bind_canonical(
        &self,
        document: DocumentGuid,
        encoded: &[u8],
        expected_kind: u32,
    ) -> Result<&Entity, String> {
        let names = &self.entries.names;
        names.checked_depth(document, encoded)?;
        let envelope = decode_envelope(encoded)?;
        require_kind(&envelope, expected_kind)?;
        let canonical = envelope
            .encode_current()
            .map_err(|cause| cause.to_string())?;
        let place = names.place(&canonical);
        place
            .map(|place| &self.entries.entities[place])
            .ok_or_else(|| missing_reference(&envelope))
    }

    /// Read canonical names in byte order, with the same freshness guard as binding.
    pub fn encoded_keys<'a, H: HasEvaluationScope + ?Sized>(
        &'a self,
        history: &'a H,
        document: DocumentGuid,
    ) -> Result<impl Iterator<Item = &'a [u8]>, String> {
        self.require_owner(history, document)?;
        Ok(self.entries.names.names().iter().map(Vec::as_slice))
    }

    /// The names of [`Self::encoded_keys`] for an owner that keeps them, without a copy.
    /// Example: `let live = bindings.shared_keys(&history, document)?;`.
    pub fn shared_keys<H: HasEvaluationScope + ?Sized>(
        &self,
        history: &H,
        document: DocumentGuid,
    ) -> Result<Arc<Vec<Vec<u8>>>, String> {
        self.require_owner(history, document)?;
        Ok(Arc::clone(self.entries.names.names()))
    }

    fn require_owner<H: HasEvaluationScope + ?Sized>(
        &self,
        history: &H,
        document: DocumentGuid,
    ) -> Result<(), String> {
        if self.document != document {
            return Err(format!(
                "reference document {document}: expected {}",
                self.document
            ));
        }
        if !self.scope.is_current(history) {
            return Err(format!(
                "reference evaluation generation {}: expected its current owning history",
                self.scope.generation()
            ));
        }
        Ok(())
    }
}

fn require_live_scope(scope: &EvaluationScope) -> Result<(), String> {
    if scope.is_superseded() {
        return Err(format!(
            "reference evaluation generation {}: expected a live unchanged owner",
            scope.generation()
        ));
    }
    Ok(())
}

/// Put each entity at its place. `places` has each index of `entities` one time.
fn placed<Entity>(entities: Vec<Entity>, places: &[usize]) -> Vec<Entity> {
    let mut slots: Vec<Option<Entity>> = entities.iter().map(|_| None).collect();
    for (place, entity) in places.iter().zip(entities) {
        slots[*place] = Some(entity);
    }
    slots.into_iter().flatten().collect()
}

fn require_kind(envelope: &ReferenceEnvelope<'_>, expected: u32) -> Result<(), String> {
    if envelope.kind != expected {
        return Err(format!(
            "reference kind {}: expected {expected}",
            envelope.kind
        ));
    }
    Ok(())
}

fn lost_reference(name: &[u8]) -> String {
    format!("reference name {name:02x?}: expected exact entity round trip")
}

fn missing_reference(envelope: &ReferenceEnvelope<'_>) -> String {
    format!(
        "reference context {}, kind {}, payload {:?}: expected an exact entity in the current evaluation",
        envelope.context, envelope.kind, envelope.payload
    )
}

#[cfg(test)]
#[path = "exact_bindings_tests.rs"]
mod tests;
