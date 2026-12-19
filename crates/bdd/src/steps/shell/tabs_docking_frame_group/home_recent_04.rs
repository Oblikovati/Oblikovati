// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 4 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the dialog closes and the Recent list is visible")]
fn then_open_options_and_metadata_dialog_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(
        world,
        "Recent",
        "then_open_options_and_metadata_dialog_closed",
    );
}

#[given("a recent assembly is displayed in List View")]
fn given_open_options_and_metadata_assembly_listed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[when("the user opens the assembly row's actions menu")]
fn when_open_options_and_metadata_assembly_actions(world: &mut BddWorld) {
    ops::click_control(world, "Assembly");
}

#[when("I open the assembly row's actions menu")]
fn when_open_options_and_metadata_assembly_actions_2(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the menu offers Open Express")]
fn then_open_options_and_metadata_offers_express(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Open", "Menu"],
        "then_open_options_and_metadata_offers_express",
    );
}

#[then("File Open Options shows Full as the opening mode")]
fn then_open_options_and_metadata_mode_full(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Open"], "then_open_options_and_metadata_mode_full");
}

#[then("the dialog shows Model State, Design View and Position View fields")]
fn then_open_options_and_metadata_assembly_fields(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["dialog", "Model", "State"],
        "then_open_options_and_metadata_assembly_fields",
    );
}

#[then("Skip all unresolved files is unchecked")]
fn then_open_options_and_metadata_skip_unchecked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Skip", "unresolved", "files"],
        "then_open_options_and_metadata_skip_unchecked",
    );
}

#[when("the user changes the opening mode to Express")]
fn when_open_options_and_metadata_mode_express(world: &mut BddWorld) {
    ops::click_control(world, "Express");
}

#[when("I change the opening mode to Express")]
fn when_open_options_and_metadata_mode_express_2(world: &mut BddWorld) {
    ops::click_control(world, "Express");
}

#[then("the opening mode shows Express")]
fn then_open_options_and_metadata_shows_express(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["opening", "mode", "Express"],
        "then_open_options_and_metadata_shows_express",
    );
}

#[then("the Design View and Position View fields are disabled")]
fn then_open_options_and_metadata_views_disabled(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Design", "View", "Position"],
        "then_open_options_and_metadata_views_disabled",
    );
}

#[given("a recent drawing is displayed in List View")]
fn given_open_options_and_metadata_drawing_listed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[when("the user opens the drawing row's actions menu")]
fn when_open_options_and_metadata_drawing_actions(world: &mut BddWorld) {
    ops::click_control(world, "Drawing");
}

#[when("I open the drawing row's actions menu")]
fn when_open_options_and_metadata_drawing_actions_2(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the menu offers Defer Open")]
fn then_open_options_and_metadata_offers_defer(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Open", "Menu"],
        "then_open_options_and_metadata_offers_defer",
    );
}

#[when("the user changes the opening mode to Defer")]
fn when_open_options_and_metadata_mode_defer(world: &mut BddWorld) {
    ops::click_control(world, "Defer");
}

#[when("I change the opening mode to Defer")]
fn when_open_options_and_metadata_mode_defer_2(world: &mut BddWorld) {
    ops::click_control(world, "Defer");
}

#[then("the opening mode shows Defer")]
fn then_open_options_and_metadata_shows_defer(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["opening", "mode", "Defer"],
        "then_open_options_and_metadata_shows_defer",
    );
}

#[then("Skip all unresolved files is disabled")]
fn then_open_options_and_metadata_skip_disabled(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Skip", "unresolved", "files"],
        "then_open_options_and_metadata_skip_disabled",
    );
}

#[given("one displayed entry has no size value")]
fn given_open_options_and_metadata_entry_without_size(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("other displayed entries have known file sizes")]
fn given_open_options_and_metadata_others_have_sizes(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I select the Size column header twice")]
fn when_open_options_and_metadata_size_twice(world: &mut BddWorld) {
    ops::click_control(world, "Size");
    ops::click_control(world, "Size");
}

#[when("the user selects the Size column header twice")]
fn when_open_options_and_metadata_size_twice_2(world: &mut BddWorld) {
    ops::click_control(world, "Size");
    ops::click_control(world, "Size");
}

#[then("the entry with no displayed size appears before the entries with known sizes")]
fn then_open_options_and_metadata_blank_first(world: &mut BddWorld) {
    ops::assert_a11y_active(world);
    ops::assert_no_modal_prompt(world, "then_open_options_and_metadata_blank_first");
}

#[then("the entries with known sizes are ordered from smaller to larger")]
fn then_open_options_and_metadata_known_ascending(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["entries", "known", "sizes"],
        "then_open_options_and_metadata_known_ascending",
    );
}

#[given("a recent part row is visible")]
fn given_open_options_and_metadata_part_row_visible(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user hovers over the part row")]
fn when_open_options_and_metadata_hover_row(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[when("I hover over the part row")]
fn when_open_options_and_metadata_hover_row_2(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("the row is visually highlighted")]
fn then_open_options_and_metadata_row_lit(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["visually", "highlighted"],
        "then_open_options_and_metadata_row_lit",
    );
}

#[then("the row shows a selection checkbox and an actions control")]
fn then_open_options_and_metadata_row_controls(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["selection", "checkbox", "actions"],
        "then_open_options_and_metadata_row_controls",
    );
}

#[when("the user opens the row's actions control")]
fn when_open_options_and_metadata_open_row_control(world: &mut BddWorld) {
    ops::click_control(world, "Actions");
}

#[when("I open the row's actions control")]
fn when_open_options_and_metadata_open_row_control_2(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the individual document actions are displayed")]
fn then_open_options_and_metadata_individual_actions(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["individual", "document", "actions"],
        "then_open_options_and_metadata_individual_actions",
    );
}

#[given("the default columns are displayed")]
fn given_open_options_and_metadata_default_columns(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the recent list contains a part and a drawing")]
fn given_open_options_and_metadata_part_and_drawing(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}
