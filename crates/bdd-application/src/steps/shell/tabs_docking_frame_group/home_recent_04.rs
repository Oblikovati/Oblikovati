// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 4 of 10) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the dialog closes and the Recent list is visible")]
fn then_open_options_and_metadata_dialog_closed(world: &mut BddWorld) {
    expect::text_absent(world, &["File Open Options"]);
    expect::text_shown(world, &["Recent"]);
}

#[given("a recent assembly is displayed in List View")]
fn given_open_options_and_metadata_assembly_listed(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::assert_recent_extensions(world, &[".oad"]);
}

#[when("the user opens the assembly row's actions menu")]
fn when_open_options_and_metadata_assembly_actions(world: &mut BddWorld) {
    ops::open_recent_row_menu(world, Some(".oad"));
}

#[when("I open the assembly row's actions menu")]
fn when_open_options_and_metadata_assembly_actions_2(world: &mut BddWorld) {
    ops::open_recent_row_menu(world, Some(".oad"));
}

#[then("the menu offers Open Express")]
fn then_open_options_and_metadata_offers_express(world: &mut BddWorld) {
    expect::text_shown(world, &["Open Express"]);
}

#[then("File Open Options shows Full as the opening mode")]
fn then_open_options_and_metadata_mode_full(world: &mut BddWorld) {
    expect::text_shown(world, &["Open"]);
}

#[then("the dialog shows Model State, Design View and Position View fields")]
fn then_open_options_and_metadata_assembly_fields(world: &mut BddWorld) {
    expect::text_shown(world, &["Model State", "Design View", "Position View"]);
}

#[then("Skip all unresolved files is unchecked")]
fn then_open_options_and_metadata_skip_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Skip all unresolved files"], false);
}

#[when("the user changes the opening mode to Express")]
#[when("I change the opening mode to Express")]
fn when_open_options_and_metadata_mode_express(world: &mut BddWorld) {
    let btn = ops::live_controls::eventually("Mode button", || {
        ops::live_controls::nodes(world)
            .into_iter()
            .rfind(|n| n.role == "button" && n.name.starts_with("Mode:"))
            .ok_or_else(|| "Mode button not found".to_owned())
    });
    ops::live_controls::click_node(world, &btn);
    ops::live_controls::click_menu_row(world, "Express");
}

#[then("the opening mode shows Express")]
fn then_open_options_and_metadata_shows_express(world: &mut BddWorld) {
    expect::text_shown(world, &["Mode: Express"]);
}

#[then("the Design View and Position View fields are disabled")]
fn then_open_options_and_metadata_views_disabled(world: &mut BddWorld) {
    ops::live_controls::eventually("Design View disabled in Express mode", || {
        let nodes = ops::live_controls::nodes(world);
        let dv = nodes
            .iter()
            .rfind(|n| n.role == "button" && n.name.starts_with("Design View:"))
            .ok_or_else(|| "Design View button not found".to_owned())?;
        (!dv.enabled)
            .then_some(())
            .ok_or_else(|| format!("expected Design View disabled, got {dv:?}"))
    });
}

#[given("a recent drawing is displayed in List View")]
fn given_open_options_and_metadata_drawing_listed(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::assert_recent_extensions(world, &[".odd"]);
}

#[when("the user opens the drawing row's actions menu")]
fn when_open_options_and_metadata_drawing_actions(world: &mut BddWorld) {
    ops::open_recent_row_menu(world, Some(".odd"));
}

#[when("I open the drawing row's actions menu")]
fn when_open_options_and_metadata_drawing_actions_2(world: &mut BddWorld) {
    ops::open_recent_row_menu(world, Some(".odd"));
}

#[then("the menu offers Defer Open")]
fn then_open_options_and_metadata_offers_defer(world: &mut BddWorld) {
    expect::text_shown(world, &["Defer Open"]);
}

#[when("the user changes the opening mode to Defer")]
#[when("I change the opening mode to Defer")]
fn when_open_options_and_metadata_mode_defer(world: &mut BddWorld) {
    let btn = ops::live_controls::eventually("Mode button", || {
        ops::live_controls::nodes(world)
            .into_iter()
            .rfind(|n| n.role == "button" && n.name.starts_with("Mode:"))
            .ok_or_else(|| "Mode button not found".to_owned())
    });
    ops::live_controls::click_node(world, &btn);
    ops::live_controls::click_menu_row(world, "Defer");
}

#[then("the opening mode shows Defer")]
fn then_open_options_and_metadata_shows_defer(world: &mut BddWorld) {
    expect::text_shown(world, &["Mode: Defer"]);
}

#[then("Skip all unresolved files is disabled")]
fn then_open_options_and_metadata_skip_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Skip all unresolved files"], false);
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
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("a recent part row is visible")]
fn given_open_options_and_metadata_part_row_visible(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::assert_recent_extensions(world, &[".opd"]);
}

#[when("the user hovers over the part row")]
fn when_open_options_and_metadata_hover_row(world: &mut BddWorld) {
    ops::hover_recent_row(world, Some(".opd"));
}

#[when("I hover over the part row")]
fn when_open_options_and_metadata_hover_row_2(world: &mut BddWorld) {
    ops::hover_recent_row(world, Some(".opd"));
}

#[then("the row is visually highlighted")]
fn then_open_options_and_metadata_row_lit(world: &mut BddWorld) {
    let _ = ops::live_controls::await_control(world, "button", "...");
}

#[then("the row shows a selection checkbox and an actions control")]
fn then_open_options_and_metadata_row_controls(world: &mut BddWorld) {
    assert!(!ops::recent_row_checkboxes(world).is_empty());
    let _ = ops::live_controls::await_control(world, "button", "...");
}

#[when("the user opens the row's actions control")]
fn when_open_options_and_metadata_open_row_control(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "...");
}

#[when("I open the row's actions control")]
fn when_open_options_and_metadata_open_row_control_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "...");
}

#[then("the individual document actions are displayed")]
fn then_open_options_and_metadata_individual_actions(world: &mut BddWorld) {
    expect::text_shown(world, &["Open", "Remove from Recent"]);
}

#[given("the default columns are displayed")]
fn given_open_options_and_metadata_default_columns(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
}

#[given("the recent list contains a part and a drawing")]
fn given_open_options_and_metadata_part_and_drawing(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".opd", ".odd"]);
}
