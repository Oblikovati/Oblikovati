// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `material_browser` (#4307).

use super::common::*;
use crate::steps::{
    expect,
    shell::{
        appearance::{asset_windows as assets, await_window},
        live_controls::{await_menu_row, click, eventually, nodes},
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the Material Browser is open")]
fn browser_open(world: &mut BddWorld) {
    assets::open(world, assets::MATERIALS);
}

#[given("the user opens the Material Browser and selects the built-in material library")]
fn open_and_select_builtin(world: &mut BddWorld) {
    assets::open(world, assets::MATERIALS);
    assets::choose_library(world, "built-in");
}

#[then("the upper document region lists materials with Name and Category columns")]
fn document_columns(world: &mut BddWorld) {
    expect::text_shown(world, &["Document Materials", "Name   Category"]);
    let row = assets::await_rows(world, assets::MATERIALS, "Document").remove(0);
    let is_complete = !row.name.is_empty() && !row.value.is_empty();
    assert!(is_complete, "expected a name and a category, got {row:?}");
}

#[then("the lower region shows the selected library, category tree and material list")]
fn library_list(world: &mut BddWorld) {
    expect::text_shown(world, &["Library Materials"]);
    eventually("library and its tree", || {
        let controls = assets::controls(world, assets::MATERIALS);
        let list = controls.iter().find(|it| it.name == "Library");
        let library = &list.ok_or("expected the list of libraries")?.value;
        let has_tree = |it: &crate::a11y::A11yNode| it.role == "tree item" && it.name == *library;
        let message = || format!("{library:?}: expected a tree with this name");
        controls
            .iter()
            .any(has_tree)
            .then_some(())
            .ok_or_else(message)
    });
    assets::await_rows(world, assets::MATERIALS, "Library");
}

#[given(expr = "the document has no material matching {string}")]
fn no_document_match(world: &mut BddWorld, query: String) {
    let rows = assets::await_rows(world, assets::MATERIALS, "Document");
    let has_words = |row: &crate::a11y::A11yNode| row.name.to_lowercase().contains(&query);
    assert!(
        !rows.iter().any(has_words),
        "{query}: expected no row, got {rows:?}"
    );
}

#[given("the active library contains matching aluminum materials")]
#[given("the selected library contains an aluminum material not yet in the document")]
fn aluminum_in_library(world: &mut BddWorld) {
    assert_material_visible(world, "aluminum");
}

#[given(expr = "the selected library contains {string} which is not yet in the document")]
fn named_material_in_library(world: &mut BddWorld, name: String) {
    let has = |world: &BddWorld, region| {
        let rows = assets::rows(world, assets::MATERIALS, region)?;
        Ok::<bool, String>(rows.iter().any(|row| row.name == name))
    };
    eventually("material in the library only", || {
        let (library, document) = (has(world, "Library")?, has(world, "Document")?);
        let seen = assets::controls(world, assets::MATERIALS);
        let message = || format!("{name}: expected it in the library only, got {seen:?}");
        (library && !document).then_some(()).ok_or_else(message)
    });
}

#[given(expr = "the user searches the built-in material library for {string}")]
fn given_search_builtin(world: &mut BddWorld, query: String) {
    assets::search(world, &query);
}

#[when(expr = "I search for {string}")]
fn search(world: &mut BddWorld, query: String) {
    assets::search(world, &query);
}

#[then("the document region reports no document match")]
fn no_results(world: &mut BddWorld) {
    expect::text_shown(world, &["not found"]);
}

#[then("the library region lists matching materials with Name, Library and Category columns")]
fn search_results(world: &mut BddWorld) {
    expect::text_shown(world, &["Name   Library   Category"]);
    let rows = assets::await_rows(world, assets::MATERIALS, "Library");
    for row in rows {
        let facts = row.value.split(", ").filter(|fact| !fact.is_empty());
        assert_eq!(facts.count(), 2, "expected library and category in {row:?}");
        let words = format!("{} {}", row.name, row.value).to_lowercase();
        assert!(words.contains("aluminum"), "expected a match, got {row:?}");
    }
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
    for row in ["Rename", "Delete", "Add to"] {
        await_menu_row(world, row);
    }
}

#[when("I choose Assign to Selection")]
fn assign(world: &mut BddWorld) {
    click_control(world, "Assign to Selection");
}

#[then("the material appears in the document materials results")]
fn document_result(world: &mut BddWorld) {
    eventually("assigned material in the document", || {
        let rows = assets::rows(world, assets::MATERIALS, "Document")?;
        let message = || format!("expected {ASSIGNED:?}, got {rows:?}");
        let has = rows.iter().any(|row| row.name == ASSIGNED);
        has.then_some(()).ok_or_else(message)
    });
}

/// The material that the scenario assigns.
const ASSIGNED: &str = "Aluminum 6061 (T6)";

#[then("the top material selector shows the assigned material")]
fn top_material(world: &mut BddWorld) {
    click(world, "button", "Materials");
    // The browser has a row with this name too, thus only the mark tells the row of the menu.
    eventually("mark at the assigned material", || {
        let nodes = nodes(world);
        let has_mark = |it: &crate::a11y::A11yNode| it.name == ASSIGNED && it.checked;
        let message = || format!("{ASSIGNED}: expected a mark in {nodes:?}");
        nodes.iter().any(has_mark).then_some(()).ok_or_else(message)
    });
    tap_live_key(world, "Escape");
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
    await_window(world, assets::MATERIALS);
}

#[when("I open the document materials display menu")]
fn open_document_menu(world: &mut BddWorld) {
    click_control(world, "Document Display");
}

#[then("it offers sorting by Name, Material Color and Category")]
fn material_sort_choices(world: &mut BddWorld) {
    for row in ["Name", "Material Color", "Category"] {
        await_menu_row(world, row);
    }
}

#[then("it offers thumbnail sizes 16, 24, 32, 64 and 256 pixels")]
fn thumbnail_sizes(world: &mut BddWorld) {
    for side in [16, 24, 32, 64, 256] {
        await_menu_row(world, &format!("{side} x {side}"));
    }
}
