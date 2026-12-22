// SPDX-License-Identifier: GPL-2.0-only
//! Generation-checked exact reference bindings for one document evaluation.

use crate::{
    DocumentGuid, EvaluationScope, HasEvaluationScope, PreparedCandidateSeal, PreparedPublication,
    PublicationToken, ReferenceEnvelope, ReferenceScheme, SealedCandidate, SemanticReferenceName,
    topology_reference_document,
};
use std::collections::{BTreeMap, btree_map::Entry};
use std::sync::Arc;

/// An immutable exact-name index for one document evaluation. It owns no geometry recovery policy.
#[derive(Clone)]
pub struct ExactReferenceBindings<Entity> {
    document: DocumentGuid,
    scope: EvaluationScope,
    entries: Arc<BTreeMap<Vec<u8>, Entity>>,
}

/// An exact index prepared for one private edit.
pub struct PreparedExactReferenceBindings<Entity> {
    seal: PreparedCandidateSeal,
    bindings: ExactReferenceBindings<Entity>,
}

impl<Entity> PreparedExactReferenceBindings<Entity> {
    /// Validate every name before the candidate can be published.
    pub fn new<C: SealedCandidate + ?Sized>(
        candidate: &C,
        document: DocumentGuid,
        entries: impl IntoIterator<Item = (Vec<u8>, Entity)>,
    ) -> Result<Self, String> {
        build_prepared_bindings(candidate, document, entries)
    }

    /// Prepare names for a dependent history under the same source candidate.
    pub fn for_dependent<C: SealedCandidate + ?Sized>(
        dependent: &C,
        document: DocumentGuid,
        entries: impl IntoIterator<Item = (Vec<u8>, Entity)>,
    ) -> Result<Self, String> {
        build_prepared_bindings(dependent, document, entries)
    }
}

fn build_prepared_bindings<Entity, C: SealedCandidate + ?Sized>(
    candidate: &C,
    document: DocumentGuid,
    entries: impl IntoIterator<Item = (Vec<u8>, Entity)>,
) -> Result<PreparedExactReferenceBindings<Entity>, String> {
    let source_scope = candidate.candidate_source_scope();
    let bindings = ExactReferenceBindings::from_entries(document, source_scope.clone(), entries)?;
    verify_prepared_entries(&bindings, &source_scope, document)?;
    Ok(PreparedExactReferenceBindings {
        seal: candidate.candidate_seal(),
        bindings,
    })
}

fn verify_prepared_entries<Entity>(
    bindings: &ExactReferenceBindings<Entity>,
    source_scope: &EvaluationScope,
    document: DocumentGuid,
) -> Result<(), String> {
    for (key, entity) in bindings.entries.iter() {
        let kind = ReferenceEnvelope::decode(key)
            .map_err(|error| error.to_string())?
            .kind;
        let resolved = bindings.bind(source_scope, document, key, kind)?;
        if !std::ptr::eq(entity, resolved) {
            return Err(format!(
                "prepared name {key:?}: expected the captured entity"
            ));
        }
    }
    Ok(())
}

impl<Entity> PreparedPublication for PreparedExactReferenceBindings<Entity> {
    type Output = ExactReferenceBindings<Entity>;

    fn validate(&self, candidate: &dyn SealedCandidate) -> Result<(), String> {
        if !self.seal.matches(candidate) {
            return Err("prepared name bindings: expected their exact private candidate".into());
        }
        if self.bindings.scope.is_superseded() {
            return Err("prepared name bindings: expected the unchanged source history".into());
        }
        Ok(())
    }

    fn validate_target(&self, source: &EvaluationScope) -> Result<(), String> {
        if !self.bindings.scope.same_scope(source) {
            return Err("prepared name bindings: expected their exact target history".into());
        }
        Ok(())
    }

    fn install(mut self, token: &PublicationToken) -> Self::Output {
        self.bindings.scope = token.scope();
        self.bindings
    }
}

