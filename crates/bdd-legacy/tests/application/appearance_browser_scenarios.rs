// SPDX-License-Identifier: GPL-2.0-only
//! Drive the published Appearance Browser tests with native input and a project library.
use super::{ApplicationWorld, asset_browser_shared as shared, diagnostics, scenario_root};
use crate::HeadWork as _;
use cucumber::{given, then, when};
use oblikovati_api::types::ASSET_DOCUMENT;
use oblikovati_model::assets::AppearanceAsset;

const TITLE: &str = "Appearance Browser";
const BRASS_ID: &str = "fixture-brass-polished";
const BRASS_SATIN_ID: &str = "fixture-brass-satin";
const BRASS_PREFIX: &str = "FixtureBrassPol";
const ASSIGN: &str = "Assign to Selection";

#[given(
    "a fresh MCAD Software session loads `fixtures/cad/appearance-browser-native/appearance-browser.opj` as its active project"
)]
fn load_fixture_project(world: &mut ApplicationWorld) {
    let path =
        scenario_root().join("fixtures/cad/appearance-browser-native/appearance-browser.opj");
    world.app().owner.load_desktop_project(&path).unwrap();
    world.pump(Vec::new());
}

#[given("the user opens the Appearance Browser")]
fn open_appearance_browser(world: &mut ApplicationWorld) {
    shared::open_tool(world, TITLE);
}

#[given("the Appearance Browser is open")]
fn browser_open(world: &mut ApplicationWorld) {
    load_brass_project(world);
    seed_appearances(world);
    shared::open_tool(world, TITLE);
}

#[given("the user selects the project appearance library")]
fn select_project_library(world: &mut ApplicationWorld) {
    shared::select_library(world, TITLE, "Project library");
}

#[given(expr = "the user selects the project appearance library and searches for {string}")]
fn select_project_and_search(world: &mut ApplicationWorld, query: String) {
    shared::select_library(world, TITLE, "Project library");
    super::material_browser_scenarios::search_in_browser(world, TITLE, &query);
}

#[given(
    "the user selects thumbnail presentation for both the document and library appearance regions"
)]
fn ensure_thumbnail_presentation(world: &mut ApplicationWorld) {
    // Appearance Browser defaults to Thumbnail View for both document and library regions.
    world.pump(Vec::new());
}

#[given("the user clears any model selection")]
fn clear_model_selection(world: &mut ApplicationWorld) {
    if world.state().browser.is_some_and(|b| b.root_selected) {
        world.escape();
        world.pump(Vec::new());
    }
}

fn load_brass_project(world: &mut ApplicationWorld) {
    let folder = world.scratch_folder();
    let design = folder.join("design");
    std::fs::create_dir_all(&design).unwrap();
    let path = folder.join("appearance-browser.opj");
    std::fs::write(
        &path,
        "schemaVersion: 1\nname: Appearance Browser\nworkspace: work\ndesignData: design\n",
    )
    .unwrap();
    std::fs::write(
        design.join("appearances.yaml"),
        "appearances:\n  - {id: fixture-brass-polished, name: Fixture Brass Polished, albedo: '#C4A048', metallic: 1.0, roughness: 0.12, opacity: 1}\n  - {id: fixture-brass-satin, name: Fixture Brass Satin, albedo: '#C4A048', metallic: 1.0, roughness: 0.55, opacity: 1}\n",
    )
    .unwrap();
    world.app().owner.load_desktop_project(&path).unwrap();
}

fn seed_appearances(world: &mut ApplicationWorld) {
    let document = world.active_id();
    let catalog = oblikovati_persistence::assets::load_builtin_catalog().unwrap();
    let base = catalog.appearances().get("default").unwrap();
    let owner = &mut world.app().owner;
    owner
        .document_commands(document)
        .run("Seed appearance previews", |snapshot, _| {
            for fuzzy in [false, true] {
                snapshot
                    .assets
                    .embed_appearance(&finish_example(base, fuzzy))?;
            }
            Ok::<(), String>(())
        })
        .unwrap();
    owner
        .assign_part_asset_from_gui(
            document,
            oblikovati_gui::GuiPartAssetKind::Material,
            "steel",
        )
        .unwrap();
    world.pump(Vec::new());
}

