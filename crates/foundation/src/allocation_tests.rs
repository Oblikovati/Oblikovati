// SPDX-License-Identifier: GPL-2.0-only
//! Reservations of recipe numbers and their refusals.
use crate::{RecipeIdAllocator, RecipeIdError};

fn refusal(mark: Option<u64>, live: &[u64]) -> RecipeIdError {
    RecipeIdAllocator::restore(mark, live).unwrap_err()
}

#[test]
fn a_file_without_a_mark_continues_after_its_largest_number() {
    let mut ids = RecipeIdAllocator::restore(None, &[2, 9, 4]).unwrap();
    assert_eq!(ids.allocate(), Ok(10));
    ids.reserve_through(3);
    assert_eq!(ids.high_water(), 10, "a reservation never goes back");
}

#[test]
fn damaged_numbers_are_refused_with_their_value() {
    assert_eq!(refusal(None, &[1, 0]), RecipeIdError::ZeroId);
    let twice = refusal(None, &[5, 5]);
    assert_eq!(twice, RecipeIdError::DuplicateId(5));
    assert!(twice.to_string().contains('5'), "{twice}");
    let beyond = refusal(Some(3), &[4]);
    let expected = RecipeIdError::BeyondHighWater {
        id: 4,
        high_water: 3,
    };
    assert_eq!(beyond, expected);
    assert!(beyond.to_string().contains('4'), "{beyond}");
}

#[test]
fn the_last_number_ends_the_namespace() {
    let mut ids = RecipeIdAllocator::restore(Some(u64::MAX), &[]).unwrap();
    assert_eq!(ids.allocate(), Err(RecipeIdError::Exhausted));
    assert_eq!(ids.high_water(), u64::MAX);
}
