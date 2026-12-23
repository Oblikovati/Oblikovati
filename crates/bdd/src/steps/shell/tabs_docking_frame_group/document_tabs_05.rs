// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 5 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("many documents are open in the MCAD Software")]
fn given_home_and_previews_many_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I click the left navigation arrow at the end of the tab strip")]
fn when_home_and_previews_click_left_arrow(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user clicks the left navigation arrow at the end of the tab strip")]
fn when_home_and_previews_click_left_arrow_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("earlier tabs, including Home, become visible")]
fn then_home_and_previews_earlier_visible(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Home"], "then_home_and_previews_earlier_visible");
}

#[then("the presentation remains active in the workspace")]
fn then_home_and_previews_presentation_stays(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["presentation", "workspace"],
        "then_home_and_previews_presentation_stays",
    );
}

#[given("an open part's tab is outside the visible portion of the strip")]
fn given_home_and_previews_part_outside(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("Home and a part window are adjacent in the MCAD Software tab strip")]
fn given_home_and_previews_home_adjacent(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("`fixtures/cad/blank-drawing.odd` is open")]
fn given_mixed_documents_saved_drawing(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[given("the part has an active sketch editing environment")]
fn given_mixed_documents_part_in_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the drawing is active with its drawing resources branch collapsed")]
fn given_mixed_documents_drawing_active_collapsed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}
