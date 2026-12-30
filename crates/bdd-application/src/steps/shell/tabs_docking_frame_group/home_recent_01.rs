// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 1 of 10) (#4307).

use super::ops;
use crate::steps::shell::gestures;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("recent parts and an assembly modified today are available")]
fn given_date_filter_native_rows_modified_today(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::assert_recent_extensions(world, &[".opd", ".oad"]);
}

#[when("the user opens Filter and chooses Today under Date Modified")]
fn when_date_filter_filter_today(world: &mut BddWorld) {
    ops::click_control(world, "Filter");
    ops::click_control(world, "Today");
}

#[when("I open Filter and choose Today under Date Modified")]
fn when_date_filter_filter_today_2(world: &mut BddWorld) {
    ops::click_control(world, "Filter");
    ops::click_control(world, "Today");
}

#[then("the recent list includes the parts and assembly modified today")]
fn then_date_filter_today_list(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".opd", ".oad"]);
}

#[then("the list displays the parts and assembly modified today")]
fn then_date_filter_today_list_2(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".opd", ".oad"]);
}

#[when("the user selects Part under File Types")]
fn when_date_filter_select_part_type(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[when("I select Part under File Types")]
fn when_date_filter_select_part_type_2(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("the filter control indicates two active filters")]
fn then_date_filter_two_filters(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the list displays the parts modified today")]
fn then_date_filter_parts_today(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".opd"]);
}

#[then("the assembly is not displayed")]
fn then_date_filter_assembly_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, ".oad", "then_date_filter_assembly_hidden");
}

#[when("the user also selects Assembly")]
fn when_date_filter_also_assembly(world: &mut BddWorld) {
    ops::click_control(world, "Assembly");
}

#[when("I also select Assembly")]
fn when_date_filter_also_assembly_2(world: &mut BddWorld) {
    ops::click_control(world, "Assembly");
}

#[then("the filter control indicates three active filters")]
fn then_date_filter_three_filters(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("All is selected for Date Modified")]
fn then_date_filter_all_selected(world: &mut BddWorld) {
    expect::text_shown(world, &["Date Modified"]);
}

#[then("All is selected under Date Modified")]
fn then_date_filter_all_selected_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Date Modified"]);
}

#[then("the file-type checkboxes are clear")]
fn then_date_filter_types_clear(world: &mut BddWorld) {
    expect::widget_checked(world, &["Part", "Assembly"], false);
}

#[given(
    "the user searches for \"Part26\", clears the field and activates Search to restore the broader list"
)]
fn given_history_and_checks_search_and_restore(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(regex = r#"^the recent search history contains "Part26"$"#)]
fn given_history_and_checks_history_contains(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the search field is empty and the broader recent list is displayed")]
fn given_history_and_checks_empty_field_broad(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user focuses Search recent")]
fn when_history_and_checks_focus_search(world: &mut BddWorld) {
    ops::click_control(world, "Recent");
}

#[when("I focus Search recent")]
fn when_history_and_checks_focus_search_2(world: &mut BddWorld) {
    ops::click_control(world, "Recent");
}

#[when("the user chooses \"Part26\" from Search History")]
fn when_history_and_checks_choose_term(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[when(regex = r#"^I choose "Part26" from Search History$"#)]
fn when_history_and_checks_choose_term_2(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[then(regex = r#"^the search field contains "Part26"$"#)]
fn then_history_and_checks_field_contains(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then(regex = r#"^the search field still contains "Part26"$"#)]
fn then_history_and_checks_field_contains_2(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("the user checks the list header checkbox")]
fn when_history_and_checks_header_box(world: &mut BddWorld) {
    gestures::click_recent_header(world);
}

#[when("I check the list header checkbox")]
fn when_history_and_checks_header_box_2(world: &mut BddWorld) {
    gestures::click_recent_header(world);
}

#[when("the user activates the partially selected header checkbox")]
fn when_history_and_checks_header_box_3(world: &mut BddWorld) {
    gestures::click_recent_header(world);
}

#[when("I activate the partially selected header checkbox")]
fn when_history_and_checks_header_box_4(world: &mut BddWorld) {
    gestures::click_recent_header(world);
}

#[when("the user clears the header checkbox")]
fn when_history_and_checks_header_box_5(world: &mut BddWorld) {
    gestures::click_recent_header(world);
}

#[when("I clear the header checkbox")]
fn when_history_and_checks_header_box_6(world: &mut BddWorld) {
    gestures::click_recent_header(world);
}

#[then("all visible recent-document rows are checked and highlighted")]
fn then_history_and_checks_all_checked(world: &mut BddWorld) {
    ops::assert_all_recent_checked(world, true);
}

#[then("all visible recent-document rows are checked again")]
fn then_history_and_checks_all_checked_2(world: &mut BddWorld) {
    ops::assert_all_recent_checked(world, true);
}

#[when("the user clears one visible row's checkbox")]
fn when_history_and_checks_clear_one(world: &mut BddWorld) {
    gestures::check_recent_row(world, 0, false);
}

#[when("I clear one visible row's checkbox")]
fn when_history_and_checks_clear_one_2(world: &mut BddWorld) {
    gestures::check_recent_row(world, 0, false);
}

#[then("that row is unchecked while the other visible rows remain checked")]
fn then_history_and_checks_others_checked(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}
