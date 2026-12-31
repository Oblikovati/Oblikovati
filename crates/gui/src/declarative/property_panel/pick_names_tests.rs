// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_long_list_of_names_is_cut_at_the_room() {
    let fits = |text: &str| text.len() <= 10;
    assert_eq!(shortened("Loop1", fits), "Loop1");
    assert_eq!(shortened("Loop1, Loop2, Loop3", fits), "Loop1,...");
    assert_eq!(shortened("Loop1", |_| false), "...");
}
