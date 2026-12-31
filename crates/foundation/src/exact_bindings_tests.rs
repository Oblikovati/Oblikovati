// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{DerivedReferenceName, ReferenceScheme, SemanticReferenceName};
use std::sync::atomic::{AtomicU64, Ordering};

struct Owner(Arc<AtomicU64>);

impl HasEvaluationScope for Owner {
    fn evaluation_scope(&self) -> EvaluationScope {
        EvaluationScope::new(&self.0, self.0.load(Ordering::Acquire))
    }
}

fn document(text: &str) -> DocumentGuid {
    text.parse().unwrap()
}

fn face_key(document: DocumentGuid, index: u64) -> Vec<u8> {
    SemanticReferenceName::new(document, 1, 1, "derived-part", "face", &[index])
        .unwrap()
        .encode()
        .unwrap()
}

fn fixture() -> (Owner, DocumentGuid, Vec<u8>, ExactReferenceBindings<u8>) {
    let owner = Owner(Arc::new(AtomicU64::new(1)));
    let doc = document("11111111-2222-3333-4444-555555555555");
    let key = face_key(doc, 1);
    let scope = owner.evaluation_scope();
    let bindings = ExactReferenceBindings::from_entries(doc, scope, [(key.clone(), 7)]).unwrap();
    (owner, doc, key, bindings)
}

#[test]
fn a_stored_name_binds_only_with_its_kind_document_and_generation() {
    let (owner, doc, key, bindings) = fixture();
    assert_eq!(bindings.bind(&owner, doc, &key, 1), Ok(&7));
    let kind = bindings.bind(&owner, doc, &key, 2).unwrap_err();
    assert!(kind.contains("kind 1: expected 2"), "{kind}");
    let other = document("99999999-2222-3333-4444-555555555555");
    assert!(bindings.bind(&owner, other, &key, 1).is_err());
    owner.0.fetch_add(1, Ordering::AcqRel);
    let stale = bindings.bind(&owner, doc, &key, 1).unwrap_err();
    assert!(stale.contains("generation 1"), "{stale}");
}

#[test]
fn an_unknown_name_is_checked_before_it_is_reported_missing() {
    let (owner, doc, key, bindings) = fixture();
    let missing = bindings
        .bind(&owner, doc, &face_key(doc, 2), 1)
        .unwrap_err();
    assert!(missing.contains("expected an exact entity"), "{missing}");
    let other = document("99999999-2222-3333-4444-555555555555");
    let foreign = bindings
        .bind(&owner, doc, &face_key(other, 1), 1)
        .unwrap_err();
    assert!(foreign.contains("reference document"), "{foreign}");
    let mut long = key;
    long.push(0);
    assert!(bindings.bind(&owner, doc, &long, 1).is_err());
}

#[test]
fn a_nested_name_with_a_foreign_or_damaged_parent_is_refused() {
    let (owner, doc, face, _) = fixture();
    let edge = DerivedReferenceName::new(doc, 1, 2, "incidence", &[face, face_key(doc, 2)]);
    let edge = edge.unwrap().encode().unwrap();
    let vertex = DerivedReferenceName::new(doc, 1, 3, "incidence", std::slice::from_ref(&edge));
    let vertex = vertex.unwrap().encode().unwrap();
    let admit = |key: Vec<u8>| {
        ExactReferenceBindings::from_entries(doc, owner.evaluation_scope(), [(key, 1_u8)])
            .map(|_| ())
    };
    assert_eq!(admit(vertex.clone()), Ok(()));
    let tag = b"derived-part";
    let position = vertex
        .windows(tag.len())
        .position(|part| part == tag)
        .unwrap();
    let mut damaged = vertex;
    damaged[position] = b'D';
    let error = admit(damaged).unwrap_err();
    assert!(error.contains("semantic tag"), "{error}");
}

#[test]
fn an_index_moves_to_a_new_generation_only_for_its_own_history_and_document() {
    let (owner, doc, key, bindings) = fixture();
    owner.0.fetch_add(1, Ordering::AcqRel);
    let moved = bindings.rebind_scope(&owner, doc).unwrap();
    assert_eq!(moved.bind(&owner, doc, &key, 1), Ok(&7));
    let refusal = |result: Result<ExactReferenceBindings<u8>, String>| result.err().unwrap();
    let (stranger, _, _, _) = fixture();
    let error = refusal(bindings.rebind_scope(&stranger, doc));
    assert!(error.contains("expected its owning history"), "{error}");
    let other = document("99999999-2222-3333-4444-555555555555");
    let error = refusal(bindings.rebind_scope(&owner, other));
    assert!(error.contains(&format!("expected {other}")), "{error}");
}

