// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn loops(count: usize) -> Vec<String> {
    (1..=count).map(|number| format!("Loop{number}")).collect()
}

#[test]
fn a_long_list_of_names_tells_the_number_of_the_other_ones() {
    let fits = |text: &str| text.len() <= 23;
    assert_eq!(shortened(&loops(1), fits), "Loop1");
    assert_eq!(shortened(&loops(3), fits), "Loop1, Loop2, Loop3");
    assert_eq!(shortened(&loops(7), fits), "Loop1, Loop2 and 5 more");
}

#[test]
fn a_name_without_room_is_cut() {
    assert_eq!(shortened(&loops(1), |text| text.len() <= 4), "L...");
    assert_eq!(shortened(&loops(2), |text| text.len() <= 9), "Loop1...");
    assert_eq!(shortened(&loops(1), |_| false), "...");
}
