// SPDX-License-Identifier: GPL-2.0-only
//! Placements that the assembly refuses, and constraints that it cannot solve (#4308).

use crate::{AssemblyCommandSlice, AssemblyDocument, identity_transform};
use oblikovati_api::wire::{
    METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, METHOD_ASSEMBLY_CONSTRAINTS_SOLVE,
};
use oblikovati_foundation::DocumentId;

#[test]
fn a_placement_without_volume_is_refused_by_each_edit() {
    let mut doc = AssemblyDocument::new(DocumentId::new(66).unwrap(), "Flat");
    let mut flat = identity_transform();
    flat[10] = 0.0;
    let refused = doc.place_occurrence("F:1", "f.opd", flat.clone());
    assert!(refused.unwrap_err().to_string().contains("F:1"));
    assert!(doc.occurrences().is_empty());
    let id = doc
        .place_occurrence("F:1", "f.opd", identity_transform())
        .unwrap();
    assert!(doc.set_occurrence_transform(id, flat).is_err());
    assert_eq!(doc.occurrences()[0].transform, identity_transform());
    let mut mirror = identity_transform();
    mirror[0] = -1.0;
    doc.set_occurrence_transform(id, mirror).unwrap();
}

#[test]
fn a_solve_refuses_the_key_of_a_face_and_moves_nothing() {
    let mut doc = AssemblyDocument::new(DocumentId::new(67).unwrap(), "Keys");
    for name in ["A:1", "B:1"] {
        doc.place_occurrence(name, "a.opd", identity_transform())
            .unwrap();
    }
    let key = "0a".repeat(40);
    let mate = serde_json::json!({
        "a": {"occurrence": 1, "entity": "XY Plane"}, "b": {"occurrence": 2, "entity": key},
        "offset": 5.0, "solution": "opposed",
    });
    let mate = mate.to_string();
    AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, &mate)
        .unwrap();
    let solved =
        AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_CONSTRAINTS_SOLVE, "{}");
    let refused = solved.unwrap_err().to_string();
    assert!(
        refused.contains("cannot solve faces") && refused.contains(&key),
        "{refused}"
    );
    assert_eq!(doc.occurrences()[1].transform, identity_transform());
}
