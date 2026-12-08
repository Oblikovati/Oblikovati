// SPDX-License-Identifier: GPL-2.0-only
//! Exercise shared asset browser controls in a native Part workspace.
use super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};

#[path = "asset_browser_narrow.rs"]
mod narrow;

pub(super) const TITLE: &str = "Material Browser";
pub(super) const APPEARANCE_TITLE: &str = "Appearance Browser";
const SEARCH: &str = "Searchassets";
const TERM: &str = "aluminum";

pub(super) use narrow::open_browser;

pub(super) fn active_browser_title(world: &ApplicationWorld) -> &'static str {
    let app_open = diagnostics::window_geometry(APPEARANCE_TITLE).is_some();
    let mat_open = diagnostics::window_geometry(TITLE).is_some();
    if app_open && mat_open {
        if world
            .window_text(APPEARANCE_TITLE)
            .contains("Createappearance")
        {
            return APPEARANCE_TITLE;
        }
        return TITLE;
    }
    if app_open {
        APPEARANCE_TITLE
    } else if mat_open {
        TITLE
    } else if world
        .scenario_feature_path
        .as_deref()
        .and_then(std::path::Path::file_stem)
        .is_some_and(|stem| stem == "appearance-browser")
    {
        APPEARANCE_TITLE
    } else {
        TITLE
    }
}

pub(super) fn label_in<'a>(
    world: &'a ApplicationWorld,
    title: &str,
    name: &str,
) -> &'a diagnostics::RenderedRun {
    world.run_in_window(title, name)
}

pub(super) fn find_label_in<'a>(
    world: &'a ApplicationWorld,
    title: &str,
    name: &str,
) -> Option<&'a diagnostics::RenderedRun> {
    let (position, size) = diagnostics::window_geometry(title)?;
    let needle = super::world::squeezed(name);
    world.frame.runs.iter().find(|run| {
        let [x, y] = run.center();
        run.text == needle
            && x >= position[0]
            && x <= position[0] + size[0]
            && y >= position[1]
            && y <= position[1] + size[1]
    })
}

pub(super) fn find_clear_run<'a>(
    world: &'a ApplicationWorld,
    title: &str,
) -> Option<&'a diagnostics::RenderedRun> {
    find_label_in(world, title, "×").or_else(|| find_label_in(world, title, "Clear"))
}

pub(super) fn library_selector_run<'a>(
    world: &'a ApplicationWorld,
    title: &str,
) -> &'a diagnostics::RenderedRun {
    for candidate in ["Alllibraries", "Built-in", "Projectlibrary"] {
        if let Some(run) = find_label_in(world, title, candidate) {
            return run;
        }
    }
    panic!(
        "expected library selector in {title}: {}",
        world.window_text(title)
    );
}

pub(super) fn document_view_run<'a>(
    world: &'a ApplicationWorld,
    title: &str,
) -> &'a diagnostics::RenderedRun {
    if let Some(run) = find_label_in(world, title, "Documentview") {
        return run;
    }
    let doc_y = label_in(world, title, "Documentassets").center()[1];
    let (pos, size) = diagnostics::window_geometry(title).unwrap();
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            run.text == "View" && x >= pos[0] && x <= pos[0] + size[0] && (y - doc_y).abs() < 14.
        })
        .unwrap_or_else(|| panic!("expected document View button in {title}"))
}

pub(super) fn library_view_run<'a>(
    world: &'a ApplicationWorld,
    title: &str,
) -> &'a diagnostics::RenderedRun {
    if let Some(run) = find_label_in(world, title, "Libraryview") {
        return run;
    }
    let lib_y = library_selector_run(world, title).center()[1];
    let (pos, size) = diagnostics::window_geometry(title).unwrap();
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            run.text == "View" && x >= pos[0] && x <= pos[0] + size[0] && (y - lib_y).abs() < 14.
        })
        .unwrap_or_else(|| panic!("expected library View button in {title}"))
}

pub(super) fn library_boundary_y(world: &ApplicationWorld, title: &str) -> f32 {
    library_selector_run(world, title).center()[1]
}

pub(super) fn select_library(world: &mut ApplicationWorld, title: &str, library_label: &str) {
    let selector = library_selector_run(world, title).clone();
    if selector.text == super::world::squeezed(library_label) {
        return;
    }
    world.click(diagnostics::pointer_pixels(selector.center()));
    world.pump(Vec::new());
    world.click_text(library_label);
    world.pump(Vec::new());
}

