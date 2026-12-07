// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly Cucumber steps placing live part occurrences and querying assembly state.

use crate::{input::InputChannelProvenance, world::BddWorld};
use cucumber::{then, when};
use oblikovati_api::{json::EmptyObject, types::Matrix, wire::PlaceOccurrenceArgs};

#[when(expr = "I place the last part into the active assembly as {string}")]
fn place_last_part(world: &mut BddWorld, occurrence_name: String) {
    let part_id = world
        .shell
        .last_part_document_id
        .expect("a part document must be created before placing into assembly");
    world
        .record_input(
            format!("assembly.place({part_id},{occurrence_name})"),
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record provenance");
    let identity = Matrix {
        cells: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    };
    world
        .client()
        .expect("wire client")
        .assembly()
        .place(&PlaceOccurrenceArgs {
            document: part_id,
            name: occurrence_name,
            transform: identity,
        })
        .expect("assembly.place should succeed");
}

#[then(expr = "the active assembly lists {int} occurrence named {string}")]
fn assert_assembly_occurrences(world: &mut BddWorld, expected_count: usize, expected_name: String) {
    let res = world
        .client()
        .expect("wire client")
        .assembly()
        .occurrences(&EmptyObject::default())
        .expect("assembly.occurrences should succeed");
    let names: Vec<String> = res
        .occurrences
        .unwrap_or_default()
        .into_iter()
        .map(|occ| occ.name)
        .collect();
    world.assembly.occurrence_names = names.clone();
    assert_eq!(
        names.len(),
        expected_count,
        "expected {expected_count} assembly occurrences, got {names:?}"
    );
    assert!(
        names.iter().any(|n| n == &expected_name),
        "expected occurrence {expected_name:?} in {names:?}"
    );
}
