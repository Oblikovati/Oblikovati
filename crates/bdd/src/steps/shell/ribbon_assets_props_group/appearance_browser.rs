// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_browser` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/appearance-browser-native/appearance-browser.opj` as its active project"
)]
fn load_fixture_project(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "load_fixture_project");
}

#[given("the user opens the Appearance Browser")]
fn open_appearance_browser(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "open_appearance_browser");
}

#[given("the Appearance Browser is open")]
fn browser_open(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "browser_open");
}

#[given("the user selects the project appearance library")]
fn select_project_library(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "select_project_library");
}

#[given(expr = "the user selects the project appearance library and searches for {string}")]
fn select_project_and_search(world: &mut BddWorld, query: String) {
    set_kv(world, "appearance_browser.select_project_and_search", query);
    step_op(world, "appearance_browser", "select_project_and_search");
}

#[given(
    "the user selects thumbnail presentation for both the document and library appearance regions"
)]
fn ensure_thumbnail_presentation(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "ensure_thumbnail_presentation");
}

#[given("the user clears any model selection")]
fn clear_model_selection(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "clear_model_selection");
}

#[then("the upper document region shows labeled appearance previews")]
#[given("document appearances and library appearances are displayed as thumbnails")]
fn document_previews(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "document_previews");
    step_check(world, "appearance_browser", "document_previews");
}

#[then("the lower library region shows a category tree and labeled appearance thumbnails")]
#[then("the library appearances remain in their thumbnail grid")]
fn library_previews(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "library_previews");
}

#[then("preview tiles can show different colors, finishes and textures")]
fn rendered_finishes(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "rendered_finishes");
}

#[given(expr = "the document has no appearance matching {string}")]
fn no_document_match(world: &mut BddWorld, term: String) {
    set_kv(world, "appearance_browser.no_document_match", term);
    step_op(world, "appearance_browser", "no_document_match");
}

#[given("the active library includes matching brass appearances")]
#[given("the active library contains a brass appearance not yet in the document")]
fn brass_in_library(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "brass_in_library");
}

#[given(expr = "the active library contains {string} which is not yet in the document")]
fn named_appearance_in_library(world: &mut BddWorld, name: String) {
    set_kv(
        world,
        "appearance_browser.named_appearance_in_library",
        name,
    );
    step_op(world, "appearance_browser", "named_appearance_in_library");
}

#[then("the library region shows matching appearance thumbnails")]
fn brass_thumbnails(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "brass_thumbnails");
}

#[then("the result tree groups matches by library and category")]
fn search_group(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "search_group");
}

#[when("I choose List View from the document appearance display menu")]
fn list_view(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "list_view");
}

#[then("document appearances appear in rows with Name, Type and Category columns")]
fn document_columns(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "document_columns");
}

#[when("I open the document appearance display menu")]
fn open_display(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "open_display");
}

#[then("it offers sorting by Name, Type, Material Color and Category")]
fn sort_choices(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "sort_choices");
}

#[given("no eligible model object is selected")]
fn no_target(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "no_target");
}

#[when("I open the context menu of a matching library appearance")]
fn open_context_menu(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "open_context_menu");
}

#[when(expr = "I open the context menu of {string} in the library results")]
fn open_named_context_menu(world: &mut BddWorld, name: String) {
    set_kv(world, "appearance_browser.open_named_context_menu", name);
    step_op(world, "appearance_browser", "open_named_context_menu");
}

#[then("Assign to Selection is disabled")]
fn assignment_is_disabled(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "assignment_is_disabled");
}

#[then("the menu includes Rename, Delete, Where Used and Add to")]
fn menu_entries(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "menu_entries");
}

#[when("I choose Assign to Selection from that appearance's context menu")]
fn assign_brass(world: &mut BddWorld) {
    step_op(world, "appearance_browser", "assign_brass");
}

#[then("the appearance is added to the document appearances")]
fn document_brass(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "document_brass");
}

#[then("the appearance selector shows the assigned appearance")]
fn assigned_appearance(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "assigned_appearance");
}

#[then("the material selector retains its previously assigned material")]
fn material_unchanged(world: &mut BddWorld) {
    step_check(world, "appearance_browser", "material_unchanged");
}
