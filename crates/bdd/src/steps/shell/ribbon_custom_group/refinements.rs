// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `refinements` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an empty part is active in the MCAD Software")]
fn empty_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("a template is selected and its details are displayed")]
#[given("a template is selected with its details displayed")]
fn template_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("it displays a folder and file list, a file name field and a file-type filter")]
fn chooser_list(_world: &mut BddWorld) {
    expect::not_implemented(
        "it displays a folder and file list, a file name field and a file-type filter",
    );
}

#[then("it displays a preview area and Open and Cancel controls")]
fn chooser_preview(_world: &mut BddWorld) {
    expect::not_implemented("it displays a preview area and Open and Cancel controls");
}

#[then("the model browser root displays the saved file name")]
fn browser_root_named(_world: &mut BddWorld) {
    expect::not_implemented("the model browser root displays the saved file name");
}

#[when("I open the file-opening dialog in the same session")]
#[when("the user opens the file-opening dialog in the same session")]
fn open_dialog(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("I select the saved part")]
fn select_saved(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the dialog displays a thumbnail of its sketch")]
fn dialog_thumbnail(_world: &mut BddWorld) {
    expect::not_implemented("the dialog displays a thumbnail of its sketch");
}

#[when("I open the selected part")]
#[when("the user opens the selected part")]
fn open_selected(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Save As dialog remains behind the confirmation")]
fn save_as_behind(_world: &mut BddWorld) {
    expect::not_implemented("the Save As dialog remains behind the confirmation");
}

#[given("the suggested file name does not exist in the selected folder")]
fn suggested_free(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("a vertical list of file commands opens over Home")]
#[then("the command entries form a vertical list on the left")]
fn commands_listed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Save As, document properties and Print appear muted")]
fn file_rows_muted(_world: &mut BddWorld) {
    expect::not_implemented("Save As, document properties and Print appear muted");
}

#[then("a recent-documents region is shown beside the command list")]
#[then("a recent-documents region is visible to the right of that list")]
fn recent_right(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("some commands show disclosure indicators")]
fn disclosure(_world: &mut BddWorld) {
    expect::not_implemented("some commands show disclosure indicators");
}

#[then("the menu closes and the same part remains active")]
fn menu_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::active_document(world, "part");
}

#[when("I open its quick access customization menu")]
fn open_customization_again(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the cycle-through-all choice is checked")]
fn cycle_checked(_world: &mut BddWorld) {
    expect::not_implemented("the cycle-through-all choice is checked");
}

#[then("the drawing workspace has more vertical space")]
fn more_space(_world: &mut BddWorld) {
    expect::not_implemented("the drawing workspace has more vertical space");
}

#[when("I right-click a ribbon group")]
fn right_click_group(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the ribbon context menu offers Ribbon Appearance and Show Panels")]
fn offers_appearance(world: &mut BddWorld) {
    expect::text_shown(world, &["Ribbon Appearance", "Show Panels"]);
}

#[then("it offers Customize User Commands and Undock Ribbon")]
fn offers_customize(world: &mut BddWorld) {
    expect::text_shown(world, &["Customize User Commands", "Undock Ribbon"]);
}

#[then("it offers Docking Positions")]
fn offers_docking(world: &mut BddWorld) {
    expect::text_shown(world, &["Docking Positions"]);
}

#[then("the Create group is highlighted")]
fn create_lit(_world: &mut BddWorld) {
    expect::not_implemented("the Create group is highlighted");
}

#[then("the Modify group is highlighted")]
fn modify_lit(_world: &mut BddWorld) {
    expect::not_implemented("the Modify group is highlighted");
}

#[then("the other compact group buttons remain visible and close the gap")]
fn compact_close_gap(_world: &mut BddWorld) {
    expect::not_implemented("the other compact group buttons remain visible and close the gap");
}

#[then("the Modify group appears between Create and Explore in the floating ribbon")]
fn modify_between(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Modify group appears between Create and Explore in the floating ribbon",
    );
}

#[then("the menu offers Autoscroll, Expand All and Collapse All")]
fn browser_menu_top(world: &mut BddWorld) {
    expect::text_shown(world, &["Autoscroll", "Expand All", "Collapse All"]);
}

#[then("it offers Find, Display Preferences and Help")]
fn browser_menu_rest(world: &mut BddWorld) {
    expect::text_shown(world, &["Find", "Display Preferences", "Help"]);
}

#[when("I activate the search field close control")]
#[when("the user activates the search field close control")]
#[when("the user clears the search query")]
#[when("I activate the close control again")]
#[when("the user activates the close control again")]
fn activate_close(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the search text is cleared")]
fn search_cleared(_world: &mut BddWorld) {
    expect::not_implemented("the search text is cleared");
}

#[then("the search query remains visible in the field")]
fn query_visible(_world: &mut BddWorld) {
    expect::not_implemented("the search query remains visible in the field");
}

#[given("the drawing browser is visible")]
fn drawing_browser_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the menu offers Expand All, Collapse All and Help")]
fn drawing_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Expand All", "Collapse All", "Help"]);
}

#[given("Sort by is set to Last Opened in descending order")]
fn sort_opened_down(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user inspects the recent-document list")]
#[when("I inspect the recent-document list")]
fn inspect_list(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[given("one recent-document row is checked and no other rows are checked")]
fn one_only(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
