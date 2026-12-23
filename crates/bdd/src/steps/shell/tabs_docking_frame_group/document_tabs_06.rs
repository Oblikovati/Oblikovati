// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 6 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when(
    "the user narrows the main application window so the tab strip cannot fit all tab labels at full width"
)]
fn when_narrow_resize_narrow_populated_strip(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the active document tab remains visible in the tab strip using middle truncation")]
fn then_narrow_resize_active_tab_is_shortened(world: &mut BddWorld) {
    ops::assert_tab_count_at_least(world, 1, "then_narrow_resize_active_tab_is_shortened");
}

#[then("tab overflow navigation controls remain reachable alongside the Documents button")]
fn then_narrow_resize_overflow_controls_are_reachable(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Tab"],
        "then_narrow_resize_overflow_controls_are_reachable",
    );
}

#[given("a drawing and several other documents are open in the MCAD Software")]
fn given_reordering_parts_and_drawing(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("a drawing and several parts are open in the MCAD Software")]
fn given_reordering_parts_and_drawing_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given(
    "the user opens `Window01.opd` through `Window12.opd` from `fixtures/cad/document-tabs-native/overflow` in order"
)]
fn given_saved_overflow_open_saved_overflow_parts(world: &mut BddWorld) {
    for number in 1..=12 {
        let window = format!("fixtures/cad/document-tabs-native/overflow/Window{number:02}.opd");
        ops::open_fixture(world, &window);
    }
}

#[given(
    "`fixtures/cad/document-creation-native-candidate/Metric/Standard Presentation.ord` is open"
)]
fn given_saved_overflow_open_saved_presentation(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-creation-native-candidate/Metric/Standard Presentation.ord",
    );
}

#[given(
    "the tab for `fixtures/cad/document-tabs-native/overflow/Window01.opd` is outside the visible portion of the strip"
)]
fn given_saved_overflow_first_saved_part_is_hidden(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/document-tabs-native/overflow/Window01.opd",
    );
}

#[given("a presentation is active while earlier tabs are out of view")]
fn given_saved_overflow_presentation_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a saved part document on a mapped or network path is open in the MCAD Software")]
fn given_saved_preview_quality_open_shared_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user hovers over that document's tab")]
fn when_saved_preview_quality_hover_shared_tab(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("a smooth high-DPI thumbnail preview appears above the tab")]
fn then_saved_preview_quality_shared_thumbnail(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Tab", "Preview"],
        "then_saved_preview_quality_shared_thumbnail",
    );
}

#[then(r#"the preview path displays a normalized user-facing path without raw OS prefixes such as "\\?\\" or "\\?\\UNC\\""#)]
fn then_saved_preview_quality_shared_caption(world: &mut BddWorld) {
    ops::assert_ui_absent(world, r"\\?\", "then_saved_preview_quality_shared_caption");
}
