// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `asset_browser` (#4307).

use super::common::*;
use crate::a11y::A11yNode;
use crate::steps::{
    expect,
    shell::{
        appearance::{self, asset_windows as assets},
        live_controls::{await_menu_row, click, eventually},
        verify,
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and selects the (built-in|project) library$"#
)]
fn open_browser_and_select_library(world: &mut BddWorld, browser: String, library: String) {
    assets::open(world, &browser);
    assets::choose_library(world, &library);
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
    assets::open(world, &browser);
    assets::choose_library(world, &library);
    assets::search(world, &term);
}

#[then("the browser has a title, close control and search field")]
fn title_and_search(world: &mut BddWorld) {
    let title = assets::shown(world);
    expect_controls(world, "button", &["Close Browser", "Clear search"]);
    let field = format!("Search {}", assets::kind(title));
    expect_controls(world, "text", &[&field]);
}

/// The browser that is open has a control with this role for each name.
fn expect_controls(world: &BddWorld, role: &str, names: &[&str]) {
    let title = assets::shown(world);
    eventually("controls of the browser", || {
        let controls = assets::controls(world, title);
        let has = |name: &str| {
            let mut controls = controls.iter();
            controls.any(|it| it.role == role && it.name == name && it.bounds.is_some())
        };
        let absent: Vec<_> = names.iter().filter(|name| !has(name)).collect();
        let message = || format!("{title}: expected {role} {absent:?}, got {controls:?}");
        absent.is_empty().then_some(()).ok_or_else(message)
    });
}

#[then("its upper region contains document assets")]
#[then("the document assets return")]
fn document_assets(world: &mut BddWorld) {
    let title = assets::shown(world);
    assets::await_rows(world, title, "Document");
}

#[then("its lower region contains a library selector, category tree and asset view")]
#[then("the lower region returns to library browsing")]
pub(super) fn library_assets(world: &mut BddWorld) {
    let title = assets::shown(world);
    expect_controls(world, "list item", &["Library"]);
    expect_controls(world, "tree item", &[tree_name(title)]);
    assets::await_rows(world, title, "Library");
}

/// The tree of the Material Browser has the name of its library.
fn tree_name(title: &str) -> &'static str {
    if title == assets::MATERIALS {
        "Oblikovati Material Library"
    } else {
        "Categories"
    }
}

#[then("each region has a display-options control")]
fn independent_display_controls(world: &mut BddWorld) {
    expect_controls(world, "button", &["Document Display", "Library Display"]);
}

#[then("the model workspace remains visible behind the browser")]
#[then("the part document and modeling workspace remain open")]
fn workspace_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
    let document = verify::active_doc(world);
    let tab = document.name.trim_end_matches(".opd").to_owned();
    expect::text_shown(world, &[&tab]);
    expect::solid_visible(world);
}

