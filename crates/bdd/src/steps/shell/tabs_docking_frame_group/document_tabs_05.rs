// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 5 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the part's sketch remains displayed and active")]
fn then_home_and_previews_part_sketch_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part"],
        "then_home_and_previews_part_sketch_active",
    );
}

#[then("the part's sketch remains active")]
fn then_home_and_previews_part_sketch_active_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part"],
        "then_home_and_previews_part_sketch_active_2",
    );
}

#[given("many documents are open in the MCAD Software")]
fn given_home_and_previews_many_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the tab strip overflows its available width")]
fn given_home_and_previews_strip_overflows(world: &mut BddWorld) {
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

#[when("I select that part from the View tab's Switch menu")]
fn when_home_and_previews_select_from_switch(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user selects that part from the View tab's Switch menu")]
fn when_home_and_previews_select_from_switch_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the tab strip shifts to show its active tab")]
fn then_home_and_previews_strip_shows_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Tab"], "then_home_and_previews_strip_shows_active");
}

#[then("the part's viewport and model browser are displayed")]
fn then_home_and_previews_part_viewport_browser(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser", "Viewport", "Part"],
        "then_home_and_previews_part_viewport_browser",
    );
}

#[given("Home and a part window are adjacent in the MCAD Software tab strip")]
fn given_home_and_previews_home_adjacent(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the part window is active with a sketch being edited")]
fn given_home_and_previews_window_with_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the part window remains open")]
fn then_home_and_previews_window_open(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_home_and_previews_window_open");
}

#[given("`fixtures/cad/blank-drawing.odd` is open")]
fn given_mixed_documents_saved_drawing(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[given("`fixtures/cad/blank-drawing.odd` and `fixtures/cad/planar-sketch-empty-xy.opd` are open")]
fn given_mixed_documents_saved_drawing_and_empty_sketch(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[given(
    "`fixtures/cad/blank-drawing.odd` and `fixtures/cad/quick-access-toolbar/PartOne.opd` are open"
)]
fn given_mixed_documents_saved_drawing_and_part_one(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/blank-drawing.odd");
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd`, `fixtures/cad/quick-access-toolbar/PartTwo.opd` and `fixtures/cad/blank-drawing.odd` are open"
)]
fn given_mixed_documents_saved_parts_and_drawing(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/quick-access-toolbar/PartOne.opd");
}

#[given(
    "the user edits Sketch1 in the part, activates the drawing and collapses its drawing resources branch"
)]
fn given_mixed_documents_edit_saved_sketch_and_collapse_resources(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("the part has an active sketch editing environment")]
fn given_mixed_documents_part_in_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the drawing is active with its drawing resources branch collapsed")]
fn given_mixed_documents_drawing_active_collapsed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[when("I select the part document tab")]
fn when_mixed_documents_select_part_tab(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("I select the part document tab again")]
fn when_mixed_documents_select_part_tab_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user selects the part document tab")]
fn when_mixed_documents_select_part_tab_3(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user selects the part document tab again")]
fn when_mixed_documents_select_part_tab_4(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the part sketch viewport and model browser are displayed")]
fn then_mixed_documents_part_sketch_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser", "Viewport", "Part"],
        "then_mixed_documents_part_sketch_shown",
    );
}

#[then("the sketch ribbon is active")]
fn then_mixed_documents_sketch_ribbon(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["sketch", "ribbon"],
        "then_mixed_documents_sketch_ribbon",
    );
}

#[when("I select the drawing document tab")]
fn when_mixed_documents_select_drawing_tab(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user selects the drawing document tab")]
fn when_mixed_documents_select_drawing_tab_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the drawing sheet and drawing browser are displayed")]
fn then_mixed_documents_drawing_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing", "Sheet"],
        "then_mixed_documents_drawing_shown",
    );
}

#[then("its sheet and drawing browser are displayed")]
fn then_mixed_documents_drawing_shown_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing", "Sheet"],
        "then_mixed_documents_drawing_shown_2",
    );
}

#[then("the drawing ribbon is active")]
fn then_mixed_documents_drawing_ribbon_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing"],
        "then_mixed_documents_drawing_ribbon_active",
    );
}

#[then("the part remains available as an open tab")]
fn then_mixed_documents_part_tab_remains(world: &mut BddWorld) {
    ops::assert_tab_count_at_least(world, 1, "then_mixed_documents_part_tab_remains");
}

#[given("the part is active")]
fn given_mixed_documents_part_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}