impl<Entity> ExactReferenceBindings<Entity> {
    /// Copy exact entries while their original owner remains current.
    pub fn capture_entries<H: HasEvaluationScope + ?Sized>(
        &self,
        history: &H,
        document: DocumentGuid,
    ) -> Result<Vec<(Vec<u8>, Entity)>, String>
    where
        Entity: Clone,
    {
        self.require_owner(history, document)?;
        let entries = self
            .entries
            .iter()
            .map(|(key, entity)| (key.clone(), entity.clone()))
            .collect();
        self.require_owner(history, document)?;
        Ok(entries)
    }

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

    /// Capture the shared validated entry table in O(1) while the source generation is current.
    pub fn capture_shared<H: HasEvaluationScope + ?Sized>(
        &self,
        history: &H,
        document: DocumentGuid,
    ) -> Result<Arc<BTreeMap<Vec<u8>, Entity>>, String> {
        self.require_owner(history, document)?;
        let entries = Arc::clone(&self.entries);
        self.require_owner(history, document)?;
        Ok(entries)
    }

    /// Restore a previously validated shared entry table into a live scope in O(1).
    pub fn restore_shared(
        document: DocumentGuid,
        scope: EvaluationScope,
        entries: Arc<BTreeMap<Vec<u8>, Entity>>,
    ) -> Result<Self, String> {
        require_live_scope(&scope)?;
        Ok(Self {
            document,
            scope,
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
        require_live_scope(&scope)?;
        let mut indexed = BTreeMap::new();
        for (encoded, entity) in entries {
            insert_exact_entry(&mut indexed, document, &encoded, entity)?;
        }
        require_live_scope(&scope)?;
        Ok(Self {
            document,
            scope,
            entries: Arc::new(indexed),
        })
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
        if let Some(entity) = self.entries.get(encoded) {
            require_kind(&decode_envelope(encoded)?, expected_kind)?;
            return Ok(entity);
        }
        let envelope = decoded_binding_key(encoded, document)?;
        require_kind(&envelope, expected_kind)?;
        let canonical = envelope
            .encode_current()
            .map_err(|cause| cause.to_string())?;
        self.entries
            .get(&canonical)
            .ok_or_else(|| missing_reference(&envelope))
    }

    /// Read canonical names in byte order, with the same freshness guard as binding.
    pub fn encoded_keys<'a, H: HasEvaluationScope + ?Sized>(
        &'a self,
        history: &'a H,
        document: DocumentGuid,
    ) -> Result<impl Iterator<Item = &'a [u8]>, String> {
        self.require_owner(history, document)?;
        Ok(self.entries.keys().map(Vec::as_slice))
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

fn decode_envelope(encoded: &[u8]) -> Result<ReferenceEnvelope<'_>, String> {
    ReferenceEnvelope::decode(encoded).map_err(|cause| cause.to_string())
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

fn decoded_binding_key(
    encoded: &[u8],
    document: DocumentGuid,
) -> Result<ReferenceEnvelope<'_>, String> {
    let envelope = decode_envelope(encoded)?;
    if !matches!(envelope.kind, 1..=4 | 10 | 11 | 20 | 21) {
        return Err(format!(
            "reference kind {}: expected face/edge/vertex/body (1..4), feature (10), parameter (11), document (20), or external (21)",
            envelope.kind
        ));
    }
    let actual = match envelope.scheme {
        ReferenceScheme::Semantic => Some(SemanticReferenceName::decode_document(encoded)?),
        ReferenceScheme::Derived => Some(topology_reference_document(encoded)?),
        ReferenceScheme::Legacy | ReferenceScheme::Current => None,
    };
    if let Some(actual) = actual
        && actual != document
    {
        return Err(format!("reference document {actual}: expected {document}"));
    }
    Ok(envelope)
}

fn insert_exact_entry<Entity>(
    entries: &mut BTreeMap<Vec<u8>, Entity>,
    document: DocumentGuid,
    encoded: &[u8],
    entity: Entity,
) -> Result<(), String> {
    let envelope = decoded_binding_key(encoded, document)?;
    let canonical = envelope
        .encode_current()
        .map_err(|cause| cause.to_string())?;
    match entries.entry(canonical) {
        Entry::Vacant(slot) => {
            slot.insert(entity);
            Ok(())
        }
        Entry::Occupied(_) => Err(format!(
            "reference context {}, kind {}, payload {:?}: expected one entity per exact name",
            envelope.context, envelope.kind, envelope.payload
        )),
    }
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