pub(super) fn library_content_runs<'a>(
    world: &'a ApplicationWorld,
    title: &str,
) -> Vec<&'a diagnostics::RenderedRun> {
    let Some((pos, size)) = diagnostics::window_geometry(title) else {
        return Vec::new();
    };
    let top = library_boundary_y(world, title);
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let [x, y] = run.center();
            x >= pos[0] && x <= pos[0] + size[0] && y > top + 4. && y < pos[1] + size[1] - 32.
        })
        .collect()
}

pub(super) fn open_tool(world: &mut ApplicationWorld, title: &str) {
    if let Some((minimum, maximum)) = diagnostics::window_dock_tab_bounds(title) {
        world.click(diagnostics::pointer_pixels([
            (minimum[0] + maximum[0]) * 0.5,
            (minimum[1] + maximum[1]) * 0.5,
        ]));
    } else if diagnostics::window_geometry(title).is_none() {
        let button = super::quick_access_icons::standard_icon_center(title).unwrap();
        world.click(diagnostics::pointer_pixels(button));
    }
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry(title).is_some());
}

fn library_display_name(raw: &str) -> &'static str {
    if raw == "project" {
        "Project library"
    } else {
        "Built-in"
    }
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser) and selects the (built-in|project) library$"#
)]
fn open_browser_and_select_library(world: &mut ApplicationWorld, browser: String, library: String) {
    let title = if browser == APPEARANCE_TITLE {
        APPEARANCE_TITLE
    } else {
        TITLE
    };
    open_tool(world, title);
    select_library(world, title, library_display_name(&library));
}

#[given(
    regex = r#"^the user opens the (Material Browser|Appearance Browser), selects the (built-in|project) library and searches for "([^"]+)"$"#
)]
fn open_browser_select_and_search(
    world: &mut ApplicationWorld,
    browser: String,
    library: String,
    term: String,
) {
    open_browser_and_select_library(world, browser.clone(), library);
    let title = if browser == APPEARANCE_TITLE {
        APPEARANCE_TITLE
    } else {
        TITLE
    };
    super::material_browser_scenarios::search_in_browser(world, title, &term);
}

#[then("the browser has a title, close control and search field")]
fn title_and_search(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    assert!(diagnostics::window_geometry(title).is_some());
    label_in(world, title, SEARCH);
}

#[then("its upper region contains document assets")]
#[then("the document assets return")]
fn document_assets(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let heading = label_in(world, title, "Documentassets").center()[1];
    let library = library_boundary_y(world, title);
    let has_asset = world.frame.runs.iter().any(|run| {
        let y = run.center()[1];
        heading < y
            && y < library
            && (run.text.starts_with("FixtureGeneric")
                || run.text.starts_with("Generic")
                || run.text.starts_with("DocumentOak")
                || run.text.starts_with("Steel"))
    });
    assert!(
        has_asset,
        "expected document assets above library in {title}: {}",
        world.window_text(title)
    );
}

#[then("its lower region contains a library selector, category tree and asset view")]
#[then("the lower region returns to library browsing")]
pub(super) fn library_assets(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let _ = library_selector_run(world, title);
    let categories = label_in(world, title, "Allcategories").clone();
    let content = library_content_runs(world, title);
    assert!(
        content
            .iter()
            .any(|run| run.minimum[0] > categories.minimum[0]
                || run.minimum[1] > categories.maximum[1]),
        "expected library asset view in {title}: {}",
        world.window_text(title)
    );
}

#[then("each region has a display-options control")]
fn independent_display_controls(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let document = document_view_run(world, title);
    let library = library_view_run(world, title);
    assert!(document.center()[1] < library.center()[1]);
}

#[then("the model workspace remains visible behind the browser")]
#[then("the part document and modeling workspace remain open")]
fn workspace_visible(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Model").is_some());
    let bounds = world
        .app()
        .window
        .native
        .view
        .visible_presentation_bounds()
        .ok()
        .flatten()
        .expect("expected visible solid presentation in modeling workspace");
    let mid = std::array::from_fn(|i| (bounds[0][i] + bounds[1][i]) * 0.5);
    let pixel = world
        .app()
        .window
        .native
        .view
        .model_pixel(mid)
        .expect("expected projected solid center");
    let vp = world.viewport_bounds();
    assert!(
        pixel[0] >= vp[0] as i32
            && pixel[0] < (vp[0] + vp[2]) as i32
            && pixel[1] >= vp[1] as i32
            && pixel[1] < (vp[1] + vp[3]) as i32,
        "expected visible solid center {pixel:?} inside viewport {vp:?}"
    );
}

#[given("the current document has no asset matching a known library search term")]
fn no_document_match(world: &mut ApplicationWorld) {
    no_document_asset_matching(world, TERM.into());
}

