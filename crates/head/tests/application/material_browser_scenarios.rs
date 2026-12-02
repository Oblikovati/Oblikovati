// SPDX-License-Identifier: GPL-2.0-only
//! Drive the published Material Browser feature through its native window.
use super::{ApplicationWorld, asset_browser_shared as shared, diagnostics};
use cucumber::{given, then, when};
use oblikovati_api::contract::{Appearance, Material};

const TITLE: &str = "Material Browser";
const SEARCH: &str = "aluminum";
const MATERIAL: &str = "aluminum-6061";
const ROW: &str = "Aluminum6061";
const ASSIGN: &str = "Assign to Selection";

#[given("the Material Browser is open")]
fn browser_open(world: &mut ApplicationWorld) {
    shared::open_browser(world);
}

#[given("the user opens the Material Browser and selects the built-in material library")]
fn open_and_select_builtin(world: &mut ApplicationWorld) {
    shared::open_tool(world, TITLE);
    shared::select_library(world, TITLE, "Built-in");
}

#[then("the upper document region lists materials with Name and Category columns")]
fn document_columns(world: &mut ApplicationWorld) {
    table_headers(world, true, &["Name", "Category"]);
}

#[then("the lower region shows the selected library, category tree and material list")]
fn library_list(world: &mut ApplicationWorld) {
    shared::library_assets(world);
    table_headers(world, false, &["Name", "Category"]);
}

#[given(expr = "the document has no material matching {string}")]
fn no_document_match(world: &mut ApplicationWorld, query: String) {
    let browser = world.state().browser.unwrap();
    let lower = query.to_lowercase();
    assert!(
        !browser
            .materials
            .iter()
            .any(|row| row.document && row.name.to_lowercase().contains(&lower))
    );
}

#[given("the active library contains matching aluminum materials")]
#[given("the selected library contains an aluminum material not yet in the document")]
fn aluminum_in_library(world: &mut ApplicationWorld) {
    let browser = world.state().browser.unwrap();
    let row = browser
        .materials
        .iter()
        .find(|row| row.id == MATERIAL)
        .unwrap();
    assert!(row.library.is_some() && !row.document);
}

#[given(expr = "the selected library contains {string} which is not yet in the document")]
fn named_material_in_library(world: &mut ApplicationWorld, name: String) {
    let browser = world.state().browser.unwrap();
    let row = browser
        .materials
        .iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("expected material {name:?} in library"));
    assert!(row.library.is_some() && !row.document);
}

#[given(expr = "the user searches the built-in material library for {string}")]
fn given_search_builtin(world: &mut ApplicationWorld, query: String) {
    search_in_browser(world, TITLE, &query);
}

#[when(expr = "I search for {string}")]
fn search(world: &mut ApplicationWorld, query: String) {
    search_in_browser(world, scenario_browser_title(world), &query);
}

pub(super) fn search_in_browser(world: &mut ApplicationWorld, title: &str, query: &str) {
    let at = world.run_in_window(title, "Searchassets").center();
    world.click(diagnostics::pointer_pixels(at));
    world.type_text(query);
    world.pump(Vec::new());
}

#[then("the document region reports no document match")]
fn no_results(world: &mut ApplicationWorld) {
    world.run_in_window(scenario_browser_title(world), "Nomatchingdocumentassets");
}

#[then("the library region lists matching materials with Name, Library and Category columns")]
fn search_results(world: &mut ApplicationWorld) {
    table_headers(world, false, &["Name", "Library", "Category"]);
    material_row(world, false, ROW);
}

#[given("the user selects the part in the model browser")]
#[given("the part is selected in the model browser")]
fn select_part(world: &mut ApplicationWorld) {
    if world.state().browser.is_some_and(|b| b.root_selected) && world.observed_view.is_some() {
        return;
    }
    world.click_text("Tools");
    let capture = super::capture_framebuffer(&mut world.app().window.native);
    let point =
        super::solid_visibility::visible_fixture_point(&capture, &diagnostics::window_occlusions())
            .or_else(|| {
                let [lo, hi] = world
                    .app()
                    .window
                    .native
                    .view
                    .visible_presentation_bounds()
                    .ok()
                    .flatten()?;
                let mid = std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5);
                world.app().window.native.view.model_pixel(mid).ok()
            })
            .expect("expected a visible solid before assigning aluminum");
    world.observed_view = Some(point);
    let root = format!("{}<Primary>", world.state().browser.unwrap().name);
    world.click(diagnostics::pointer_pixels(
        world.run_in_window("Model", &root).center(),
    ));
    assert!(world.state().browser.unwrap().root_selected);
    world.workspace_color = Some(world.pixel_at(point.map(|axis| axis as usize)));
}

#[when("I open that library material's context menu")]
fn open_assignment_menu(world: &mut ApplicationWorld) {
    search(world, SEARCH.into());
    open_row_context_menu(world, ROW);
}

#[when(expr = "I open the context menu for the library material {string}")]
fn open_named_assignment_menu(world: &mut ApplicationWorld, name: String) {
    let prefix = super::world::squeezed(&name);
    let key = if prefix.len() > 12 {
        &prefix[..12]
    } else {
        prefix.as_str()
    };
    open_row_context_menu(world, key);
}

