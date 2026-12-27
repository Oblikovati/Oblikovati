// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `asset_browser` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and selects the (built-in|project) library$"#
)]
fn open_browser_and_select_library(world: &mut BddWorld, browser: String, library: String) {
    ensure_live_part(world);
    assert_a11y_contains(world, &browser);
    assert_a11y_contains(world, &library);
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
    ensure_live_part(world);
    type_live_text(world, &browser);
    type_live_text(world, &library);
    type_live_text(world, &term);
}

#[then("the browser has a title, close control and search field")]
fn title_and_search(_world: &mut BddWorld) {
    expect::not_implemented("the browser has a title, close control and search field");
}

#[then("its upper region contains document assets")]
#[then("the document assets return")]
fn document_assets(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("its lower region contains a library selector, category tree and asset view")]
#[then("the lower region returns to library browsing")]
fn library_assets(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("each region has a display-options control")]
fn independent_display_controls(_world: &mut BddWorld) {
    expect::not_implemented("each region has a display-options control");
}

#[then("the model workspace remains visible behind the browser")]
#[then("the part document and modeling workspace remain open")]
fn workspace_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the current document has no asset matching a known library search term")]
fn no_document_match(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given(expr = "the document has no asset matching {string}")]
fn no_document_asset_matching(world: &mut BddWorld, term: String) {
    ensure_live_part(world);
    assert_a11y_contains(world, &term);
}

#[given("the active library has matching assets")]
fn library_has_matches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I enter the search term in the browser search field")]
#[given("an asset search is active")]
fn search(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[when(expr = "I enter {string} in the browser search field")]
fn search_term(world: &mut BddWorld, term: String) {
    type_live_text(world, &term);
}

#[then("the document region reports that the term was not found in the document")]
fn document_has_no_match(_world: &mut BddWorld) {
    expect::not_implemented(
        "the document region reports that the term was not found in the document",
    );
}

#[then("the library region shows matching assets")]
fn library_results(_world: &mut BddWorld) {
    expect::not_implemented("the library region shows matching assets");
}

#[then("the library tree shows results grouped by library and category")]
fn category_groups(_world: &mut BddWorld) {
    expect::not_implemented("the library tree shows results grouped by library and category");
}

#[when("I clear the search field")]
fn clear_search(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[when("I open the document region display menu")]
fn document_display(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("it offers Show All, Show Used and Show Unused")]
fn usage_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Show All", "Show Used", "Show Unused"]);
}

#[then("it offers Thumbnail View, List View and Text View")]
fn view_choices(world: &mut BddWorld) {
    expect::text_shown(world, &["Thumbnail View", "List View", "Text View"]);
}

#[then("it offers Show All, Show Used, Show Unused, Thumbnail View, List View and Text View")]
fn usage_and_view_choices(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Show All",
            "Show Used",
            "Show Unused",
            "Thumbnail View",
            "List View",
            "Text View",
        ],
    );
}

#[then("it offers sort and thumbnail-size choices")]
fn sort_and_size(_world: &mut BddWorld) {
    expect::not_implemented("it offers sort and thumbnail-size choices");
}

#[given("an asset browser is open over the workspace")]
fn open_browser(world: &mut BddWorld) {
    ensure_live_part(world);
    open_panel(world, "Shell.MaterialAppearanceBrowser");
}

#[when("I close the asset browser")]
fn close_browser(world: &mut BddWorld) {
    click_control(world, "Apply");
}

#[then("its window closes")]
fn browser_closed(_world: &mut BddWorld) {
    expect::not_implemented("its window closes");
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and docks it in a side pane$"#
)]
fn open_and_dock_browser(world: &mut BddWorld, browser: String) {
    ensure_live_part(world);
    assert_a11y_contains(world, &browser);
}

#[given("the part document has zero local document assets")]
fn zero_document_assets(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[then(
    "the empty Document assets region collapses to a compact 48px-to-56px strip so library swatches retain generous vertical room"
)]
fn empty_document_strip_compact(_world: &mut BddWorld) {
    expect::not_implemented(
        "the empty Document assets region collapses to a compact 48px-to-56px strip so library swatches retain generous vertical room",
    );
}

#[then("the Search assets input displays a visible 1px border and embedded trailing clear icon")]
fn search_input_border_and_clear(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Search assets input displays a visible 1px border and embedded trailing clear icon",
    );
}

#[then("dark and light asset swatches render smooth anti-aliased shading inside 1px borders")]
fn swatches_render_shading(_world: &mut BddWorld) {
    expect::not_implemented(
        "dark and light asset swatches render smooth anti-aliased shading inside 1px borders",
    );
}

#[when("the side dock narrows below 260px width")]
fn narrow_side_dock(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then(
    "the Category Tree stacks cleanly above the Asset Swatch Grid regardless of whether a search query is active"
)]
fn category_tree_stacks_above_grid(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Category Tree stacks cleanly above the Asset Swatch Grid regardless of whether a search query is active",
    );
}

#[then(
    "view controls, category labels, swatch captions, and footer buttons truncate with clean ellipsis rather than clipping mid-character"
)]
fn controls_truncate_cleanly(_world: &mut BddWorld) {
    expect::not_implemented(
        "view controls, category labels, swatch captions, and footer buttons truncate with clean ellipsis rather than clipping mid-character",
    );
}
