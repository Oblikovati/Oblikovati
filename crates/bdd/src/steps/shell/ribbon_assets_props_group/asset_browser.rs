// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `asset_browser` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and selects the (built-in|project) library$"#
)]
fn open_browser_and_select_library(world: &mut BddWorld, browser: String, library: String) {
    set_kv(
        world,
        "asset_browser.open_browser_and_select_library",
        format!("{browser}:{library}"),
    );
    step_op(world, "asset_browser", "open_browser_and_select_library");
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser), selects the (built-in|project) library and searches for "([^"]+)"$"#
)]
fn open_browser_select_and_search(
    world: &mut BddWorld,
    browser: String,
    library: String,
    term: String,
) {
    set_kv(
        world,
        "asset_browser.open_browser_select_and_search",
        format!("{browser}:{library}:{term}"),
    );
    step_op(world, "asset_browser", "open_browser_select_and_search");
}

#[then("the browser has a title, close control and search field")]
fn title_and_search(world: &mut BddWorld) {
    step_check(world, "asset_browser", "title_and_search");
}

#[then("its upper region contains document assets")]
#[then("the document assets return")]
fn document_assets(world: &mut BddWorld) {
    step_check(world, "asset_browser", "document_assets");
}

#[then("its lower region contains a library selector, category tree and asset view")]
#[then("the lower region returns to library browsing")]
fn library_assets(world: &mut BddWorld) {
    step_check(world, "asset_browser", "library_assets");
}

#[then("each region has a display-options control")]
fn independent_display_controls(world: &mut BddWorld) {
    step_check(world, "asset_browser", "independent_display_controls");
}

#[then("the model workspace remains visible behind the browser")]
#[then("the part document and modeling workspace remain open")]
fn workspace_visible(world: &mut BddWorld) {
    step_check(world, "asset_browser", "workspace_visible");
}

#[given("the current document has no asset matching a known library search term")]
fn no_document_match(world: &mut BddWorld) {
    step_op(world, "asset_browser", "no_document_match");
}

#[given(expr = "the document has no asset matching {string}")]
fn no_document_asset_matching(world: &mut BddWorld, term: String) {
    set_kv(world, "asset_browser.no_document_asset_matching", term);
    step_op(world, "asset_browser", "no_document_asset_matching");
}

#[given("the active library has matching assets")]
fn library_has_matches(world: &mut BddWorld) {
    step_op(world, "asset_browser", "library_has_matches");
}

#[when("I enter the search term in the browser search field")]
#[given("an asset search is active")]
fn search(world: &mut BddWorld) {
    step_op(world, "asset_browser", "search");
}

#[when(expr = "I enter {string} in the browser search field")]
fn search_term(world: &mut BddWorld, term: String) {
    set_kv(world, "asset_browser.search_term", term);
    step_op(world, "asset_browser", "search_term");
}

#[then("the document region reports that the term was not found in the document")]
fn document_has_no_match(world: &mut BddWorld) {
    step_check(world, "asset_browser", "document_has_no_match");
}

#[then("the library region shows matching assets")]
fn library_results(world: &mut BddWorld) {
    step_check(world, "asset_browser", "library_results");
}

#[then("the library tree shows results grouped by library and category")]
fn category_groups(world: &mut BddWorld) {
    step_check(world, "asset_browser", "category_groups");
}

#[when("I clear the search field")]
fn clear_search(world: &mut BddWorld) {
    step_op(world, "asset_browser", "clear_search");
}

#[when("I open the document region display menu")]
fn document_display(world: &mut BddWorld) {
    step_op(world, "asset_browser", "document_display");
}

#[then("it offers Show All, Show Used and Show Unused")]
fn usage_choices(world: &mut BddWorld) {
    step_check(world, "asset_browser", "usage_choices");
}

#[then("it offers Thumbnail View, List View and Text View")]
fn view_choices(world: &mut BddWorld) {
    step_check(world, "asset_browser", "view_choices");
}

#[then("it offers Show All, Show Used, Show Unused, Thumbnail View, List View and Text View")]
fn usage_and_view_choices(world: &mut BddWorld) {
    step_check(world, "asset_browser", "usage_and_view_choices");
}

#[then("it offers sort and thumbnail-size choices")]
fn sort_and_size(world: &mut BddWorld) {
    step_check(world, "asset_browser", "sort_and_size");
}

#[given("an asset browser is open over the workspace")]
fn open_browser(world: &mut BddWorld) {
    step_op(world, "asset_browser", "open_browser");
}

#[when("I close the asset browser")]
fn close_browser(world: &mut BddWorld) {
    step_op(world, "asset_browser", "close_browser");
}

#[then("its window closes")]
fn browser_closed(world: &mut BddWorld) {
    step_check(world, "asset_browser", "browser_closed");
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and docks it in a side pane$"#
)]
fn open_and_dock_browser(world: &mut BddWorld, browser: String) {
    set_kv(world, "asset_browser.open_and_dock_browser", browser);
    step_op(world, "asset_browser", "open_and_dock_browser");
}

#[given("the part document has zero local document assets")]
fn zero_document_assets(world: &mut BddWorld) {
    step_op(world, "asset_browser", "zero_document_assets");
}

#[then(
    "the empty Document assets region collapses to a compact 48px-to-56px strip so library swatches retain generous vertical room"
)]
fn empty_document_strip_compact(world: &mut BddWorld) {
    step_check(world, "asset_browser", "empty_document_strip_compact");
}

#[then("the Search assets input displays a visible 1px border and embedded trailing clear icon")]
fn search_input_border_and_clear(world: &mut BddWorld) {
    step_check(world, "asset_browser", "search_input_border_and_clear");
}

#[then("dark and light asset swatches render smooth anti-aliased shading inside 1px borders")]
fn swatches_render_shading(world: &mut BddWorld) {
    step_check(world, "asset_browser", "swatches_render_shading");
}

#[when("the side dock narrows below 260px width")]
fn narrow_side_dock(world: &mut BddWorld) {
    step_op(world, "asset_browser", "narrow_side_dock");
}

#[then(
    "the Category Tree stacks cleanly above the Asset Swatch Grid regardless of whether a search query is active"
)]
fn category_tree_stacks_above_grid(world: &mut BddWorld) {
    step_check(world, "asset_browser", "category_tree_stacks_above_grid");
}

#[then(
    "view controls, category labels, swatch captions, and footer buttons truncate with clean ellipsis rather than clipping mid-character"
)]
fn controls_truncate_cleanly(world: &mut BddWorld) {
    step_check(world, "asset_browser", "controls_truncate_cleanly");
}
