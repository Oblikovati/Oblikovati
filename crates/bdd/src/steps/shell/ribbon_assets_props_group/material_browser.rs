// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_browser` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the Material Browser is open")]
fn browser_open(world: &mut BddWorld) {
    step_op(world, "material_browser", "browser_open");
}

#[given("the user opens the Material Browser and selects the built-in material library")]
fn open_and_select_builtin(world: &mut BddWorld) {
    step_op(world, "material_browser", "open_and_select_builtin");
}

#[then("the upper document region lists materials with Name and Category columns")]
fn document_columns(world: &mut BddWorld) {
    step_check(world, "material_browser", "document_columns");
}

#[then("the lower region shows the selected library, category tree and material list")]
fn library_list(world: &mut BddWorld) {
    step_check(world, "material_browser", "library_list");
}

#[given(expr = "the document has no material matching {string}")]
fn no_document_match(world: &mut BddWorld, query: String) {
    set_kv(world, "material_browser.no_document_match", query);
    step_op(world, "material_browser", "no_document_match");
}

#[given("the active library contains matching aluminum materials")]
#[given("the selected library contains an aluminum material not yet in the document")]
fn aluminum_in_library(world: &mut BddWorld) {
    step_op(world, "material_browser", "aluminum_in_library");
}

#[given(expr = "the selected library contains {string} which is not yet in the document")]
fn named_material_in_library(world: &mut BddWorld, name: String) {
    set_kv(world, "material_browser.named_material_in_library", name);
    step_op(world, "material_browser", "named_material_in_library");
}

#[given(expr = "the user searches the built-in material library for {string}")]
fn given_search_builtin(world: &mut BddWorld, query: String) {
    set_kv(world, "material_browser.given_search_builtin", query);
    step_op(world, "material_browser", "given_search_builtin");
}

#[when(expr = "I search for {string}")]
fn search(world: &mut BddWorld, query: String) {
    set_kv(world, "material_browser.search", query);
    step_op(world, "material_browser", "search");
}

#[then("the document region reports no document match")]
fn no_results(world: &mut BddWorld) {
    step_check(world, "material_browser", "no_results");
}

#[then("the library region lists matching materials with Name, Library and Category columns")]
fn search_results(world: &mut BddWorld) {
    step_check(world, "material_browser", "search_results");
}

#[given("the user selects the part in the model browser")]
#[given("the part is selected in the model browser")]
fn select_part(world: &mut BddWorld) {
    step_op(world, "material_browser", "select_part");
}

#[when("I open that library material's context menu")]
fn open_assignment_menu(world: &mut BddWorld) {
    step_op(world, "material_browser", "open_assignment_menu");
}

#[when(expr = "I open the context menu for the library material {string}")]
fn open_named_assignment_menu(world: &mut BddWorld, name: String) {
    set_kv(world, "material_browser.open_named_assignment_menu", name);
    step_op(world, "material_browser", "open_named_assignment_menu");
}

#[then("Assign to Selection is available")]
fn assign_is_enabled(world: &mut BddWorld) {
    step_check(world, "material_browser", "assign_is_enabled");
}

#[then("the menu includes Rename, Delete and Add to")]
fn menu_entries(world: &mut BddWorld) {
    step_check(world, "material_browser", "menu_entries");
}

#[when("I choose Assign to Selection")]
fn assign(world: &mut BddWorld) {
    step_op(world, "material_browser", "assign");
}

#[then("the material appears in the document materials results")]
fn document_result(world: &mut BddWorld) {
    step_check(world, "material_browser", "document_result");
}

#[then("the top material selector shows the assigned material")]
fn top_material(world: &mut BddWorld) {
    step_check(world, "material_browser", "top_material");
}

#[then("the top appearance selector and rendered solid reflect the assignment")]
fn top_appearance_and_solid(world: &mut BddWorld) {
    step_check(world, "material_browser", "top_appearance_and_solid");
}

#[then("the browser remains open")]
fn remains_open(world: &mut BddWorld) {
    step_check(world, "material_browser", "remains_open");
}

#[when("I open the document materials display menu")]
fn open_document_menu(world: &mut BddWorld) {
    step_op(world, "material_browser", "open_document_menu");
}

#[then("it offers sorting by Name, Material Color and Category")]
fn material_sort_choices(world: &mut BddWorld) {
    step_check(world, "material_browser", "material_sort_choices");
}

#[then("it offers thumbnail sizes 16, 24, 32, 64 and 256 pixels")]
fn thumbnail_sizes(world: &mut BddWorld) {
    step_check(world, "material_browser", "thumbnail_sizes");
}
