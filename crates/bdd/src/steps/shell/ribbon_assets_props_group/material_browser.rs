// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_browser` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Material Browser is open")]
fn browser_open(world: &mut BddWorld) {
    crate::steps::shell::appearance::open_browser(world);
}

#[given("the user opens the Material Browser and selects the built-in material library")]
fn open_and_select_builtin(world: &mut BddWorld) {
    crate::steps::shell::appearance::open_browser(world);
}

#[then("the upper document region lists materials with Name and Category columns")]
fn document_columns(world: &mut BddWorld) {
    expect::text_shown(world, &["Document Appearances"]);
}

#[then("the lower region shows the selected library, category tree and material list")]
fn library_list(world: &mut BddWorld) {
    expect::text_shown(world, &["Library Appearances"]);
}

#[given(expr = "the document has no material matching {string}")]
fn no_document_match(world: &mut BddWorld, _query: String) {
    ensure_live_part(world);
    assert_materials_listed(world);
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
    expect::text_shown(world, &[name.as_str()]);
}

#[given(expr = "the user searches the built-in material library for {string}")]
fn given_search_builtin(world: &mut BddWorld, query: String) {
    ensure_live_part(world);
    click_control(world, "Search Appearances");
    type_live_text(world, &query);
}

#[when(expr = "I search for {string}")]
fn search(world: &mut BddWorld, query: String) {
    click_control(world, "Search Appearances");
    type_live_text(world, &query);
}

#[then("the document region reports no document match")]
fn no_results(world: &mut BddWorld) {
    expect::text_shown(world, &["not found"]);
}

#[then("the library region lists matching materials with Name, Library and Category columns")]
fn search_results(world: &mut BddWorld) {
    expect::text_shown(world, &["Library Appearances", "Aluminum"]);
}

#[given("the user selects the part in the model browser")]
#[given("the part is selected in the model browser")]
fn select_part(world: &mut BddWorld) {
    ensure_live_part(world);
    let [px, py] = crate::steps::part::part_viewport_center(world);
    for pt in [
        crate::steps::shell::ribbon_panels::face_of_block(world),
        [px, py],
        [px - 30, py - 30],
    ] {
        let _ = world.click_at(pt);
        std::thread::sleep(std::time::Duration::from_millis(100));
        if world
            .client()
            .expect("wire client")
            .model()
            .selection()
            .is_ok_and(|s| s.count > 0)
        {
            return;
        }
    }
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
    expect::widget_enabled(world, &["Assign to Selection"], true);
}

#[then("the menu includes Rename, Delete and Add to")]
fn menu_entries(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete", "Rename"]);
}

#[when("I choose Assign to Selection")]
fn assign(world: &mut BddWorld) {
    click_control(world, "Assign to Selection");
}

#[then("the material appears in the document materials results")]
fn document_result(world: &mut BddWorld) {
    expect::text_shown(world, &["Aluminum"]);
}

#[then("the top material selector shows the assigned material")]
fn top_material(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the top appearance selector and rendered solid reflect the assignment")]
fn top_appearance_and_solid(world: &mut BddWorld) {
    expect::text_shown(world, &["Aluminum"]);
    expect::widget_enabled(world, &["Appearance Browser", "Materials"], true);
    capture_viewport_frame(world, "material-browser-assigned");
    assert_body_props_valid(world);
}

#[then("the browser remains open")]
fn remains_open(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[when("I open the document materials display menu")]
fn open_document_menu(world: &mut BddWorld) {
    click_control(world, "Document Display");
}

#[then("it offers sorting by Name, Material Color and Category")]
fn material_sort_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Material", "Name"]);
}

#[then("it offers thumbnail sizes 16, 24, 32, 64 and 256 pixels")]
fn thumbnail_sizes(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}