#[test]
fn a_copy_and_the_key_list_need_the_current_generation() {
    let (owner, doc, key, bindings) = fixture();
    let copy = bindings.clone_current(&owner, doc).unwrap();
    let keys: Vec<_> = copy.encoded_keys(&owner, doc).unwrap().collect();
    assert_eq!(keys, [key.as_slice()]);
    owner.0.fetch_add(1, Ordering::AcqRel);
    assert!(bindings.clone_current(&owner, doc).is_err());
    assert!(bindings.encoded_keys(&owner, doc).is_err());
}

#[test]
fn an_index_refuses_a_repeated_name_and_a_stale_scope() {
    let (owner, doc, key, _) = fixture();
    let twice = [(key.clone(), 1_u8), (key.clone(), 2)];
    let error = ExactReferenceBindings::from_entries(doc, owner.evaluation_scope(), twice);
    let error = error.err().unwrap();
    assert!(error.contains("one entity per exact name"), "{error}");
    let stale = owner.evaluation_scope();
    owner.0.fetch_add(1, Ordering::AcqRel);
    let error = ExactReferenceBindings::from_entries(doc, stale, [(key, 1_u8)]);
    let error = error.err().unwrap();
    assert!(error.contains("expected a live unchanged owner"), "{error}");
}

#[test]
fn a_name_of_an_unsupported_kind_is_refused() {
    let (owner, doc, _, _) = fixture();
    let envelope = ReferenceEnvelope {
        scheme: ReferenceScheme::Current,
        context: 1,
        kind: 9,
        payload: &[1],
    };
    let key = envelope.encode_current().unwrap();
    let error = ExactReferenceBindings::from_entries(doc, owner.evaluation_scope(), [(key, 1_u8)]);
    let error = error.err().unwrap();
    assert!(error.contains("reference kind 9"), "{error}");
}

fn child(document: DocumentGuid, kind: u32, parent: &[u8]) -> Vec<u8> {
    let name = DerivedReferenceName::new(document, 1, kind, "incidence", &[parent.to_vec()]);
    name.unwrap().encode().unwrap()
}

#[test]
fn a_child_name_gives_the_same_entry_before_and_after_its_parent() {
    let (owner, doc, face, _) = fixture();
    let edge = child(doc, 2, &face);
    let corner = child(doc, 3, &edge);
    let mut entries = [(face, 1), (edge, 2), (corner.clone(), 3)];
    for _ in 0..2 {
        let scope = owner.evaluation_scope();
        let bindings = ExactReferenceBindings::from_entries(doc, scope, entries.clone()).unwrap();
        assert_eq!(bindings.bind(&owner, doc, &corner, 3), Ok(&3));
        entries.reverse();
    }
}

#[test]
fn an_admitted_name_of_another_scheme_is_still_no_parent() {
    let (owner, doc, _, _) = fixture();
    let plain = ReferenceEnvelope {
        scheme: ReferenceScheme::Current,
        context: 1,
        kind: 1,
        payload: b"plain",
    };
    let plain = plain.encode_current().unwrap();
    let mut payload = doc.as_bytes().to_vec();
    payload.extend([1, b'a', 1]);
    payload.extend((plain.len() as u16).to_le_bytes());
    payload.extend(&plain);
    let forged = ReferenceEnvelope {
        scheme: ReferenceScheme::Derived,
        context: 1,
        kind: 2,
        payload: &payload,
    };
    let entries = [(plain, 1), (forged.encode_current().unwrap(), 2)];
    let refused = ExactReferenceBindings::from_entries(doc, owner.evaluation_scope(), entries);
    let cause = refused.err().unwrap();
    assert!(cause.contains("expected semantic or derived"), "{cause}");
}

#[test]
fn verified_entries_refuse_an_entity_that_does_not_come_back() {
    let (owner, doc, face, _) = fixture();
    let entries = || vec![(face_key(doc, 2), 5_u8), (face.clone(), 7)];
    let build = |is_same: fn(&u8, &u8) -> bool| {
        let guard = (owner.evaluation_scope(), &owner);
        ExactReferenceBindings::from_verified_entries(doc, guard, entries(), is_same)
    };
    let bindings = build(u8::eq).unwrap();
    assert_eq!(bindings.bind(&owner, doc, &face, 1), Ok(&7));
    let shared = bindings.shared_keys(&owner, doc).unwrap();
    assert_eq!(*shared, [face.clone(), face_key(doc, 2)]);
    let lost = build(|_, given| *given != 7).err().unwrap();
    assert!(lost.contains("exact entity round trip"), "{lost}");
}
