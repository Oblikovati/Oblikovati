// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::DerivedReferenceName;

fn document() -> DocumentGuid {
    "11111111-2222-3333-4444-555555555555".parse().unwrap()
}

fn face(number: u64) -> Vec<u8> {
    let name = SemanticReferenceName::new(document(), 1, 1, "mesh", "face", &[number]);
    name.unwrap().encode().unwrap()
}

#[test]
fn each_given_name_has_its_place_in_the_sorted_table() {
    let given: Vec<_> = [300, 2, 1, 256].map(face).to_vec();
    let (table, places) = ExactNameTable::build(document(), given.clone()).unwrap();
    assert!(table.names().is_sorted());
    for (name, place) in given.iter().zip(places) {
        assert_eq!(table.place(name), Some(place));
        assert!(table.resolves_to_itself(place));
    }
    assert_eq!(table.place(&face(3)), None);
}

#[test]
fn a_name_that_is_not_in_order_does_not_resolve_to_itself() {
    let table = ExactNameTable {
        names: Arc::new([2, 1, 3].map(face).to_vec()),
        depths: vec![None; 3],
    };
    assert_eq!(
        [0, 1, 2].map(|place| table.resolves_to_itself(place)),
        [false, false, true]
    );
}

#[test]
fn a_legacy_name_is_stored_in_its_current_form() {
    // The context, the kind 1 and the length 0 of the payload.
    let mut legacy = vec![0; 16];
    legacy[8] = 1;
    let current = [b"OKRK\x01".to_vec(), legacy.clone()].concat();
    let (table, _) = ExactNameTable::build(document(), vec![legacy]).unwrap();
    assert_eq!(**table.names(), [current]);
}

#[test]
fn a_parent_gives_its_depth_to_its_children() {
    let child = |kind: u32, parent: Vec<u8>| {
        let name = DerivedReferenceName::new(document(), 1, kind, "incidence", &[parent]);
        name.unwrap().encode().unwrap()
    };
    let edge = child(2, face(1));
    let corner = child(3, edge.clone());
    let (table, places) = ExactNameTable::build(document(), vec![corner, edge, face(1)]).unwrap();
    assert_eq!(
        [places[0], places[1], places[2]].map(|place| table.depths[place]),
        [Some(2), Some(1), Some(0)]
    );
}
