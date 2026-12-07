// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `features/application/material-editor/material-editor.feature`.
use super::{ApplicationWorld, asset_browser_shared as shared, diagnostics, scenario_root};
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportPhysicalKey};

mod physical;

pub(super) const BROWSER: &str = "Material Browser";
pub(super) const EDITOR: &str = "###material-editor";
const FIXTURE: &str = "fixtures/cad/material-editor/solid-generic-appearance.opd";
const MATERIAL_ID: &str = "fixture-generic";

pub(super) fn click_point(world: &mut ApplicationWorld, logical: [f32; 2]) {
    let position = diagnostics::pointer_pixels(logical);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: Default::default(),
        }),
    ]);
    world.click(position);
    world.pump(Vec::new());
}

pub(super) fn click_in(world: &mut ApplicationWorld, window: &str, text: &str) {
    let center = world.run_in_window(window, text).center();
    click_point(world, center);
}

fn document_generic_row(world: &ApplicationWorld) -> &diagnostics::RenderedRun {
    let (position, size) = diagnostics::window_geometry(BROWSER).unwrap();
    let heading = world.run_in_window(BROWSER, "Documentassets").center()[1];
    let library = world.run_in_window(BROWSER, "Alllibraries").center()[1];
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            run.text == "Generic"
                && x >= position[0]
                && x <= position[0] + size[0]
                && y > heading
                && y < library
        })
        .unwrap_or_else(|| {
            panic!(
                "expected document material row 'Generic' in {}",
                world.window_text(BROWSER)
            )
        })
}

fn document_edit_button(world: &ApplicationWorld) -> &diagnostics::RenderedRun {
    let row = document_generic_row(world);
    let row_y = row.center()[1];
    let (position, size) = diagnostics::window_geometry(BROWSER).unwrap();
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let [x, y] = run.center();
            run.text == "Edit"
                && x >= position[0]
                && x <= position[0] + size[0]
                && (y - row_y).abs() < 8.
        })
        .unwrap_or_else(|| {
            panic!(
                "expected inline Edit control on Generic row in {}",
                world.window_text(BROWSER)
            )
        })
}

#[given(
    "a disposable copy of `fixtures/cad/material-editor/solid-generic-appearance.opd` is open in a fresh MCAD Software session"
)]
fn open_fixture_copy(world: &mut ApplicationWorld) {
    let source = scenario_root().join(FIXTURE);
    let copy = world.scratch_folder().join("solid-generic-appearance.opd");
    std::fs::copy(&source, &copy).unwrap_or_else(|error| {
        panic!("material-editor fixture {source:?}: expected readable part: {error}")
    });
    world.open_fixture(&copy);
}

#[given(expr = "the document material named {string} is assigned to the part")]
fn document_material_assigned(world: &mut ApplicationWorld, name: String) {
    let browser = world.state().browser.unwrap();
    assert_eq!(browser.part_material.as_deref(), Some(MATERIAL_ID));
    let material = browser
        .materials
        .iter()
        .find(|m| m.id == MATERIAL_ID)
        .expect("expected fixture-generic material in browser");
    assert!(material.document);
    assert_eq!(material.name, name);
}

#[given("the user opens the Material Browser")]
fn user_opens_material_browser(world: &mut ApplicationWorld) {
    shared::open_tool(world, BROWSER);
}

#[when("I select a document material row")]
fn select_document_material_row(world: &mut ApplicationWorld) {
    let center = document_generic_row(world).center();
    click_point(world, center);
}

#[then("an edit control appears on that row")]
fn edit_control_appears(world: &mut ApplicationWorld) {
    document_edit_button(world);
}

#[when("I activate its edit control")]
fn activate_edit_control(world: &mut ApplicationWorld) {
    let center = document_edit_button(world).center();
    click_point(world, center);
}

fn open_generic_editor(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(EDITOR).is_none() {
        select_document_material_row(world);
        activate_edit_control(world);
    }
    assert!(diagnostics::window_geometry(EDITOR).is_some());
}

#[then("a separate Material Editor opens titled with the material name")]
fn editor_opens_with_title(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDITOR).is_some());
    world.run_in_window(EDITOR, "MaterialEditor—Generic");
}

#[then("the Material Browser and modeling viewport remain visible")]
fn browser_and_viewport_visible(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(BROWSER).is_some());
    assert!(diagnostics::window_geometry("Model").is_some());
    assert!(!world.app().window.scene_colors.is_empty());
    let capture = super::capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    let [width, height] = capture.extent.map(|side| side as usize);
    let mut visible_viewport_pixels = 0usize;
    for y in (160..height.saturating_sub(40)).step_by(4) {
        for x in (20..width.saturating_sub(20)).step_by(4) {
            let occluded = windows.iter().any(|w| {
                let (fx, fy) = (x as f32, y as f32);
                fx >= w[0] && fx < w[2] && fy >= w[1] && fy < w[3]
            });
            if !occluded {
                visible_viewport_pixels += 1;
            }
        }
    }
    assert!(
        visible_viewport_pixels > 500,
        "expected modeling viewport to remain visible outside GUI windows"
    );
}