#[given(expr = "the document has no asset matching {string}")]
fn no_document_asset_matching(world: &mut ApplicationWorld, term: String) {
    let browser = world.state().browser.unwrap();
    let query = term.to_lowercase();
    let title = active_browser_title(world);
    let matched = if title == APPEARANCE_TITLE {
        browser
            .appearances
            .iter()
            .any(|row| row.document && row.name.to_lowercase().contains(&query))
    } else {
        browser
            .materials
            .iter()
            .any(|row| row.document && row.name.to_lowercase().contains(&query))
    };
    assert!(!matched, "expected no document asset matching {term}");
}

#[given("the active library has matching assets")]
fn library_has_matches(world: &mut ApplicationWorld) {
    let rows = world.state().browser.unwrap().materials;
    assert!(
        rows.iter()
            .any(|row| row.library.is_some() && row.name.to_lowercase().contains(TERM))
    );
}

#[when("I enter the search term in the browser search field")]
#[given("an asset search is active")]
fn search(world: &mut ApplicationWorld) {
    search_term(world, TERM.into());
}

#[when(expr = "I enter {string} in the browser search field")]
fn search_term(world: &mut ApplicationWorld, term: String) {
    let title = active_browser_title(world);
    super::material_browser_scenarios::search_in_browser(world, title, &term);
}

#[then("the document region reports that the term was not found in the document")]
fn document_has_no_match(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    label_in(world, title, "Nomatchingdocumentassets");
}

#[then("the library region shows matching assets")]
fn library_results(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let boundary = library_boundary_y(world, title);
    assert!(
        world.frame.runs.iter().any(|run| {
            run.center()[1] > boundary
                && (run.text.starts_with("Aluminum")
                    || run.text.starts_with("FixtureBrass")
                    || run.text.starts_with("Brass"))
        }),
        "expected matching library assets in {title}: {}",
        world.window_text(title)
    );
}

#[then("the library tree shows results grouped by library and category")]
fn category_groups(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let rows = world.window_text(title);
    let ok = (rows.contains("Built-in") && rows.contains("Aluminum"))
        || (rows.contains("Projectlibrary") && rows.contains("Uncategorized"));
    assert!(ok, "expected grouped library tree in {title}: {rows}");
}

#[when("I clear the search field")]
fn clear_search(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let clear = find_clear_run(world, title)
        .unwrap_or_else(|| panic!("expected clear button in {title}"))
        .center();
    world.click(diagnostics::pointer_pixels(clear));
    world.pump(Vec::new());
    label_in(world, title, SEARCH);
}

#[when("I open the document region display menu")]
pub(super) fn document_display(world: &mut ApplicationWorld) {
    let title = active_browser_title(world);
    let at = document_view_run(world, title).center();
    world.click(diagnostics::pointer_pixels(at));
    world.pump(Vec::new());
}

pub(super) fn inspect_options(world: &mut ApplicationWorld, current: &str, expected: &[&str]) {
    world.click_text(current);
    world.pump(Vec::new());
    for label in expected {
        world.expect_text(label);
    }
    world.escape();
}

#[then("it offers Show All, Show Used and Show Unused")]
fn usage_choices(world: &mut ApplicationWorld) {
    inspect_options(world, "Show All", &["Show All", "Show Used", "Show Unused"]);
}

#[then("it offers Thumbnail View, List View and Text View")]
fn view_choices(world: &mut ApplicationWorld) {
    let current = if active_browser_title(world) == APPEARANCE_TITLE {
        "Thumbnail View"
    } else {
        "List View"
    };
    inspect_options(
        world,
        current,
        &["Thumbnail View", "List View", "Text View"],
    );
}

#[then("it offers Show All, Show Used, Show Unused, Thumbnail View, List View and Text View")]
fn usage_and_view_choices(world: &mut ApplicationWorld) {
    usage_choices(world);
    view_choices(world);
}

#[then("it offers sort and thumbnail-size choices")]
fn sort_and_size(world: &mut ApplicationWorld) {
    let is_appearance = active_browser_title(world) == APPEARANCE_TITLE;
    if is_appearance {
        inspect_options(
            world,
            "Name",
            &["Name", "Type", "Material Color", "Category"],
        );
        inspect_options(
            world,
            "64 px",
            &["16 px", "24 px", "32 px", "64 px", "256 px"],
        );
    } else {
        inspect_options(world, "Name", &["Name", "Material Color", "Category"]);
        inspect_options(
            world,
            "16 px",
            &["16 px", "24 px", "32 px", "64 px", "256 px"],
        );
    }
}
