// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 6 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I open the document list at the end of the tab strip")]
fn when_mixed_documents_open_document_list(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_mixed_documents_open_document_list",
    );
}

#[when("the user opens the document list at the end of the tab strip")]
fn when_mixed_documents_open_document_list_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_mixed_documents_open_document_list_2",
    );
}

#[then("the list contains the open part and drawing")]
fn then_mixed_documents_list_contains(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_mixed_documents_list_contains");
}

#[then("the active part is marked in the list")]
fn then_mixed_documents_active_marked(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_mixed_documents_active_marked");
}

#[when("I select the drawing from the list")]
fn when_mixed_documents_select_drawing_row(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_mixed_documents_select_drawing_row",
    );
}

#[when("the user selects the drawing from the list")]
fn when_mixed_documents_select_drawing_row_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_mixed_documents_select_drawing_row_2",
    );
}

#[then("the drawing becomes active")]
fn then_mixed_documents_drawing_is_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_mixed_documents_drawing_is_active",
    );
}

#[when(
    "the user narrows the main application window so the tab strip cannot fit all tab labels at full width"
)]
fn when_narrow_resize_narrow_populated_strip(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_narrow_resize_narrow_populated_strip",
    );
}

#[then("the active document tab remains visible in the tab strip using middle truncation")]
fn then_narrow_resize_active_tab_is_shortened(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_narrow_resize_active_tab_is_shortened",
    );
}

#[then("tab overflow navigation controls remain reachable alongside the Documents button")]
fn then_narrow_resize_overflow_controls_are_reachable(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_narrow_resize_overflow_controls_are_reachable",
    );
}

#[given("a drawing and several other documents are open in the MCAD Software")]
fn given_reordering_parts_and_drawing(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_reordering_parts_and_drawing",
        true,
    );
}

#[given("a drawing and several parts are open in the MCAD Software")]
fn given_reordering_parts_and_drawing_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_reordering_parts_and_drawing_2",
        true,
    );
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd`, `fixtures/cad/quick-access-toolbar/PartTwo.opd`, `fixtures/cad/revolve/revolve-profile.opd` and `fixtures/cad/blank-drawing.odd` are open in that order"
)]
fn given_reordering_saved_parts_then_drawing(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_reordering_saved_parts_then_drawing",
        true,
    );
}

#[given("the drawing is active and its tab is visible")]
fn given_reordering_drawing_tab_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_reordering_drawing_tab_visible",
        true,
    );
}

#[given("the drawing is active")]
fn given_reordering_drawing_tab_visible_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_reordering_drawing_tab_visible_2",
        true,
    );
}

#[when("I drag the drawing tab left across several neighboring tabs")]
fn when_reordering_drag_drawing_tab_left(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_reordering_drag_drawing_tab_left",
    );
}

#[when("the user drags the drawing tab left across several neighboring tabs")]
fn when_reordering_drag_drawing_tab_left_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_reordering_drag_drawing_tab_left_2",
    );
}

#[then("the drawing tab appears at its new position among the document tabs")]
fn then_reordering_drawing_tab_moved(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_reordering_drawing_tab_moved");
}

#[then("its sheet and browser remain displayed")]
fn then_reordering_sheet_and_browser(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_reordering_sheet_and_browser");
}

#[when("I drag the drawing tab back to its earlier position")]
fn when_reordering_drag_drawing_tab_back(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_reordering_drag_drawing_tab_back",
    );
}

#[when("the user drags the drawing tab back to its earlier position")]
fn when_reordering_drag_drawing_tab_back_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_reordering_drag_drawing_tab_back_2",
    );
}

#[then("the drawing tab returns to its earlier position")]
fn then_reordering_drawing_tab_back(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_reordering_drawing_tab_back");
}

#[given("an inactive part tab is visible")]
fn given_reordering_inactive_part_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_reordering_inactive_part_visible",
        true,
    );
}

#[when("I drag the inactive part tab left across several neighboring tabs")]
fn when_reordering_drag_part_tab_left(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_reordering_drag_part_tab_left");
}

#[when("the user drags the inactive part tab left across several neighboring tabs")]
fn when_reordering_drag_part_tab_left_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_reordering_drag_part_tab_left_2",
    );
}

#[then("the part tab appears at its new position among the document tabs")]
fn then_reordering_part_tab_moved(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_reordering_part_tab_moved");
}

#[then("the part viewport and model browser are displayed")]
fn then_reordering_dragged_part_shown(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_reordering_dragged_part_shown");
}

#[then("the drawing remains open")]
fn then_reordering_drawing_open(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_reordering_drawing_open");
}

#[given(
    "the user opens `Window01.opd` through `Window12.opd` from `fixtures/cad/document-tabs-native/overflow` in order"
)]
fn given_saved_overflow_open_saved_overflow_parts(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_overflow_open_saved_overflow_parts",
        true,
    );
}

#[given(
    "`fixtures/cad/document-creation-native-candidate/Metric/Standard Presentation.ord` is open"
)]
fn given_saved_overflow_open_saved_presentation(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_overflow_open_saved_presentation",
        true,
    );
}

#[given(
    "the tab for `fixtures/cad/document-tabs-native/overflow/Window01.opd` is outside the visible portion of the strip"
)]
fn given_saved_overflow_first_saved_part_is_hidden(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_overflow_first_saved_part_is_hidden",
        true,
    );
}

#[given("a presentation is active while earlier tabs are out of view")]
fn given_saved_overflow_presentation_active(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_overflow_presentation_active",
        true,
    );
}

#[given("a saved part document on a mapped or network path is open in the MCAD Software")]
fn given_saved_preview_quality_open_shared_part(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_preview_quality_open_shared_part",
        true,
    );
}

#[when("the user hovers over that document's tab")]
fn when_saved_preview_quality_hover_shared_tab(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_saved_preview_quality_hover_shared_tab",
    );
}

#[then("a smooth high-DPI thumbnail preview appears above the tab")]
fn then_saved_preview_quality_shared_thumbnail(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_saved_preview_quality_shared_thumbnail",
    );
}

#[then(r#"the preview path displays a normalized user-facing path without raw OS prefixes such as "\\?\\" or "\\?\\UNC\\""#)]
fn then_saved_preview_quality_shared_caption(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_saved_preview_quality_shared_caption",
    );
}