#[then("the editor offers Identity, Appearance and Physical tabs")]
fn editor_offers_tabs(world: &mut ApplicationWorld) {
    for tab in ["Identity", "Appearance", "Physical"] {
        world.run_in_window(EDITOR, tab);
    }
}

#[then("its bottom row offers OK, Cancel and Apply")]
fn editor_offers_bottom_buttons(world: &mut ApplicationWorld) {
    let ok = world.run_in_window(EDITOR, "OK").center()[1];
    let cancel = world.run_in_window(EDITOR, "Cancel").center()[1];
    let apply = world.run_in_window(EDITOR, "Apply").center()[1];
    assert!((ok - cancel).abs() < 4. && (ok - apply).abs() < 4.);
}

#[then("OK and Apply are disabled before changes")]
fn ok_apply_disabled_before_changes(world: &mut ApplicationWorld) {
    for label in ["OK", "Apply"] {
        assert!(world.run_in_window(EDITOR, label).alpha < u8::MAX);
    }
}

#[given("the user selects the Generic document material and opens its editor")]
fn given_open_generic_editor(world: &mut ApplicationWorld) {
    open_generic_editor(world);
}

#[given("the user selects the Generic document material, opens its editor and selects Identity")]
fn given_open_on_identity(world: &mut ApplicationWorld) {
    open_generic_editor(world);
    click_in(world, EDITOR, "Identity");
}

#[given("the material editor is open on Identity")]
fn assert_open_on_identity(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDITOR).is_some());
    world.run_in_window(EDITOR, "Name");
}

#[then("it shows Name, Description, Type, Comments and Keywords")]
fn identity_descriptive_fields(world: &mut ApplicationWorld) {
    for field in ["Name", "Description", "Type", "Comments", "Keywords"] {
        world.run_in_window(EDITOR, field);
    }
}

#[then("it shows Manufacturer, Model, Cost and URL")]
fn identity_product_fields(world: &mut ApplicationWorld) {
    for field in ["Manufacturer", "Model", "Cost", "URL"] {
        world.run_in_window(EDITOR, field);
    }
}

#[then("it shows Keynote and Mark annotation fields")]
fn identity_annotation_fields(world: &mut ApplicationWorld) {
    for field in ["Keynote", "Mark"] {
        world.run_in_window(EDITOR, field);
    }
}

#[when("I open the Type dropdown")]
fn open_type_dropdown(world: &mut ApplicationWorld) {
    let label = world.run_in_window(EDITOR, "Type");
    click_point(world, [label.minimum[0] - 50., label.center()[1]]);
}

#[then(
    "the choices include Plastic, Metal, Wood, Glass, Ceramic, Stone, Liquid, Gas, Masonry, Textile, Paint/Coating, Earth, Generic and Concrete"
)]
fn type_dropdown_choices(world: &mut ApplicationWorld) {
    for choice in [
        "Plastic",
        "Metal",
        "Wood",
        "Glass",
        "Ceramic",
        "Stone",
        "Liquid",
        "Gas",
        "Masonry",
        "Textile",
        "Paint/Coating",
        "Earth",
        "Generic",
        "Concrete",
    ] {
        world.expect_text(choice);
    }
    world.escape();
}

#[when(expr = "I focus the Comments field and enter {string}")]
fn focus_comments_and_type(world: &mut ApplicationWorld, value: String) {
    let label = world.run_in_window(EDITOR, "Comments");
    click_point(world, [label.minimum[0] - 50., label.center()[1]]);
    world.type_text(&value);
    world.pump(Vec::new());
}

#[then("the Comments editor expands vertically")]
fn comments_expands_vertically(world: &mut ApplicationWorld) {
    let comments_y = world.run_in_window(EDITOR, "Comments").center()[1];
    let keywords_y = world.run_in_window(EDITOR, "Keywords").center()[1];
    assert!(
        keywords_y - comments_y > 48.,
        "expected Comments to expand vertically (gap = {})",
        keywords_y - comments_y
    );
}

#[when("I move focus to Keywords with Tab")]
fn move_focus_to_keywords_with_tab(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
}

#[then("Comments contracts with the entered value visible")]
fn comments_contracts_with_value(world: &mut ApplicationWorld) {
    let comments_y = world.run_in_window(EDITOR, "Comments").center()[1];
    let keywords_y = world.run_in_window(EDITOR, "Keywords").center()[1];
    assert!(
        keywords_y - comments_y < 40.,
        "expected Comments to contract vertically (gap = {})",
        keywords_y - comments_y
    );
    assert!(world.window_text(EDITOR).contains("Fixturecomment"));
}

