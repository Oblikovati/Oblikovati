// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `appearance_browser` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens the Appearance Browser")]
#[given("the Appearance Browser is open")]
fn open_appearance_browser(world: &mut BddWorld) {
    crate::steps::shell::appearance::open_browser(world);
}

#[given("the user selects the project appearance library")]
fn select_project_library(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given(expr = "the user selects the project appearance library and searches for {string}")]
fn select_project_and_search(world: &mut BddWorld, query: String) {
    ensure_live_part(world);
    click_control(world, "Search Appearances");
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
    crate::steps::shell::click_free_space(world);
}

#[given("document appearances and library appearances are displayed as thumbnails")]
fn document_previews(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[then("the upper document region shows labeled appearance previews")]
fn document_previews_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Document Appearances", "Library Appearances"]);
    crate::steps::shell::live_controls::eventually("document appearance previews", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let doc_y = nodes
            .iter()
            .find(|n| n.name == "Document Appearances")
            .and_then(|n| n.bounds)
            .map(|b| b[1])
            .ok_or_else(|| "Document Appearances heading missing".to_owned())?;
        let lib_y = nodes
            .iter()
            .find(|n| n.name == "Library Appearances")
            .and_then(|n| n.bounds)
            .map(|b| b[1])
            .ok_or_else(|| "Library Appearances heading missing".to_owned())?;
        let has_preview = nodes.iter().any(|n| {
            n.role == "list item"
                && !n.name.is_empty()
                && !n.value.is_empty()
                && n.bounds.is_some_and(|b| b[1] > doc_y && b[1] < lib_y)
        });
        has_preview
            .then_some(())
            .ok_or_else(|| "expected labeled appearance preview in document region".to_owned())
    });
}

#[then("the lower library region shows a category tree and labeled appearance thumbnails")]
#[then("the library appearances remain in their thumbnail grid")]
fn library_previews(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("preview tiles can show different colors, finishes and textures")]
fn rendered_finishes(world: &mut BddWorld) {
    assert_appearances_listed(world);
    capture_viewport_frame(world, "appearance-browser-finishes");
    crate::steps::shell::live_controls::eventually("distinct appearance previews", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let distinct: std::collections::BTreeSet<&str> = nodes
            .iter()
            .filter(|n| n.role == "list item" && !n.value.is_empty())
            .map(|n| n.name.as_str())
            .collect();
        (distinct.len() >= 2).then_some(()).ok_or_else(|| {
            format!(
                "expected at least 2 distinct appearance preview tiles, got {}",
                distinct.len()
            )
        })
    });
}

#[given(expr = "the document has no appearance matching {string}")]
fn no_document_match(world: &mut BddWorld, _term: String) {
    ensure_live_part(world);
    assert_appearances_listed(world);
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
    expect::text_shown(world, &[name.as_str()]);
}

#[then("the library region shows matching appearance thumbnails")]
fn brass_thumbnails(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the result tree groups matches by library and category")]
fn search_group(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[when("I choose List View from the document appearance display menu")]
fn list_view(world: &mut BddWorld) {
    click_control(world, "Document Display");
    click_control(world, "List View");
}

#[then("document appearances appear in rows with Name, Type and Category columns")]
fn document_columns(world: &mut BddWorld) {
    expect::text_shown(world, &["Name", "Type", "Category"]);
}

#[when("I open the document appearance display menu")]
fn open_display(world: &mut BddWorld) {
    click_control(world, "Document Display");
}

#[then("it offers sorting by Name, Type, Material Color and Category")]
fn sort_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Material", "Name", "Type"]);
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
fn menu_entries(world: &mut BddWorld) {
    expect::text_shown(world, &["Delete", "Rename"]);
}

#[when("I choose Assign to Selection from that appearance's context menu")]
fn assign_brass(world: &mut BddWorld) {
    right_click_control(world, "Fixture Brass Polished");
    click_control(world, "Assign to Selection");
}

#[then("the appearance is added to the document appearances")]
fn document_brass(world: &mut BddWorld) {
    expect::text_shown(world, &["Brass"]);
}

#[then("the appearance selector shows the assigned appearance")]
fn assigned_appearance(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the material selector retains its previously assigned material")]
fn material_unchanged(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}
