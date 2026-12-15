// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 7 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("hovering reveals the tab close control without shifting adjacent tab positions")]
fn then_saved_preview_quality_shared_close_control(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_saved_preview_quality_shared_close_control",
    );
}

#[given("the user opens View Switch, chooses More Windows and highlights PartTwo in Select Window")]
fn given_saved_previews_choose_more_and_highlight_part_two(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_previews_choose_more_and_highlight_part_two",
        true,
    );
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/planar-sketch-empty-xy.opd` are open"
)]
fn given_saved_previews_saved_part_one_and_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_previews_saved_part_one_and_sketch",
        true,
    );
}

#[given("the user edits Sketch1 in the second part and activates the first part")]
fn given_saved_previews_edit_second_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_previews_edit_second_sketch",
        true,
    );
}

#[given("the second part's empty Sketch1 is visible and the first part is active")]
fn given_saved_previews_show_second_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_previews_show_second_sketch",
        true,
    );
}

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open with Sketch1 being edited")]
fn given_saved_previews_edit_saved_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_previews_edit_saved_profile",
        true,
    );
}

#[given("the second part has been saved to a file")]
fn given_saved_previews_second_saved(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_previews_second_saved",
        true,
    );
}

#[given("Home and the part window are adjacent in the tab strip")]
fn given_saved_previews_home_and_part_adjacent(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_previews_home_and_part_adjacent",
        true,
    );
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` and `fixtures/cad/revolve/revolve-profile.opd` are open in that order"
)]
fn given_saved_sketch_parts_open_saved_sketch_parts(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_sketch_parts_open_saved_sketch_parts",
        true,
    );
}

#[given("the second part's sketch is visible")]
fn given_saved_sketch_parts_second_sketch_is_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_sketch_parts_second_sketch_is_visible",
        true,
    );
}

#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open and active")]
fn given_saved_tabs_part_one_open(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_saved_tabs_part_one_open", true);
}

#[given("`fixtures/cad/quick-access-toolbar/PartOne.opd` is open")]
fn given_saved_tabs_part_one_open_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_tabs_part_one_open_2",
        true,
    );
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/quick-access-toolbar/PartTwo.opd` are open"
)]
fn given_saved_tabs_saved_tabs_open(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_tabs_saved_tabs_open",
        true,
    );
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/quick-access-toolbar/PartTwo.opd` are open in that order"
)]
fn given_saved_tabs_saved_tabs_open_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_tabs_saved_tabs_open_2",
        true,
    );
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/quick-access-toolbar/PartTwo.opd` are open as adjacent tabs in that order"
)]
fn given_saved_tabs_saved_tabs_open_3(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_tabs_saved_tabs_open_3",
        true,
    );
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd` and `fixtures/cad/quick-access-toolbar/PartTwo.opd` are open as neighboring tabs in that order"
)]
fn given_saved_tabs_saved_tabs_open_4(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_tabs_saved_tabs_open_4",
        true,
    );
}

#[given("PartOne is active")]
fn given_saved_tabs_part_one_is_active(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_saved_tabs_part_one_is_active",
        true,
    );
}

#[when("I choose New in the View tab's Windows group")]
fn when_second_windows_choose_new(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_second_windows_choose_new");
}

#[when("the user chooses New in the View tab's Windows group")]
fn when_second_windows_choose_new_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_second_windows_choose_new_2");
}

#[given("the user creates a second window for the profile part through View New")]
fn given_second_windows_create_second_saved_window(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_create_second_saved_window",
        true,
    );
}

#[given("the user creates a second window for the part through View New")]
fn given_second_windows_create_second_saved_window_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_create_second_saved_window_2",
        true,
    );
}

#[then("a second window for the same part becomes active")]
fn then_second_windows_second_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_second_windows_second_active");
}

#[then("the new window has a numbered document tab")]
fn then_second_windows_numbered_tab(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_second_windows_numbered_tab");
}

#[then("the part's model browser is displayed")]
fn then_second_windows_browser_shown(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_second_windows_browser_shown");
}

#[then("the original part window is listed with a different window number")]
fn then_second_windows_original_listed(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_original_listed",
    );
}

#[when("I select the original part window")]
fn when_second_windows_select_original(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_select_original",
    );
}

#[when("the user selects the original part window")]
fn when_second_windows_select_original_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_second_windows_select_original_2",
    );
}

#[then("the original sketch viewport is displayed")]
fn then_second_windows_original_sketch(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_original_sketch",
    );
}

#[then("the original numbered document tab is active")]
fn then_second_windows_original_tab_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_original_tab_active",
    );
}

#[then("the second window remains open")]
fn then_second_windows_second_open(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_second_windows_second_open");
}

#[given(
    "`fixtures/cad/quick-access-toolbar/PartOne.opd`, `fixtures/cad/quick-access-toolbar/PartTwo.opd` and `fixtures/cad/revolve/revolve-profile.opd` are open"
)]
fn given_second_windows_open_saved_window_parts(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_open_saved_window_parts",
        true,
    );
}

#[given("Home and several document windows are open in the MCAD Software")]
fn given_second_windows_home_and_windows(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_home_and_windows",
        true,
    );
}

#[given("Home is the first tab and a part's second window is the last tab")]
fn given_second_windows_order_of_tabs(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_order_of_tabs",
        true,
    );
}

#[given("Home is active")]
fn given_second_windows_home_is_active(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_home_is_active",
        true,
    );
}

#[then("the part's second window becomes active")]
fn then_second_windows_second_window_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_second_windows_second_window_active",
    );
}

#[given("two numbered windows of the same part are open in the MCAD Software")]
fn given_second_windows_given_two_windows(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_second_windows_given_two_windows",
        true,
    );
}
