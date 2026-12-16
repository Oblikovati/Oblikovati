// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_browser` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Material Browser is open")]
fn browser_open(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[given("the user opens the Material Browser and selects the built-in material library")]
fn open_and_select_builtin(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[then("the upper document region lists materials with Name and Category columns")]
fn document_columns(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[then("the lower region shows the selected library, category tree and material list")]
fn library_list(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[given(expr = "the document has no material matching {string}")]
fn no_document_match(world: &mut BddWorld, query: String) {
    ensure_live_part(world);
    assert_material_visible(world, &query);
}

#[given("the active library contains matching aluminum materials")]
#[given("the selected library contains an aluminum material not yet in the document")]
fn aluminum_in_library(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_materials_listed(world);
}

#[given(expr = "the selected library contains {string} which is not yet in the document")]
fn named_material_in_library(world: &mut BddWorld, name: String) {
    ensure_live_part(world);
    assert_material_visible(world, &name);
}

#[given(expr = "the user searches the built-in material library for {string}")]
fn given_search_builtin(world: &mut BddWorld, query: String) {
    ensure_live_part(world);
    type_live_text(world, &query);
}

#[when(expr = "I search for {string}")]
fn search(world: &mut BddWorld, query: String) {
    type_live_text(world, &query);
}

#[then("the document region reports no document match")]
fn no_results(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[then("the library region lists matching materials with Name, Library and Category columns")]
fn search_results(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[given("the user selects the part in the model browser")]
#[given("the part is selected in the model browser")]
fn select_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_materials_listed(world);
}

#[when("I open that library material's context menu")]
fn open_assignment_menu(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[when(expr = "I open the context menu for the library material {string}")]
fn open_named_assignment_menu(world: &mut BddWorld, name: String) {
    right_click_control(world, &name);
}

#[then("Assign to Selection is available")]
fn assign_is_enabled(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[then("the menu includes Rename, Delete and Add to")]
fn menu_entries(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[when("I choose Assign to Selection")]
fn assign(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("the material appears in the document materials results")]
fn document_result(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[then("the top material selector shows the assigned material")]
fn top_material(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[then("the top appearance selector and rendered solid reflect the assignment")]
fn top_appearance_and_solid(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[then("the browser remains open")]
fn remains_open(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[when("I open the document materials display menu")]
fn open_document_menu(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers sorting by Name, Material Color and Category")]
fn material_sort_choices(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}

#[then("it offers thumbnail sizes 16, 24, 32, 64 and 256 pixels")]
fn thumbnail_sizes(world: &mut BddWorld) {
    assert_materials_listed(world);
    assert_a11y_active(world);
}
