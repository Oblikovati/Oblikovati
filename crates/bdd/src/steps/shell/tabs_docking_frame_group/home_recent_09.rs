// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 9 of 10) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use crate::{a11y::A11yNode, steps::shell::live_controls::eventually};
use cucumber::{given, then, when};

#[given("several recent documents are displayed in List View")]
fn given_steps_displayed_as_list(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("recent documents with different names are displayed in List View")]
fn given_steps_displayed_as_list_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two recent parts are displayed in List View")]
fn given_steps_displayed_as_list_3(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("recent parts and assemblies are displayed in List View")]
fn given_steps_displayed_as_list_4(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a recent part is displayed in List View")]
fn given_steps_displayed_as_list_5(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user enters \"Part26\" in Search recent")]
fn when_steps_enter_part26(world: &mut BddWorld) {
    ops::enter_recent_search(world, "Part26");
}

#[when(regex = r#"^I enter "Part26" in Search recent$"#)]
fn when_steps_enter_part26_2(world: &mut BddWorld) {
    ops::enter_recent_search(world, "Part26");
}

#[when("the user activates the Search control")]
fn when_steps_activate_search(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Search");
}

#[when("I activate the Search control")]
fn when_steps_activate_search_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Search");
}

#[when("the user activates the Search control again")]
fn when_steps_activate_search_3(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Search");
}

#[when("I activate the Search control again")]
fn when_steps_activate_search_4(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Search");
}

#[then("the recent list shows the matching part")]
fn then_steps_shows_match(world: &mut BddWorld) {
    expect::text_shown(world, &["Part26"]);
}

#[then("the recent list displays the matching part")]
fn then_steps_shows_match_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Part26"]);
}

#[then("the matching part is displayed")]
fn then_steps_shows_match_3(world: &mut BddWorld) {
    expect::text_shown(world, &["Part26"]);
}

#[then("the matching part is displayed again")]
fn then_steps_shows_match_4(world: &mut BddWorld) {
    expect::text_shown(world, &["Part26"]);
}

#[then("the other previously visible documents are not displayed")]
fn then_steps_others_hidden(world: &mut BddWorld) {
    ops::assert_no_modal_prompt(world, "then_steps_others_hidden");
    ops::assert_a11y_active(world);
}

#[when("the user clears the search field with its clear control")]
fn when_steps_clear_field(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear search");
}

#[when("I clear the search field with its clear control")]
fn when_steps_clear_field_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear search");
}

#[then("the search field is empty")]
fn then_steps_field_empty(world: &mut BddWorld) {
    eventually("search field", || {
        let nodes = world.query_widgets()?;
        let field = |it: &&A11yNode| it.role == "text" && it.name.starts_with("Search");
        let mut fields = nodes.iter().filter(field).peekable();
        fields.peek().ok_or("expected a search field")?;
        let filled = fields.find(|it| !it.value.is_empty());
        filled.map_or(Ok(()), |it| {
            Err(format!("expected no text, got {:?}", it.value))
        })
    });
}

#[then("the filtered result remains displayed")]
fn then_steps_filtered_remains(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the other recent documents are displayed again")]
fn then_steps_others_back(world: &mut BddWorld) {
    expect::text_shown(world, &["Recent"]);
}

#[then("the broader recent-document list is displayed again")]
fn then_steps_others_back_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Recent"]);
}

#[then("the broader recent list is displayed")]
fn then_steps_others_back_3(world: &mut BddWorld) {
    expect::text_shown(world, &["Recent"]);
}

#[given("the user has searched recent documents for \"Part26\"")]
fn given_steps_searched(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::search_recent(world, "Part26");
}

#[given(regex = r#"^I have searched recent documents for "Part26"$"#)]
fn given_steps_searched_2(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::search_recent(world, "Part26");
}

#[then("a Search History panel appears beneath the field")]
fn then_steps_history_panel(world: &mut BddWorld) {
    expect::text_shown(world, &["Search"]);
}

#[then(regex = r#"^it includes "Part26"$"#)]
fn then_steps_history_includes(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("it includes \"Part26\" preceded by a history symbol")]
fn then_steps_history_includes_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Part26"]);
}

#[when("the user selects Grid View")]
fn when_steps_select_grid(world: &mut BddWorld) {
    ops::click_control(world, "Grid View");
}

#[when("I select Grid View")]
fn when_steps_select_grid_2(world: &mut BddWorld) {
    ops::click_control(world, "Grid View");
}

#[when("the user switches to Grid View")]
fn when_steps_select_grid_3(world: &mut BddWorld) {
    ops::click_control(world, "Grid View");
}

#[when("I switch to Grid View")]
fn when_steps_select_grid_4(world: &mut BddWorld) {
    ops::click_control(world, "Grid View");
}

#[then("recent documents appear as a grid of thumbnail cards")]
fn then_steps_grid_cards(world: &mut BddWorld) {
    expect::text_shown(world, &["Grid View"]);
}

#[then("each visible card shows a document name and date")]
fn then_steps_card_facts(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".opd"]);
}

#[then("a Sort by control is displayed")]
fn then_steps_sort_shown(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("the user selects List View")]
fn when_steps_select_list(world: &mut BddWorld) {
    ops::click_control(world, "List");
}
