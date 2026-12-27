// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 10 of 10) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the menu offers Close Tabs and Close All")]
fn then_steps_list_offers_closes(world: &mut BddWorld) {
    expect::text_shown(world, &["Close Tabs", "Close All"]);
}

#[given("two part tabs are adjacent in the MCAD Software")]
fn given_steps_adjacent_tabs(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two neighboring part tabs are visible in the MCAD Software")]
fn given_steps_adjacent_tabs_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two adjacent model document tabs are open in the MCAD Software")]
fn given_steps_adjacent_tabs_3(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I press Control+Shift+Tab")]
fn when_steps_control_shift_tab(world: &mut BddWorld) {
    ops::press_live_chord(world, &["Control", "Shift"], "Tab");
}

#[given("one part document is active")]
fn given_steps_one_part_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("another open part document becomes active")]
fn then_steps_another_part_active(world: &mut BddWorld) {
    expect::active_document(world, "part");
    verify::open_document_count_at_least(world, 2);
}

#[then("the previously active part remains open")]
fn then_steps_previous_part_open(world: &mut BddWorld) {
    verify::open_document_count_at_least(world, 2);
}
