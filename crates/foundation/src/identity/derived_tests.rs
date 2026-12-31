// SPDX-License-Identifier: GPL-2.0-only
//! Limits and refusals of names derived from parent names.
use super::{
    CheckedParent, DerivedReferenceName, DocumentGuid, ReferenceEnvelope, ReferenceScheme,
    SemanticReferenceName, topology_reference_document,
};

fn document(digit: char) -> DocumentGuid {
    "11111111-2222-3333-4444-555555555555"
        .replace('1', &digit.to_string())
        .parse()
        .unwrap()
}

fn face(owner: DocumentGuid, local: u64) -> Vec<u8> {
    let name = SemanticReferenceName::new(owner, 1, 1, "sketch-prism", "side", &[local]);
    name.unwrap().encode().unwrap()
}

fn edge(role: &str, parents: &[Vec<u8>]) -> Result<Vec<u8>, String> {
    DerivedReferenceName::new(document('1'), 2, 2, role, parents)?.encode()
}

fn refusal<T>(result: Result<T, String>) -> String {
    result.err().expect("the name must be refused")
}

#[test]
fn the_order_of_the_parents_does_not_change_the_name() {
    let (first, second) = (face(document('1'), 1), face(document('1'), 2));
    let name = edge("rim", &[second.clone(), first.clone()]).unwrap();
    assert_eq!(name, edge("rim", &[first.clone(), second.clone()]).unwrap());
    let mut expected = [first, second];
    expected.sort();
    let decoded = DerivedReferenceName::decode(&name).unwrap();
    assert_eq!(decoded.parents(), expected);
}

#[test]
fn a_name_needs_a_role_and_distinct_parents() {
    let parent = face(document('1'), 1);
    let long = "a".repeat(65);
    for role in ["", "Rim", "rim 1", long.as_str()] {
        let error = refusal(edge(role, std::slice::from_ref(&parent)));
        assert!(error.contains(&format!("role {role:?}")), "{error}");
    }
    assert!(refusal(edge("rim", &[])).contains("derived parents 0"));
    let twice = refusal(edge("rim", &[parent.clone(), parent]));
    assert!(twice.contains("distinct"), "{twice}");
}

#[test]
fn a_set_above_sixteen_parents_becomes_one_digest() {
    let many: Vec<_> = (1..=300).map(|local| face(document('1'), local)).collect();
    let parents = |name: &[u8]| DerivedReferenceName::decode(name).unwrap().parents().len();
    assert_eq!(parents(&edge("rim", &many[..16]).unwrap()), 16);
    let name = edge("rim", &many).unwrap();
    assert_eq!(parents(&name), 1);
    let mut reversed = many.clone();
    reversed.reverse();
    assert_eq!(name, edge("rim", &reversed).unwrap());
    let others = [&many[..299], &many[1..], &many[..17]];
    assert!(others.iter().all(|set| edge("rim", set).unwrap() != name));
    let mut twice = many.clone();
    twice.push(many[0].clone());
    assert!(refusal(edge("rim", &twice)).contains("distinct"));
}

#[test]
fn a_parent_of_another_document_is_refused() {
    let error = refusal(edge("rim", &[face(document('9'), 1)]));
    assert!(error.contains(&document('1').to_string()), "{error}");
}

#[test]
fn a_long_chain_of_parents_stays_bounded_and_deterministic() {
    let chain = || {
        (0..40).fold(face(document('1'), 1), |parent, _| {
            edge("rim", &[parent]).unwrap()
        })
    };
    let name = chain();
    assert!(name.len() < 2048, "{} bytes", name.len());
    assert_eq!(name, chain());
    assert_eq!(topology_reference_document(&name), Ok(document('1')));
}

/// A derived name with a payload that the constructor cannot make.
fn forged(payload: &[u8]) -> Vec<u8> {
    let envelope = ReferenceEnvelope {
        scheme: ReferenceScheme::Derived,
        context: 2,
        kind: 2,
        payload,
    };
    envelope.encode_current().unwrap()
}

fn payload(owner: DocumentGuid, parents: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = owner.as_bytes().to_vec();
    bytes.extend_from_slice(&[3, b'r', b'i', b'm', parents.len() as u8]);
    for parent in parents {
        bytes.extend_from_slice(&(parent.len() as u16).to_le_bytes());
        bytes.extend_from_slice(parent);
    }
    bytes
}

#[test]
fn damaged_bytes_are_refused_with_the_cause() {
    let own = document('1');
    let good = payload(own, &[face(own, 1)]);
    assert!(DerivedReferenceName::decode(&forged(&good)).is_ok());
    let trailing = [good.as_slice(), &[0]].concat();
    let cases = [
        (forged(&trailing), "trailing bytes 1"),
        (forged(&good[..good.len() - 1]), "derived payload remaining"),
        (forged(&payload(own, &[])), "derived parent count 0"),
        (
            forged(&payload(own, &[face(document('9'), 1)])),
            "in document 11111111",
        ),
        (face(own, 1), "expected derived"),
    ];
    for (bytes, expected) in cases {
        let error = refusal(DerivedReferenceName::decode(&bytes));
        assert!(error.contains(expected), "{expected}: {error}");
    }
}

#[test]
fn only_topology_names_have_an_owning_document() {
    let current = ReferenceEnvelope {
        scheme: ReferenceScheme::Current,
        context: 1,
        kind: 1,
        payload: &[1],
    };
    let error = refusal(topology_reference_document(
        &current.encode_current().unwrap(),
    ));
    assert!(error.contains("expected semantic or derived"), "{error}");
}

#[test]
fn numbered_names_have_the_bytes_of_single_names() {
    let owner = document('1');
    let single = |sources: &[u64]| {
        let name = SemanticReferenceName::new(owner, 3, 2, "mesh", "edge", sources);
        name.unwrap()
    };
    let names = single(&[4, 1]).numbered().unwrap();
    for number in [1, 255, 256, u64::MAX] {
        assert_eq!(names.name(number), single(&[4, number]).encode());
    }
    assert!(names.name(0).unwrap_err().contains("nonzero"));
    assert!(refusal(single(&[]).numbered()).contains("last source"));
}

/// More than 16 parents become one digest, and a deep parent becomes a digest too.
#[test]
fn a_name_from_checked_parents_has_the_same_bytes_in_one_step() {
    let owner = document('1');
    let mut deep = face(owner, 1);
    for _ in 0..7 {
        deep = edge("rim", &[deep]).unwrap();
    }
    for count in [1_u64, 16, 17] {
        let faces = (2..=count).map(|local| face(owner, local));
        let parents: Vec<_> = [deep.clone()].into_iter().chain(faces).collect();
        let checked: Vec<_> = parents
            .iter()
            .map(|key| CheckedParent::new(key).unwrap())
            .collect();
        let checked: Vec<_> = checked.iter().collect();
        let direct = DerivedReferenceName::encode_checked((owner, 2, 2), "rim", &checked);
        assert_eq!(direct, edge("rim", &parents));
    }
}
