// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 1 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("recent parts and an assembly modified today are available")]
fn given_date_filter_native_rows_modified_today(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_date_filter_native_rows_modified_today",
        true,
    );
}

#[when("the user opens Filter and chooses Today under Date Modified")]
fn when_date_filter_filter_today(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_date_filter_filter_today");
}

#[when("I open Filter and choose Today under Date Modified")]
fn when_date_filter_filter_today_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_date_filter_filter_today_2");
}

#[then("the recent list includes the parts and assembly modified today")]
fn then_date_filter_today_list(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_today_list");
}

#[then("the list displays the parts and assembly modified today")]
fn then_date_filter_today_list_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_today_list_2");
}

#[when("the user selects Part under File Types")]
fn when_date_filter_select_part_type(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_date_filter_select_part_type");
}

#[when("I select Part under File Types")]
fn when_date_filter_select_part_type_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_date_filter_select_part_type_2");
}

#[then("the filter control indicates two active filters")]
fn then_date_filter_two_filters(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_two_filters");
}

#[then("the list displays the parts modified today")]
fn then_date_filter_parts_today(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_parts_today");
}

#[then("the assembly is not displayed")]
fn then_date_filter_assembly_hidden(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_assembly_hidden");
}

#[when("the user also selects Assembly")]
fn when_date_filter_also_assembly(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_date_filter_also_assembly");
}

#[when("I also select Assembly")]
fn when_date_filter_also_assembly_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_date_filter_also_assembly_2");
}

#[then("the filter control indicates three active filters")]
fn then_date_filter_three_filters(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_three_filters");
}

#[then("All is selected for Date Modified")]
fn then_date_filter_all_selected(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_all_selected");
}

#[then("All is selected under Date Modified")]
fn then_date_filter_all_selected_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_all_selected_2");
}

#[then("the file-type checkboxes are clear")]
fn then_date_filter_types_clear(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_date_filter_types_clear");
}

#[given(
    "the user searches for \"Part26\", clears the field and activates Search to restore the broader list"
)]
fn given_history_and_checks_search_and_restore(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_history_and_checks_search_and_restore",
        true,
    );
}

#[given(regex = r#"^the recent search history contains "Part26"$"#)]
fn given_history_and_checks_history_contains(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_history_and_checks_history_contains",
        true,
    );
}

#[given("the search field is empty and the broader recent list is displayed")]
fn given_history_and_checks_empty_field_broad(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_history_and_checks_empty_field_broad",
        true,
    );
}

#[when("the user focuses Search recent")]
fn when_history_and_checks_focus_search(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_focus_search");
}

#[when("I focus Search recent")]
fn when_history_and_checks_focus_search_2(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_history_and_checks_focus_search_2",
    );
}

#[when("the user chooses \"Part26\" from Search History")]
fn when_history_and_checks_choose_term(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_choose_term");
}

#[when(regex = r#"^I choose "Part26" from Search History$"#)]
fn when_history_and_checks_choose_term_2(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_history_and_checks_choose_term_2",
    );
}

#[then(regex = r#"^the search field contains "Part26"$"#)]
fn then_history_and_checks_field_contains(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_history_and_checks_field_contains",
    );
}

#[then(regex = r#"^the search field still contains "Part26"$"#)]
fn then_history_and_checks_field_contains_2(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_history_and_checks_field_contains_2",
    );
}

#[when("the user checks the list header checkbox")]
fn when_history_and_checks_header_box(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_header_box");
}

#[when("I check the list header checkbox")]
fn when_history_and_checks_header_box_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_header_box_2");
}

#[when("the user activates the partially selected header checkbox")]
fn when_history_and_checks_header_box_3(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_header_box_3");
}

#[when("I activate the partially selected header checkbox")]
fn when_history_and_checks_header_box_4(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_header_box_4");
}

#[when("the user clears the header checkbox")]
fn when_history_and_checks_header_box_5(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_header_box_5");
}

#[when("I clear the header checkbox")]
fn when_history_and_checks_header_box_6(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_header_box_6");
}

#[then("all visible recent-document rows are checked and highlighted")]
fn then_history_and_checks_all_checked(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_history_and_checks_all_checked");
}

#[then("all visible recent-document rows are checked again")]
fn then_history_and_checks_all_checked_2(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_history_and_checks_all_checked_2",
    );
}

#[when("the user clears one visible row's checkbox")]
fn when_history_and_checks_clear_one(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_clear_one");
}

#[when("I clear one visible row's checkbox")]
fn when_history_and_checks_clear_one_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_history_and_checks_clear_one_2");
}

#[then("that row is unchecked while the other visible rows remain checked")]
fn then_history_and_checks_others_checked(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_history_and_checks_others_checked",
    );
}