fn open_row_context_menu(world: &mut ApplicationWorld, prefix: &str) {
    let point = diagnostics::pointer_pixels(material_row(world, false, prefix).center());
    #[cfg(target_os = "linux")]
    super::desktop_input::right_click(world, point);
    #[cfg(not(target_os = "linux"))]
    world.right_click(point);
}

#[then("Assign to Selection is available")]
fn assign_is_enabled(world: &mut ApplicationWorld) {
    assert!(world.frame.is_popup_row(world.run(ASSIGN)));
    assert!(world.run_is_enabled(ASSIGN));
}

#[then("the menu includes Rename, Delete and Add to")]
fn menu_entries(world: &mut ApplicationWorld) {
    for item in ["Rename", "Delete", "Add to"] {
        assert!(world.frame.is_popup_row(world.run(item)));
    }
}

#[when("I choose Assign to Selection")]
fn assign(world: &mut ApplicationWorld) {
    world.click_text(ASSIGN);
    world.pump(Vec::new());
}

#[then("the material appears in the document materials results")]
fn document_result(world: &mut ApplicationWorld) {
    material_row(world, true, ROW);
    material_row(world, false, ROW);
}

#[then("the top material selector shows the assigned material")]
fn top_material(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().browser.unwrap().part_material.as_deref(),
        Some(MATERIAL)
    );
    let caption = world.run_in_window("##application-ribbon", "Material");
    assert!(world.frame.runs.iter().any(|run| {
        run.text.starts_with(ROW)
            && run.center()[0] > caption.center()[0]
            && (run.center()[1] - caption.center()[1]).abs() < 4.
    }));
}

#[then("the top appearance selector and rendered solid reflect the assignment")]
fn top_appearance_and_solid(world: &mut ApplicationWorld) {
    let catalog = oblikovati_persistence::assets::load_builtin_catalog().unwrap();
    let material = catalog.materials().get(MATERIAL).unwrap();
    let appearance = catalog
        .appearances()
        .get(&material.appearance_id())
        .unwrap();
    let name = super::world::squeezed(&appearance.display_name());
    world.run_in_window("##application-ribbon", &name);
    let color = appearance.base().color;
    let submitted = &world.app().window.scene_colors;
    assert!(!submitted.is_empty());
    assert!(
        submitted
            .iter()
            .all(|rgba| *rgba == [color.r, color.g, color.b, 1.])
    );
    let point = world.observed_view.unwrap().map(|axis| axis as usize);
    assert_ne!(world.pixel_at(point), world.workspace_color.unwrap());
}

#[then("the browser remains open")]
fn remains_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(scenario_browser_title(world)).is_some());
}

fn scenario_browser_title(world: &ApplicationWorld) -> &'static str {
    shared::active_browser_title(world)
}

#[when("I open the document materials display menu")]
fn open_document_menu(world: &mut ApplicationWorld) {
    shared::document_display(world);
}

#[then("it offers sorting by Name, Material Color and Category")]
fn material_sort_choices(world: &mut ApplicationWorld) {
    shared::inspect_options(world, "Name", &["Name", "Material Color", "Category"]);
}

#[then("it offers thumbnail sizes 16, 24, 32, 64 and 256 pixels")]
fn thumbnail_sizes(world: &mut ApplicationWorld) {
    let default = if scenario_browser_title(world) == TITLE {
        "16 px"
    } else {
        "64 px"
    };
    shared::inspect_options(
        world,
        default,
        &["16 px", "24 px", "32 px", "64 px", "256 px"],
    );
}

fn table_headers(world: &ApplicationWorld, document: bool, headers: &[&str]) {
    let rows: Vec<_> = region(world, document).collect();
    let name = rows
        .iter()
        .find(|row| row.text == "Name")
        .expect("expected the Name column");
    for header in headers {
        assert!(
            rows.iter()
                .any(|row| row.text == *header && (row.center()[1] - name.center()[1]).abs() < 2.),
            "expected {header}: {}",
            world.window_text(TITLE)
        );
    }
}

fn material_row<'a>(
    world: &'a ApplicationWorld,
    document: bool,
    prefix: &str,
) -> &'a diagnostics::RenderedRun {
    region(world, document)
        .find(|run| run.text.starts_with(prefix))
        .unwrap_or_else(|| {
            panic!(
                "expected {prefix} in {} (document={document})",
                world.window_text(TITLE)
            )
        })
}

fn region(
    world: &ApplicationWorld,
    document: bool,
) -> impl Iterator<Item = &diagnostics::RenderedRun> {
    let (position, size) = diagnostics::window_geometry(TITLE).unwrap();
    let heading = shared::label_in(world, TITLE, "Documentassets").center()[1];
    let library = shared::library_boundary_y(world, TITLE);
    let footer = world.run_in_window(TITLE, "Assigntopart").center()[1];
    let (top, bottom) = if document {
        (heading, library)
    } else {
        (library, footer)
    };
    world.frame.runs.iter().filter(move |run| {
        let [x, y] = run.center();
        x >= position[0] && x <= position[0] + size[0] && y > top && y < bottom
    })
}
