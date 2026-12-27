// SPDX-License-Identifier: GPL-2.0-only
//! Generation-checked exact reference bindings for one document evaluation.

use crate::{
    DocumentGuid, EvaluationScope, HasEvaluationScope, ReferenceEnvelope, ReferenceScheme,
    SemanticReferenceName, identity::check_topology_name,
};
use std::collections::{BTreeMap, btree_map::Entry};
use std::sync::Arc;

/// An immutable exact-name index for one document evaluation. It owns no geometry recovery policy.
#[derive(Clone)]
pub struct ExactReferenceBindings<Entity> {
    document: DocumentGuid,
    scope: EvaluationScope,
    entries: Arc<NameIndex<Entity>>,
}

/// An entity with the depth of the parent chain of its name. The depth is absent when the name can
/// not be a parent: another scheme, or not a topology kind.
#[derive(Clone)]
struct Admitted<Entity> {
    entity: Entity,
    depth: Option<usize>,
}

type NameIndex<Entity> = BTreeMap<Vec<u8>, Admitted<Entity>>;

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
        if let Some(found) = self.entries.get(encoded) {
            require_kind(&decode_envelope(encoded)?, expected_kind)?;
            return Ok(&found.entity);
        }
        self.bind_canonical(document, encoded, expected_kind)
    }

    fn bind_canonical(
        &self,
        document: DocumentGuid,
        encoded: &[u8],
        expected_kind: u32,
    ) -> Result<&Entity, String> {
        let (envelope, _) = decoded_binding_key(encoded, document, &self.entries)?;
        require_kind(&envelope, expected_kind)?;
        let canonical = envelope
            .encode_current()
            .map_err(|cause| cause.to_string())?;
        self.entries
            .get(&canonical)
            .map(|found| &found.entity)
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

/// The checked envelope of a name and the depth of its parent chain. Each name in `admitted` is in
/// `document` and passed this check, so it is not checked again as a parent (#4410).
fn decoded_binding_key<'a, Entity>(
    encoded: &'a [u8],
    document: DocumentGuid,
    admitted: &NameIndex<Entity>,
) -> Result<(ReferenceEnvelope<'a>, Option<usize>), String> {
    let envelope = decode_envelope(encoded)?;
    validate_reference_kind(envelope.kind)?;
    let actual = resolve_scheme_document(&envelope, encoded, document, admitted)?;
    if let Some((actual, _)) = actual
        && actual != document
    {
        return Err(format!("reference document {actual}: expected {document}"));
    }
    let depth = actual.filter(|_| matches!(envelope.kind, 1..=4));
    Ok((envelope, depth.map(|(_, depth)| depth)))
}

fn validate_reference_kind(kind: u32) -> Result<(), String> {
    if !matches!(kind, 1..=4 | 10 | 11 | 20 | 21) {
        return Err(format!(
            "reference kind {kind}: expected face/edge/vertex/body (1..4), feature (10), parameter (11), document (20), or external (21)"
        ));
    }
    Ok(())
}

fn resolve_scheme_document<Entity>(
    envelope: &ReferenceEnvelope<'_>,
    encoded: &[u8],
    document: DocumentGuid,
    admitted: &NameIndex<Entity>,
) -> Result<Option<(DocumentGuid, usize)>, String> {
    match envelope.scheme {
        ReferenceScheme::Semantic => {
            Ok(Some((SemanticReferenceName::decode_document(encoded)?, 0)))
        }
        ReferenceScheme::Derived => {
            Ok(Some(resolve_derived_document(encoded, document, admitted)?))
        }
        ReferenceScheme::Legacy | ReferenceScheme::Current => Ok(None),
    }
}

fn resolve_derived_document<Entity>(
    encoded: &[u8],
    document: DocumentGuid,
    admitted: &NameIndex<Entity>,
) -> Result<(DocumentGuid, usize), String> {
    let known = |name: &[u8]| {
        admitted
            .get(name)
            .and_then(|found| found.depth)
            .map(|depth| (document, depth))
    };
    check_topology_name(encoded, &known)
}

fn insert_exact_entry<Entity>(
    entries: &mut NameIndex<Entity>,
    document: DocumentGuid,
    encoded: &[u8],
    entity: Entity,
) -> Result<(), String> {
    let (envelope, depth) = decoded_binding_key(encoded, document, entries)?;
    let canonical = envelope
        .encode_current()
        .map_err(|cause| cause.to_string())?;
    let Entry::Vacant(slot) = entries.entry(canonical) else {
        return Err(duplicate_reference(&envelope));
    };
    slot.insert(Admitted { entity, depth });
    Ok(())
}

fn duplicate_reference(envelope: &ReferenceEnvelope<'_>) -> String {
    format!(
        "reference context {}, kind {}, payload {:?}: expected one entity per exact name",
        envelope.context, envelope.kind, envelope.payload
    )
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