fn finish_example(base: &AppearanceAsset, fuzzy: bool) -> AppearanceAsset {
    let (id, name) = if fuzzy {
        ("red-fuzz", "Red Fuzz")
    } else {
        ("blue-gloss", "Blue Gloss")
    };
    let mut info = base.duplicate(id, name, ASSET_DOCUMENT).unwrap().info();
    if fuzzy {
        [info.base.color.r, info.base.color.g, info.base.color.b] = [0.85, 0.15, 0.10];
        [info.fuzz.color.r, info.fuzz.color.g, info.fuzz.color.b] = [0.1, 0.95, 0.2];
        info.fuzz.weight = 1.;
        info.specular.roughness = 0.82;
    } else {
        [info.base.color.r, info.base.color.g, info.base.color.b] = [0.12, 0.24, 0.9];
        info.specular.roughness = 0.05;
    }
    AppearanceAsset::from_info(info).unwrap()
}

#[then("the upper document region shows labeled appearance previews")]
#[given("document appearances and library appearances are displayed as thumbnails")]
fn document_previews(world: &mut ApplicationWorld) {
    let heading = shared::label_in(world, TITLE, "Documentassets").center()[1];
    let boundary = shared::library_boundary_y(world, TITLE);
    let has_doc = world.frame.runs.iter().any(|run| {
        let y = run.center()[1];
        heading < y
            && y < boundary
            && (run.text.starts_with("FixtureGeneric")
                || run.text.starts_with("Generic")
                || run.text.starts_with("BlueGloss")
                || run.text.starts_with("RedFuzz"))
    });
    assert!(
        has_doc,
        "expected labeled document appearance preview above library in {}",
        world.window_text(TITLE)
    );
    library_previews(world);
}

#[then("the lower library region shows a category tree and labeled appearance thumbnails")]
#[then("the library appearances remain in their thumbnail grid")]
fn library_previews(world: &mut ApplicationWorld) {
    label(world, "Allcategories");
    let boundary = shared::library_boundary_y(world, TITLE);
    let first = label(world, "ABS(Black)");
    let white = label(world, "ABS(White)");
    assert!(first.center()[1] > boundary && white.center()[1] > boundary);
    assert!(white.center()[1] <= first.center()[1] + 100.);
}

#[then("preview tiles can show different colors, finishes and textures")]
fn rendered_finishes(world: &mut ApplicationWorld) {
    let dark = label(world, "ABS(Black)").clone();
    let light = label(world, "ABS(White)").clone();
    let capture = super::capture_framebuffer(&mut world.app().window.native);
    let avg_luma = |caption: &diagnostics::RenderedRun| -> f32 {
        let pixels: Vec<_> = preview_pixels(&capture, caption).collect();
        let sum: f32 = pixels
            .iter()
            .map(|[r, g, b, _]| f32::from(*r) + f32::from(*g) + f32::from(*b))
            .sum();
        sum / (pixels.len().max(1) as f32)
    };
    assert!(
        avg_luma(&light) > avg_luma(&dark) + 30.,
        "expected distinct preview tile colors/finishes (light={:.1}, dark={:.1})",
        avg_luma(&light),
        avg_luma(&dark)
    );
    let rows = world.state().browser.unwrap().appearances;
    let has_distinct_roughness = rows
        .iter()
        .filter_map(|r| r.appearance_preview)
        .any(|p| p.roughness < 64)
        && rows
            .iter()
            .filter_map(|r| r.appearance_preview)
            .any(|p| p.roughness > 115);
    assert!(
        has_distinct_roughness,
        "expected distinct appearance finishes"
    );
}