#[given(
    expr = "the user opens the Generic document material editor on Identity, enters {string} in Comments and moves focus out of the field"
)]
fn given_comments_edited(world: &mut ApplicationWorld, value: String) {
    given_open_on_identity(world);
    focus_comments_and_type(world, value);
    move_focus_to_keywords_with_tab(world);
}

#[given("I have changed Comments and moved focus out of the field")]
fn assert_comments_changed(world: &mut ApplicationWorld) {
    assert!(world.window_text(EDITOR).contains("Fixturecomment"));
    assert_eq!(world.run_in_window(EDITOR, "Apply").alpha, u8::MAX);
}

#[then("the editor remains open")]
fn editor_remains_open(_: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(EDITOR).is_some()
            || diagnostics::window_geometry("Table Editor###drawing-general-table-editor")
                .is_some()
    );
}

#[then("the entered Comments value remains visible")]
fn comments_value_remains_visible(world: &mut ApplicationWorld) {
    assert!(world.window_text(EDITOR).contains("Fixturecomment"));
}

#[when("I choose Cancel in the Material Editor")]
fn choose_cancel_in_material_editor(world: &mut ApplicationWorld) {
    click_in(world, EDITOR, "Cancel");
}

#[then("the editor closes and the Material Browser remains open")]
fn editor_closed_browser_open(_: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDITOR).is_none());
    assert!(diagnostics::window_geometry(BROWSER).is_some());
}

#[when("I reopen the same document material in the editor")]
fn reopen_same_material(world: &mut ApplicationWorld) {
    select_document_material_row(world);
    activate_edit_control(world);
    assert!(diagnostics::window_geometry(EDITOR).is_some());
}

#[then("Comments contains the value saved from the prompt")]
fn comments_contains_saved_value(world: &mut ApplicationWorld) {
    click_in(world, EDITOR, "Identity");
    assert!(world.window_text(EDITOR).contains("Fixturecomment"));
    let material = world
        .state()
        .browser
        .unwrap()
        .materials
        .into_iter()
        .find(|m| m.id == MATERIAL_ID)
        .unwrap();
    assert_eq!(
        material.material_data.unwrap().metadata.comments,
        "Fixture comment"
    );
}

#[given("the editor is open for the captured generic appearance asset")]
fn assert_open_for_generic_appearance(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDITOR).is_some());
    let material = world
        .state()
        .browser
        .unwrap()
        .materials
        .into_iter()
        .find(|m| m.id == MATERIAL_ID)
        .unwrap();
    assert_eq!(
        material.material_data.unwrap().appearance_id,
        "fixture-generic-look"
    );
}

#[when("I choose Appearance")]
fn choose_appearance_tab(world: &mut ApplicationWorld) {
    click_in(world, EDITOR, "Appearance");
}

#[then("a shaded preview and preview-options control appear")]
fn appearance_preview_and_options(world: &mut ApplicationWorld) {
    world.run_in_window(EDITOR, "PreviewOptions");
    let capture = super::capture_framebuffer(&mut world.app().window.native);
    let (pos, size) = diagnostics::window_geometry(EDITOR).unwrap();
    let center = (pos[0] + size[0] / 2.) as usize;
    let top = pos[1] as usize + 55;
    let mut shades = Vec::new();
    for y in top..(top + 85) {
        for x in (center - 40)..(center + 40) {
            let idx = (y * capture.extent[0] as usize + x) * 4;
            shades.push(capture.rgba[idx]);
        }
    }
    shades.sort_unstable();
    shades.dedup();
    assert!(shades.len() > 10, "expected a shaded preview");
}

#[then("Generic shows Color, Image, Image Fade, Glossiness and Highlights")]
fn appearance_generic_fields(world: &mut ApplicationWorld) {
    let shown = world.window_text(EDITOR);
    for field in ["Color", "Image", "ImageFade", "Glossiness", "Highlights"] {
        assert!(shown.contains(field), "{field}: {shown}");
    }
}

#[then(
    "the editor offers expandable Reflectivity, Transparency, Cutouts, Self Illumination, Bump and Tint sections"
)]
fn appearance_effect_sections(world: &mut ApplicationWorld) {
    let shown = world.window_text(EDITOR);
    for section in [
        "Reflectivity",
        "Transparency",
        "Cutouts",
        "SelfIllumination",
        "Bump",
        "Tint",
    ] {
        assert!(shown.contains(section), "{section}: {shown}");
    }
}

#[then("those effect sections have enable checkboxes")]
fn appearance_effect_checkboxes(world: &mut ApplicationWorld) {
    let (position, size) = diagnostics::window_geometry(EDITOR).unwrap();
    let enabled_count = world
        .frame
        .runs
        .iter()
        .filter(|run| {
            let [x, y] = run.center();
            run.text == "Enabled"
                && x >= position[0]
                && x <= position[0] + size[0]
                && y >= position[1]
                && y <= position[1] + size[1]
        })
        .count();
    assert!(
        enabled_count >= 6,
        "expected at least 6 Enabled checkboxes, got {enabled_count}"
    );
}
