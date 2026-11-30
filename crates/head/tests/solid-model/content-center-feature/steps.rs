// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for solid-model/content-center-feature (#3918).
#[path = "setup.rs"]
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use setup::{
    ADVANCED_SEARCH_WINDOW, CATEGORIES_WINDOW, PLACE_FEATURE_WINDOW, activate_native_project,
    assert_window_closed, assert_window_open, click_feature_on_manage_insert, click_window_control,
    open_native_part,
};

#[given(expr = "the native project {string} is active")]
fn native_project_active(world: &mut ApplicationWorld, relative: String) {
    activate_native_project(world, &relative);
}

#[given("its Content Center library catalog is empty")]
fn content_center_catalog_empty(world: &mut ApplicationWorld) {
    let catalog = world.state().content_center_catalog;
    assert!(
        catalog.is_empty(),
        "expected empty Content Center library catalog, saw {catalog:?}"
    );
}

#[given(expr = "the native part {string} is open")]
fn native_part_open(world: &mut ApplicationWorld, relative: String) {
    open_native_part(world, &relative);
}

#[when("Feature is clicked on the Manage Insert panel")]
#[given(
    "the user opens Place feature from Content Center using Feature on the Manage Insert panel"
)]
fn open_place_feature(world: &mut ApplicationWorld) {
    click_feature_on_manage_insert(world);
    assert_window_open(world, PLACE_FEATURE_WINDOW);
}

#[then("Place feature from Content Center opens")]
fn place_feature_opens(world: &mut ApplicationWorld) {
    assert_window_open(world, PLACE_FEATURE_WINDOW);
    let text = super::super::world::squeezed(&world.window_text(PLACE_FEATURE_WINDOW));
    assert!(
        text.contains("Searchresults"),
        "expected Search results selected in {PLACE_FEATURE_WINDOW}, saw {text:?}"
    );
}

#[then("the item count is zero and OK is disabled.")]
fn item_count_zero_and_ok_disabled(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(PLACE_FEATURE_WINDOW));
    assert!(
        text.contains("0items"),
        "expected 0 items in {PLACE_FEATURE_WINDOW}, saw {text:?}"
    );
    let ok = world.run_in_window(PLACE_FEATURE_WINDOW, "OK");
    assert!(
        ok.alpha < u8::MAX,
        "expected OK to be disabled in {PLACE_FEATURE_WINDOW}, got alpha {}",
        ok.alpha
    );
}

#[when("Quick search, Advanced and Categories are opened")]
fn open_quick_search_advanced_categories(world: &mut ApplicationWorld) {
    click_window_control(world, PLACE_FEATURE_WINDOW, "Quick search");
    let text = super::super::world::squeezed(&world.window_text(PLACE_FEATURE_WINDOW));
    assert!(
        text.contains("LookFor") && text.contains("Families") && text.contains("Advanced"),
        "expected Quick search controls (Look For, Families, Advanced), saw {text:?}"
    );
    click_window_control(world, PLACE_FEATURE_WINDOW, "Advanced");
    assert_window_open(world, ADVANCED_SEARCH_WINDOW);
    click_window_control(world, ADVANCED_SEARCH_WINDOW, "Categories");
    assert_window_open(world, CATEGORIES_WINDOW);
}

#[then("the category list is empty and reports zero categories")]
fn category_list_empty_zero_categories(world: &mut ApplicationWorld) {
    assert_window_open(world, CATEGORIES_WINDOW);
    let text = super::super::world::squeezed(&world.window_text(CATEGORIES_WINDOW));
    assert!(
        text.contains("Searchingin0categories"),
        "expected 'Searching in 0 categories' in {CATEGORIES_WINDOW}, saw {text:?}"
    );
    let ok = world.run_in_window(CATEGORIES_WINDOW, "OK");
    assert!(
        ok.alpha < u8::MAX,
        "expected OK to be disabled in {CATEGORIES_WINDOW}, got alpha {}",
        ok.alpha
    );
}

#[when("each dialog is canceled")]
fn cancel_each_dialog(world: &mut ApplicationWorld) {
    click_window_control(world, CATEGORIES_WINDOW, "Cancel");
    assert_window_closed(world, CATEGORIES_WINDOW);
    assert_window_open(world, ADVANCED_SEARCH_WINDOW);

    click_window_control(world, ADVANCED_SEARCH_WINDOW, "Cancel");
    assert_window_closed(world, ADVANCED_SEARCH_WINDOW);
    assert_window_open(world, PLACE_FEATURE_WINDOW);

    click_window_control(world, PLACE_FEATURE_WINDOW, "Cancel");
    assert_window_closed(world, PLACE_FEATURE_WINDOW);
}

#[then("The MCAD Software returns to the model.")]
fn returns_to_model(world: &mut ApplicationWorld) {
    assert_window_closed(world, CATEGORIES_WINDOW);
    assert_window_closed(world, ADVANCED_SEARCH_WINDOW);
    assert_window_closed(world, PLACE_FEATURE_WINDOW);
    assert_eq!(
        world.state().document_type,
        Some(oblikovati_api::types::DOCUMENT_PART),
        "expected active part model after closing Content Center dialogs"
    );
}
