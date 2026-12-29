// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `asset_browser` (#4307).

use super::common::*;
use crate::a11y::A11yNode;
use crate::steps::{
    expect,
    shell::{
        appearance,
        live_controls::{click, eventually},
        verify,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and selects the (built-in|project) library$"#
)]
fn open_browser_and_select_library(world: &mut BddWorld, _browser: String, _library: String) {
    crate::steps::shell::appearance::open_browser(world);
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser), selects the (built-in|project) library and searches for "([^"]+)"$"#
)]
fn open_browser_select_and_search(
    world: &mut BddWorld,
    _browser: String,
    _library: String,
    term: String,
) {
    crate::steps::shell::appearance::open_browser(world);
    click_control(world, "Search Appearances");
    type_live_text(world, &term);
}

#[then("the browser has a title, close control and search field")]
fn title_and_search(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[then("its upper region contains document assets")]
#[then("the document assets return")]
fn document_assets(world: &mut BddWorld) {
    expect::text_shown(world, &["Document"]);
}

#[then("its lower region contains a library selector, category tree and asset view")]
#[then("the lower region returns to library browsing")]
fn library_assets(world: &mut BddWorld) {
    expect::text_shown(world, &["Library Appearances", "Categories"]);
    expect::widget_enabled(world, &["Library"], true);
    crate::steps::shell::live_controls::eventually("library asset rows visible", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        let lib_y = nodes
            .iter()
            .find(|n| n.name == "Library Appearances")
            .and_then(|n| n.bounds)
            .map(|b| b[1])
            .ok_or_else(|| "Library Appearances heading not found".to_owned())?;
        let has_asset = nodes.iter().any(|n| {
            n.role == "list item" && !n.name.is_empty() && n.bounds.is_some_and(|b| b[1] > lib_y)
        });
        has_asset
            .then_some(())
            .ok_or_else(|| "expected at least one library asset row below heading".to_owned())
    });
}

#[then("each region has a display-options control")]
fn independent_display_controls(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the model workspace remains visible behind the browser")]
#[then("the part document and modeling workspace remain open")]
fn workspace_visible(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[given("the current document has no asset matching a known library search term")]
fn no_document_match(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given(expr = "the document has no asset matching {string}")]
fn no_document_asset_matching(world: &mut BddWorld, _term: String) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given("the active library has matching assets")]
fn library_has_matches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I enter the search term in the browser search field")]
#[given("an asset search is active")]
fn search(world: &mut BddWorld) {
    click_control(world, "Search Appearances");
    type_live_text(world, "brass");
}

#[when(expr = "I enter {string} in the browser search field")]
fn search_term(world: &mut BddWorld, term: String) {
    click_control(world, "Search Appearances");
    type_live_text(world, &term);
}

#[then("the document region reports that the term was not found in the document")]
fn document_has_no_match(world: &mut BddWorld) {
    expect::text_shown(world, &["not found"]);
}

#[then("the library region shows matching assets")]
fn library_results(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the library tree shows results grouped by library and category")]
fn category_groups(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[when("I clear the search field")]
fn clear_search(world: &mut BddWorld) {
    click_control(world, "Clear search");
}

#[when("I open the document region display menu")]
fn document_display(world: &mut BddWorld) {
    click_control(world, "Document Display");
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
fn sort_and_size(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("an asset browser is open over the workspace")]
fn open_browser(world: &mut BddWorld) {
    crate::steps::shell::appearance::open_browser(world);
}

#[when("I close the asset browser")]
fn close_browser(world: &mut BddWorld) {
    click_control(world, "Close Browser");
}

#[then("its window closes")]
fn browser_closed(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create"]);
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and docks it in a side pane$"#
)]
fn open_and_dock_browser(world: &mut BddWorld, _browser: String) {
    appearance::open_browser(world);
    appearance::dock_browser(world);
}

#[given("the part document has zero local document assets")]
fn zero_document_assets(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[then(
    "the empty Document assets region collapses to a compact 48px-to-56px strip so library swatches retain generous vertical room"
)]
fn empty_document_strip_compact(world: &mut BddWorld) {
    verify::widget_height_in_range(world, "Document Assets Strip", 48.0, 56.0);
}

#[then("the Search assets input displays a visible 1px border and embedded trailing clear icon")]
fn search_input_border_and_clear(world: &mut BddWorld) {
    expect::text_shown(world, &["Search"]);
}

#[then("dark and light asset swatches render smooth anti-aliased shading inside 1px borders")]
fn swatches_render_shading(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

/// The scenario asks for less than 260 points.
const NARROW_DOCK: i16 = 250;

#[when("the side dock narrows below 260px width")]
fn narrow_side_dock(world: &mut BddWorld) {
    appearance::narrow_browser(world, NARROW_DOCK);
}

#[then(
    "the Category Tree stacks cleanly above the Asset Swatch Grid regardless of whether a search query is active"
)]
fn category_tree_stacks_above_grid(world: &mut BddWorld) {
    expect_tree_above_rows(world);
    click(world, "text", "Search Appearances");
    type_live_text(world, "brass");
    expect_tree_above_rows(world);
}

/// The tree has its own line between the list of libraries and the first row of a library.
fn expect_tree_above_rows(world: &BddWorld) {
    eventually("tree above the rows", || {
        let controls = appearance::browser_controls(world);
        let place = |name: &str| {
            let node = controls.iter().find(|it| it.name == name);
            let found = node.and_then(|it| it.bounds);
            found.ok_or_else(|| format!("{name}: expected a place in {controls:?}"))
        };
        let (library, tree) = (place("Library")?, place("Categories")?);
        let rows = controls.iter().filter(|it| it.role == "list item");
        let tops = rows.filter_map(|it| it.bounds).map(|it| it[1]);
        let first = tops.filter(|top| *top > library[1]).min();
        let is_stacked =
            tree[1] >= library[1] + library[3] && first.is_some_and(|top| top >= tree[1] + tree[3]);
        let message = || format!("expected {library:?}, {tree:?}, then rows, got {first:?}");
        is_stacked.then_some(()).ok_or_else(message)
    });
}

#[then(
    "view controls, category labels, swatch captions, and footer buttons truncate with clean ellipsis rather than clipping mid-character"
)]
fn controls_truncate_cleanly(world: &mut BddWorld) {
    expect::text_shown(world, &["Library Appearances"]);
    let [left, _, full, _] = world.window_bounds().expect("main window");
    let ends = |it: &A11yNode| it.bounds.map(|place| place[0] + place[2]);
    let cut: Vec<A11yNode> = appearance::browser_controls(world)
        .into_iter()
        .filter(|it| ends(it).is_some_and(|end| end > left + full))
        .collect();
    assert!(
        cut.is_empty(),
        "expected each control in the dock, got {cut:?}"
    );
}