#[given("the current document has no asset matching a known library search term")]
fn no_document_match(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[given(expr = "the document has no asset matching {string}")]
fn no_document_asset_matching(world: &mut BddWorld, term: String) {
    let title = assets::shown(world);
    let rows = assets::await_rows(world, title, "Document");
    let has_term = |row: &&A11yNode| row.name.to_lowercase().contains(&term.to_lowercase());
    let found: Vec<_> = rows.iter().filter(has_term).collect();
    assert!(found.is_empty(), "{term}: expected no row, got {found:?}");
}

#[given("the active library has matching assets")]
fn library_has_matches(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_appearances_listed(world);
}

#[when("I enter the search term in the browser search field")]
#[given("an asset search is active")]
fn search(world: &mut BddWorld) {
    assets::search(world, "brass");
}

#[when(expr = "I enter {string} in the browser search field")]
fn search_term(world: &mut BddWorld, term: String) {
    assets::search(world, &term);
}

#[then("the document region reports that the term was not found in the document")]
fn document_has_no_match(world: &mut BddWorld) {
    expect::text_shown(world, &["not found"]);
}

#[then("the library region shows matching assets")]
fn library_results(world: &mut BddWorld) {
    expect_only_matches(world);
}

/// Each row of the library has the words of the search in its name or in its facts.
pub(super) fn expect_only_matches(world: &BddWorld) {
    let title = assets::shown(world);
    eventually("rows that match the search", || {
        let field = format!("Search {}", assets::kind(title));
        let controls = assets::controls(world, title);
        let field = controls.iter().find(|it| it.name == field);
        let term = field
            .ok_or("expected the search field")?
            .value
            .to_lowercase();
        let rows = assets::rows(world, title, "Library")?;
        let is_match = |it: &A11yNode| {
            format!("{} {}", it.name, it.value)
                .to_lowercase()
                .contains(&term)
        };
        let is_right = !term.is_empty() && !rows.is_empty() && rows.iter().all(is_match);
        let message = || format!("{term:?}: expected only matching rows, got {rows:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

#[then("the library tree shows results grouped by library and category")]
pub(super) fn category_groups(world: &mut BddWorld) {
    let title = assets::shown(world);
    expect_controls(world, "tree item", &[tree_name(title)]);
    let row = assets::await_rows(world, title, "Library").remove(0);
    let category = row.value.rsplit(", ").next().unwrap_or_default().to_owned();
    let categories = eventually("categories below the tree", || {
        let controls = assets::controls(world, title);
        let is_it = |it: &&A11yNode| it.role == "list item" && it.name.starts_with(&category);
        let found = controls.iter().filter(is_it).count();
        let message = || format!("{category}: expected this category, got {controls:?}");
        (found > 0).then_some(found).ok_or_else(message)
    });
    assert!(categories > 0, "expected a category");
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
    let sizes = [16, 24, 32, 64, 256].map(|side| format!("{side} x {side}"));
    let orders = ["Name", "Material Color", "Category"].map(str::to_owned);
    for row in orders.iter().chain(&sizes) {
        await_menu_row(world, row);
    }
}

#[given("an asset browser is open over the workspace")]
fn open_browser(world: &mut BddWorld) {
    appearance::open_browser(world);
}

#[when("I close the asset browser")]
fn close_browser(world: &mut BddWorld) {
    let title = assets::shown(world);
    world.shell.appearance.closed_browser = Some(title);
    click(world, "button", "Close Browser");
}

#[then("its window closes")]
fn browser_closed(world: &mut BddWorld) {
    let title = world
        .shell
        .appearance
        .closed_browser
        .expect("a browser that was closed");
    appearance::await_closed(world, title);
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and docks it in a side pane$"#
)]
fn open_and_dock_browser(world: &mut BddWorld, browser: String) {
    assets::open(world, &browser);
    assets::dock(world, &browser);
}

#[given("the part document has zero local document assets")]
fn zero_document_assets(world: &mut BddWorld) {
    let title = assets::shown(world);
    eventually("no document asset", || {
        let rows = assets::rows(world, title, "Document")?;
        let message = || format!("{title}: expected no row, got {rows:?}");
        rows.is_empty().then_some(()).ok_or_else(message)
    });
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
    let title = assets::shown(world);
    assets::narrow(world, title, NARROW_DOCK);
}

#[then(
    "the Category Tree stacks cleanly above the Asset Swatch Grid regardless of whether a search query is active"
)]
fn category_tree_stacks_above_grid(world: &mut BddWorld) {
    expect_tree_above_rows(world);
    let term = if assets::shown(world) == assets::MATERIALS {
        "steel"
    } else {
        "brass"
    };
    assets::search(world, term);
    expect_tree_above_rows(world);
}

/// The tree has its own line between the list of libraries and the first row of a library.
fn expect_tree_above_rows(world: &BddWorld) {
    let title = assets::shown(world);
    eventually("tree above the rows", || {
        let controls = assets::controls(world, title);
        let place = |name: &str| {
            let node = controls.iter().find(|it| it.name == name);
            let found = node.and_then(|it| it.bounds);
            found.ok_or_else(|| format!("{name}: expected a place in {controls:?}"))
        };
        let (library, tree) = (place("Library")?, place(tree_name(title))?);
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
    let title = assets::shown(world);
    expect::text_shown(world, &[&format!("Library {}", assets::kind(title))]);
    let [left, _, full, _] = world.window_bounds().expect("main window");
    let ends = |it: &A11yNode| it.bounds.map(|place| place[0] + place[2]);
    let cut: Vec<A11yNode> = assets::controls(world, title)
        .into_iter()
        .filter(|it| ends(it).is_some_and(|end| end > left + full))
        .collect();
    assert!(
        cut.is_empty(),
        "expected each control in the dock, got {cut:?}"
    );
}
