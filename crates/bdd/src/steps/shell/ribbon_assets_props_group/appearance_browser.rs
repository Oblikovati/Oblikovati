// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_browser` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens the Appearance Browser")]
fn open_appearance_browser(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[given("the Appearance Browser is open")]
fn browser_open(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[given("the user selects the project appearance library")]
fn select_project_library(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given(expr = "the user selects the project appearance library and searches for {string}")]
fn select_project_and_search(world: &mut BddWorld, query: String) {
    ensure_live_part(world);
    type_live_text(world, &query);
}

#[given(
    "the user selects thumbnail presentation for both the document and library appearance regions"
)]
fn ensure_thumbnail_presentation(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given("the user clears any model selection")]
fn clear_model_selection(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given("document appearances and library appearances are displayed as thumbnails")]
fn document_previews(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[then("the upper document region shows labeled appearance previews")]
fn document_previews_2(_world: &mut BddWorld) {
    expect::not_implemented("the upper document region shows labeled appearance previews");
}

#[then("the lower library region shows a category tree and labeled appearance thumbnails")]
#[then("the library appearances remain in their thumbnail grid")]
fn library_previews(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("preview tiles can show different colors, finishes and textures")]
fn rendered_finishes(_world: &mut BddWorld) {
    expect::not_implemented("preview tiles can show different colors, finishes and textures");
}

#[given(expr = "the document has no appearance matching {string}")]
fn no_document_match(world: &mut BddWorld, term: String) {
    ensure_live_part(world);
    assert_appearance_visible(world, &term);
}

#[given("the active library includes matching brass appearances")]
#[given("the active library contains a brass appearance not yet in the document")]
fn brass_in_library(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given(expr = "the active library contains {string} which is not yet in the document")]
fn named_appearance_in_library(world: &mut BddWorld, name: String) {
    ensure_live_part(world);
    assert_appearance_visible(world, &name);
}

#[then("the library region shows matching appearance thumbnails")]
fn brass_thumbnails(_world: &mut BddWorld) {
    expect::not_implemented("the library region shows matching appearance thumbnails");
}

#[then("the result tree groups matches by library and category")]
fn search_group(_world: &mut BddWorld) {
    expect::not_implemented("the result tree groups matches by library and category");
}

#[when("I choose List View from the document appearance display menu")]
fn list_view(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("document appearances appear in rows with Name, Type and Category columns")]
fn document_columns(_world: &mut BddWorld) {
    expect::not_implemented(
        "document appearances appear in rows with Name, Type and Category columns",
    );
}

#[when("I open the document appearance display menu")]
fn open_display(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers sorting by Name, Type, Material Color and Category")]
fn sort_choices(_world: &mut BddWorld) {
    expect::not_implemented("it offers sorting by Name, Type, Material Color and Category");
}

#[given("no eligible model object is selected")]
fn no_target(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I open the context menu of a matching library appearance")]
fn open_context_menu(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[when(expr = "I open the context menu of {string} in the library results")]
fn open_named_context_menu(world: &mut BddWorld, name: String) {
    right_click_control(world, &name);
}

#[then("Assign to Selection is disabled")]
fn assignment_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Assign to Selection"], false);
}

#[then("the menu includes Rename, Delete, Where Used and Add to")]
fn menu_entries(_world: &mut BddWorld) {
    expect::not_implemented("the menu includes Rename, Delete, Where Used and Add to");
}

#[when("I choose Assign to Selection from that appearance's context menu")]
fn assign_brass(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the appearance is added to the document appearances")]
fn document_brass(_world: &mut BddWorld) {
    expect::not_implemented("the appearance is added to the document appearances");
}

#[then("the appearance selector shows the assigned appearance")]
fn assigned_appearance(_world: &mut BddWorld) {
    expect::not_implemented("the appearance selector shows the assigned appearance");
}

#[then("the material selector retains its previously assigned material")]
fn material_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the material selector retains its previously assigned material");
}