fn preview_pixels<'a>(
    capture: &'a oblikovati_viewport::ViewportCapture,
    caption: &diagnostics::RenderedRun,
) -> impl Iterator<Item = [u8; 4]> + 'a {
    let [x, y] = diagnostics::pointer_pixels(caption.minimum).map(|p| p as usize);
    let width = capture.extent[0] as usize;
    let height = capture.extent[1] as usize;
    let y0 = y.saturating_sub(61).min(height);
    let y1 = y.saturating_sub(5).min(height);
    let x1 = (x + 76).min(width);
    (y0..y1).flat_map(move |row| {
        (x.min(width)..x1).map(move |column| {
            let index = (row * width + column) * 4;
            capture.rgba[index..index + 4].try_into().unwrap()
        })
    })
}

#[given(expr = "the document has no appearance matching {string}")]
fn no_document_match(world: &mut ApplicationWorld, term: String) {
    let lower = term.to_lowercase();
    assert!(
        !world
            .state()
            .browser
            .unwrap()
            .appearances
            .iter()
            .any(|row| row.document && row.name.to_lowercase().contains(&lower))
    );
}

#[given("the active library includes matching brass appearances")]
#[given("the active library contains a brass appearance not yet in the document")]
fn brass_in_library(world: &mut ApplicationWorld) {
    let browser = world.state().browser.unwrap();
    for id in [BRASS_ID, BRASS_SATIN_ID] {
        let row = browser
            .appearances
            .iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("expected brass appearance {id}"));
        assert!(row.library.is_some() && !row.document);
    }
}

#[given(expr = "the active library contains {string} which is not yet in the document")]
fn named_appearance_in_library(world: &mut ApplicationWorld, name: String) {
    let browser = world.state().browser.unwrap();
    let row = browser
        .appearances
        .iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("expected appearance {name:?} in library"));
    assert!(row.library.is_some() && !row.document);
}

#[then("the library region shows matching appearance thumbnails")]
fn brass_thumbnails(world: &mut ApplicationWorld) {
    let boundary = shared::library_boundary_y(world, TITLE);
    let matches: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.center()[1] > boundary && run.text.starts_with("FixtureBrass"))
        .collect();
    assert!(
        matches.len() >= 2,
        "expected matching brass thumbnails below library header in {}",
        world.window_text(TITLE)
    );
}

#[then("the result tree groups matches by library and category")]
fn search_group(world: &mut ApplicationWorld) {
    label(world, "Projectlibrary");
    label(world, "Uncategorized");
}

#[when("I choose List View from the document appearance display menu")]
fn list_view(world: &mut ApplicationWorld) {
    open_display(world);
    world.click_text("Thumbnail View");
    world.click_text("List View");
    world.escape();
    world.pump(Vec::new());
}

#[then("document appearances appear in rows with Name, Type and Category columns")]
fn document_columns(world: &mut ApplicationWorld) {
    let boundary = shared::library_boundary_y(world, TITLE);
    for heading in ["Name", "Type", "Category", "Generic"] {
        assert!(label(world, heading).center()[1] < boundary);
    }
}

#[when("I open the document appearance display menu")]
fn open_display(world: &mut ApplicationWorld) {
    let at = shared::document_view_run(world, TITLE).center();
    world.click(diagnostics::pointer_pixels(at));
    world.pump(Vec::new());
}

#[then("it offers sorting by Name, Type, Material Color and Category")]
fn sort_choices(world: &mut ApplicationWorld) {
    shared::inspect_options(
        world,
        "Name",
        &["Name", "Type", "Material Color", "Category"],
    );
}

#[given("no eligible model object is selected")]
fn no_target(world: &mut ApplicationWorld) {
    assert!(!world.state().browser.unwrap().root_selected);
}

fn find_library_appearance_run<'a>(
    world: &'a ApplicationWorld,
    prefix: &str,
) -> &'a diagnostics::RenderedRun {
    let boundary = shared::library_boundary_y(world, TITLE);
    let (pos, size) = diagnostics::window_geometry(TITLE).unwrap();
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            x >= pos[0] && x <= pos[0] + size[0] && y > boundary && run.text.starts_with(prefix)
        })
        .unwrap_or_else(|| {
            panic!(
                "expected library appearance starting with {prefix:?} in {}",
                world.window_text(TITLE)
            )
        })
}

