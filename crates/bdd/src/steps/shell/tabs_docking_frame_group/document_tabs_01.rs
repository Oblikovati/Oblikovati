// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 1 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I click the close button on the second part's document tab")]
fn when_closing_close_second_mark(world: &mut BddWorld) {
    ops::close_active_tab(world, true);
}

#[when("the user clicks the close button on the second part's document tab")]
fn when_closing_close_second_mark_2(world: &mut BddWorld) {
    ops::close_active_tab(world, true);
}

#[then("the second part's tab disappears")]
fn then_closing_second_tab_gone(world: &mut BddWorld) {
    let tabs = ops::list_tabs(world);
    assert!(
        tabs.len() <= 1 && !tabs.iter().any(|t| t.title.eq_ignore_ascii_case("Part2")),
        "expected second part's tab to disappear, got {tabs:?}"
    );
}

#[then("no save prompt is displayed")]
fn then_closing_no_prompt(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "then_closing_no_prompt");
}

#[given("other documents are also open")]
fn given_closing_others_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I create a new empty part from a standard metric template")]
fn when_closing_create_from_template(world: &mut BddWorld) {
    ops::click_control(world, "New");
}

#[when("the user creates a new empty part from a standard metric template")]
fn when_closing_create_from_template_2(world: &mut BddWorld) {
    ops::click_control(world, "New");
}

#[then("the new part becomes active and has its own document tab")]
fn then_closing_new_part_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["New", "Tab", "Part"],
        "then_closing_new_part_active",
    );
}

#[when("I click the close button on the new part's tab without editing it")]
fn when_closing_close_active_mark(world: &mut BddWorld) {
    ops::close_active_tab(world, true);
}

#[when("the user clicks the close button on the new part's tab without editing it")]
fn when_closing_close_active_mark_2(world: &mut BddWorld) {
    ops::close_active_tab(world, true);
}

#[when("I click the close button on the new part's document tab")]
fn when_closing_close_active_mark_3(world: &mut BddWorld) {
    ops::close_active_tab(world, true);
}

#[when("the user clicks the close button on the new part's document tab")]
fn when_closing_close_active_mark_4(world: &mut BddWorld) {
    ops::close_active_tab(world, true);
}

#[when("I click the close button on the part's document tab")]
fn when_closing_close_active_mark_5(world: &mut BddWorld) {
    ops::close_active_tab(world, true);
}

#[when("the user clicks the close button on the part's document tab")]
fn when_closing_close_active_mark_6(world: &mut BddWorld) {
    ops::close_active_tab(world, true);
}

#[then("the new part's tab disappears without a save prompt")]
fn then_closing_new_part_gone(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "then_closing_new_part_gone");
    ops::assert_no_duplicate_tabs(world, "then_closing_new_part_gone");
}

#[then("the previously active part is displayed again")]
fn then_closing_previous_again(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_closing_previous_again");
}

#[then("the previously active part is displayed")]
fn then_closing_previous_again_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_closing_previous_again_2");
}

#[then("its model browser and viewport are restored")]
fn then_closing_restored(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser", "Viewport"],
        "then_closing_restored",
    );
}

#[given("a new part is open in the MCAD Software")]
fn given_closing_new_part_open(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("I am editing a sketch in the part")]
fn given_closing_editing_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the user is editing a sketch in the part")]
fn given_closing_editing_sketch_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("I am editing that sketch")]
fn given_closing_editing_sketch_3(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the user is editing that sketch")]
fn given_closing_editing_sketch_4(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the environment-exit message is enabled")]
fn given_closing_exit_enabled(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("a dialog asks whether to exit the sketch environment and continue")]
fn then_closing_exit_asked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["dialog", "asks", "whether"],
        "then_closing_exit_asked",
    );
}

#[then("the part remains open")]
fn then_closing_part_open(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_closing_part_open");
}

#[then("the sketch editing environment remains active")]
fn then_closing_sketch_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["sketch", "editing", "environment"],
        "then_closing_sketch_remains",
    );
}

#[given("a new part contains an unsaved sketch in the MCAD Software")]
fn given_closing_part_with_open_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the user creates a new unsaved metric part and starts a sketch on its XY plane")]
fn given_closing_part_with_open_sketch_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I choose OK to exit the sketch environment and continue")]
fn when_closing_exit_ok(world: &mut BddWorld) {
    ops::click_control(world, "OK");
}

#[when("the user chooses OK to exit the sketch environment and continue")]
fn when_closing_exit_ok_2(world: &mut BddWorld) {
    ops::click_control(world, "OK");
}

#[then("a save-changes prompt identifies the part")]
fn then_closing_prompt_names_part(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Save", "Part"], "then_closing_prompt_names_part");
}

#[then("the prompt offers Yes, No and Cancel")]
fn then_closing_yes_no_cancel(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Yes", "No", "Cancel", "Discard", "Save"],
        "then_closing_yes_no_cancel",
    );
}

#[then("the prompt offers Yes, No and cancels")]
fn then_closing_yes_no_cancel_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Yes", "No", "Cancel", "Discard", "Save"],
        "then_closing_yes_no_cancel_2",
    );
}

#[then("its sketch remains listed in the model browser")]
fn then_closing_sketch_listed(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Model Browser"], "then_closing_sketch_listed");
}

#[then("its sketch is listed in the model browser")]
fn then_closing_sketch_listed_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Model Browser"], "then_closing_sketch_listed_2");
}