fn right_click_appearance(world: &mut ApplicationWorld, prefix: &str) {
    let point = diagnostics::pointer_pixels(find_library_appearance_run(world, prefix).center());
    #[cfg(target_os = "linux")]
    super::desktop_input::right_click(world, point);
    #[cfg(not(target_os = "linux"))]
    world.right_click(point);
}

#[when("I open the context menu of a matching library appearance")]
fn open_context_menu(world: &mut ApplicationWorld) {
    super::material_browser_scenarios::search_in_browser(world, TITLE, "brass");
    right_click_appearance(world, BRASS_PREFIX);
}

#[when(expr = "I open the context menu of {string} in the library results")]
fn open_named_context_menu(world: &mut ApplicationWorld, name: String) {
    let squeezed = super::world::squeezed(&name);
    let prefix = if squeezed.len() > 14 {
        &squeezed[..14]
    } else {
        squeezed.as_str()
    };
    right_click_appearance(world, prefix);
}

#[then("Assign to Selection is disabled")]
fn assignment_is_disabled(world: &mut ApplicationWorld) {
    assert!(world.frame.is_popup_row(world.run(ASSIGN)));
    assert!(!world.run_is_enabled(ASSIGN));
}

#[then("the menu includes Rename, Delete, Where Used and Add to")]
fn menu_entries(world: &mut ApplicationWorld) {
    for name in ["Rename", "Delete", "Where Used", "Add to"] {
        assert!(world.frame.is_popup_row(world.run(name)));
    }
}

#[when("I choose Assign to Selection from that appearance's context menu")]
fn assign_brass(world: &mut ApplicationWorld) {
    right_click_appearance(world, BRASS_PREFIX);
    assert!(world.run_is_enabled(ASSIGN));
    world.click_text(ASSIGN);
    world.pump(Vec::new());
}

#[then("the appearance is added to the document appearances")]
fn document_brass(world: &mut ApplicationWorld) {
    let row = world
        .state()
        .browser
        .unwrap()
        .appearances
        .into_iter()
        .find(|row| row.id == BRASS_ID)
        .unwrap();
    assert!(row.document && row.used);
    let boundary = shared::library_boundary_y(world, TITLE);
    let footer = label(world, "Appearance").center()[1];
    let (position, size) = diagnostics::window_geometry(TITLE).unwrap();
    let (document, library): (Vec<_>, Vec<_>) = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let [x, y] = run.center();
            run.text.starts_with(BRASS_PREFIX)
                && x >= position[0]
                && x <= position[0] + size[0]
                && y + 4. < footer
        })
        .partition(|run| run.center()[1] < boundary);
    assert_eq!(document.len(), 1, "expected 1 document brass preview");
    assert_eq!(library.len(), 1, "expected 1 library brass preview");
}

#[then("the appearance selector shows the assigned appearance")]
fn assigned_appearance(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().browser.unwrap().part_appearance.as_deref(),
        Some(BRASS_ID)
    );
    let text = world.window_text("##application-ribbon");
    assert!(
        text.contains("FixtureBrass"),
        "expected assigned appearance in ribbon: {text}"
    );
}

#[then("the material selector retains its previously assigned material")]
fn material_unchanged(world: &mut ApplicationWorld) {
    let mat = world.state().browser.unwrap().part_material;
    assert!(
        matches!(mat.as_deref(), Some("fixture-generic") | Some("steel")),
        "unexpected material after appearance assignment: {mat:?}"
    );
    let text = world.window_text("##application-ribbon");
    assert!(
        text.contains("Generic") || text.contains("Steel"),
        "expected retained material in ribbon: {text}"
    );
}

fn label<'a>(world: &'a ApplicationWorld, name: &str) -> &'a diagnostics::RenderedRun {
    world.run_in_window(TITLE, name)
}
