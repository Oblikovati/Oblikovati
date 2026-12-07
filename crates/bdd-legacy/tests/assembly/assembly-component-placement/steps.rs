// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/assembly-component-placement`.

use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_gui::{GuiBrowserKind, GuiTemplateKind};
use std::path::PathBuf;

const LAYOUT_COMPONENT_FIXTURE: &str =
    "fixtures/cad/component-placement-native/LayoutComponent.opd";

fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn fixture_path(relative: &str) -> PathBuf {
    let path = scenario_root().join(relative);
    assert!(path.is_file(), "expected published fixture at {path:?}");
    path
}

fn viewport_center() -> [i32; 2] {
    let left = diagnostics::window_geometry("Model").map_or(280.0, |(pos, size)| pos[0] + size[0]);
    let (right, top) = diagnostics::window_geometry("##application-ribbon")
        .map_or((1280.0, 140.0), |(pos, size)| {
            (pos[0] + size[0], pos[1] + size[1])
        });
    let bottom = diagnostics::window_geometry("##status-bar").map_or(720.0, |(pos, _)| pos[1]);
    diagnostics::pointer_pixels([(left + right) * 0.5, (top + bottom) * 0.5])
}

fn viewport_empty_margin() -> [i32; 2] {
    let left = diagnostics::window_geometry("Model").map_or(280.0, |(pos, size)| pos[0] + size[0]);
    let top = diagnostics::window_geometry("##application-ribbon")
        .map_or(140.0, |(pos, size)| pos[1] + size[1]);
    diagnostics::pointer_pixels([left + 48.0, top + 48.0])
}

fn expect_occurrence_listed_and_visible(world: &mut ApplicationWorld, expected_name: &str) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
    assert_eq!(
        browser.occurrences.len(),
        1,
        "expected exactly one occurrence, got {:?}",
        browser.occurrences
    );
    let occ = &browser.occurrences[0];
    assert_eq!(occ.name, expected_name);
    assert!(!occ.suppressed && !occ.hidden && occ.error.is_none());
    assembly_document_basics::assert_window_contains(world, "Model", expected_name);
    let status = world.app().window.native.scene_status().unwrap();
    assert_eq!(status.visible_bodies, 1);
    assert!(status.scene_errors.is_empty(), "{:?}", status.scene_errors);
    world.expect_drawn_region();
}

#[given("an unsaved empty metric assembly is active in the MCAD Software")]
fn unsaved_empty_metric_assembly_active(world: &mut ApplicationWorld) {
    let id = world.add_template(GuiTemplateKind::Assembly);
    settle(world);
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    assert!(world.state().document_storage[&id].path.is_none());
    assembly_document_basics::assert_active_occurrence_count(world, 0);
}

#[given(
    "the component fixture \"fixtures/cad/component-placement-native/LayoutComponent.opd\" is available"
)]
fn layout_component_fixture_available(world: &mut ApplicationWorld) {
    let path = fixture_path(LAYOUT_COMPONENT_FIXTURE);
    world.saved_path = Some(path);
}

#[when("the user chooses Place on the Assemble ribbon")]
fn choose_place_on_assemble_ribbon(world: &mut ApplicationWorld) {
    world.click_text("Place");
    settle(world);
}

#[then("the \"Place Component\" file chooser opens")]
fn place_component_file_chooser_opens(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Place Component").is_some(),
        "expected Place Component file chooser modal to open"
    );
    world.expect_text("Look in");
}

#[when("the user navigates to the \"component-placement-native\" fixture folder")]
fn navigate_to_component_placement_folder(world: &mut ApplicationWorld) {
    let folder = fixture_path(LAYOUT_COMPONENT_FIXTURE)
        .parent()
        .expect("component-placement-native folder")
        .to_path_buf();
    document_opening::look_in(world, &folder);
    settle(world);
}

#[when("selects \"LayoutComponent.opd\"")]
fn select_layout_component_file(world: &mut ApplicationWorld) {
    document_opening::select_row(world, "LayoutComponent.opd");
    settle(world);
    world.pump(Vec::new());
}

#[when("selects \"LayoutComponent.opd\" in the \"Place Component\" file chooser")]
fn select_layout_component_in_place_chooser(world: &mut ApplicationWorld) {
    place_component_file_chooser_opens(world);
    navigate_to_component_placement_folder(world);
    select_layout_component_file(world);
}

#[then("the component preview is shown in the file chooser")]
fn component_preview_shown_in_file_chooser(world: &mut ApplicationWorld) {
    settle(world);
    world.expect_no_text("No preview image");
    let inspected = world
        .state()
        .inspected_file
        .expect("expected inspected component file metadata");
    assert!(
        inspected.path.ends_with("LayoutComponent.opd"),
        "expected LayoutComponent.opd inspection, got {:?}",
        inspected.path
    );
    assert!(
        inspected.picture.is_some(),
        "expected embedded component preview picture"
    );
}

#[then("Model State is \"[Primary]\"")]
fn model_state_is_primary(world: &mut ApplicationWorld) {
    world.expect_text("Model State: [Primary]");
}

#[then("Design View is \"Last Active\"")]
fn design_view_is_last_active(world: &mut ApplicationWorld) {
    world.expect_text("Design View: Last Active");
}

#[then("Associative is unchecked")]
fn associative_is_unchecked(world: &mut ApplicationWorld) {
    world.expect_text("Associative");
    assert!(
        !world.checked("Associative"),
        "expected Associative checkbox to be unchecked"
    );
}

#[when("chooses Open")]
fn chooses_open_in_place_dialog(world: &mut ApplicationWorld) {
    document_opening::choose_open(world);
    settle(world);
}

#[then("a placement preview appears in the assembly viewport")]
fn placement_preview_appears_in_viewport(world: &mut ApplicationWorld) {
    settle(world);
    assert!(
        diagnostics::window_geometry("Place Component").is_none(),
        "expected Place Component file chooser to close after Open"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    let orange = capture
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| {
            pixel[0] > pixel[1].saturating_add(15) && pixel[1] > pixel[2].saturating_add(30)
        })
        .count();
    assert!(
        orange > 100,
        "expected visible placement preview geometry in viewport, got {orange} preview pixels"
    );
}

#[then("the Place Component command remains active")]
fn place_component_command_remains_active(world: &mut ApplicationWorld) {
    assert!(
        world.state().assembly_placement.is_some(),
        "expected Place Component command to remain active"
    );
}

#[when("the user clicks once in the viewport")]
#[when("clicks once in the assembly viewport")]
fn click_once_in_assembly_viewport(world: &mut ApplicationWorld) {
    let center = viewport_center();
    world.click(center);
    settle(world);
}

#[then("one occurrence named \"LayoutComponent:1\" is listed in the assembly browser")]
fn one_occurrence_named_layout_component_1(world: &mut ApplicationWorld) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
    assert_eq!(browser.occurrences.len(), 1);
    assert_eq!(browser.occurrences[0].name, "LayoutComponent:1");
    assembly_document_basics::assert_window_contains(world, "Model", "LayoutComponent:1");
}

#[then("the component geometry is visible in the viewport")]
fn component_geometry_visible_in_viewport(world: &mut ApplicationWorld) {
    let status = world.app().window.native.scene_status().unwrap();
    assert_eq!(status.visible_bodies, 1);
    assert!(status.scene_errors.is_empty(), "{:?}", status.scene_errors);
    world.expect_drawn_region();
}

#[then("the Place Component command remains active for another placement")]
fn place_component_remains_active_for_repeat(world: &mut ApplicationWorld) {
    let placement = world
        .state()
        .assembly_placement
        .expect("expected Place Component command to remain active for repeat placement");
    assert!(
        placement.placed_count >= 1,
        "expected at least one placed occurrence during repeat placement"
    );
}

#[when("the user right-clicks in the viewport during repeat placement")]
fn right_click_during_repeat_placement(world: &mut ApplicationWorld) {
    let center = viewport_center();
    world.right_click(center);
    settle(world);
}

#[then("the viewport context menu lists Home View, Previous View, and How To")]
fn placement_context_menu_lists_items(world: &mut ApplicationWorld) {
    for label in ["Home View", "Previous View", "How To"] {
        world.expect_text(label);
    }
}

#[then(
    "the in-canvas placement controls show Cancel, OK, 90-degree rotation controls for X, Y, and Z, Use iMates, and Place Grounded at Origin"
)]
fn in_canvas_placement_controls_shown(world: &mut ApplicationWorld) {
    for label in [
        "Cancel",
        "OK",
        "Rotate X 90",
        "Rotate Y 90",
        "Rotate Z 90",
        "Use iMates",
        "Place Grounded at Origin",
    ] {
        world.expect_text(label);
    }
}

#[when("the user clicks Cancel in the in-canvas placement controls")]
fn click_cancel_in_placement_controls(world: &mut ApplicationWorld) {
    let cancel = diagnostics::pointer_pixels(world.run("Cancel").center());
    world.click(cancel);
    settle(world);
}

#[then("the pending repeat placement ends")]
fn pending_repeat_placement_ends(world: &mut ApplicationWorld) {
    assert!(
        world.state().assembly_placement.is_none(),
        "expected pending repeat placement to end"
    );
}

#[then("\"LayoutComponent:1\" remains listed and visible")]
#[then("the occurrence remains listed and visible")]
fn layout_component_1_remains_listed_and_visible(world: &mut ApplicationWorld) {
    expect_occurrence_listed_and_visible(world, "LayoutComponent:1");
}

#[then("the command status returns to Ready")]
fn command_status_returns_to_ready(world: &mut ApplicationWorld) {
    assert!(
        world.state().assembly_placement.is_none(),
        "expected active placement command to be finished"
    );
    assembly_document_basics::assert_window_contains(world, "##status-bar", "Ready");
}

#[when("the user clicks empty viewport space outside the occurrence")]
fn click_empty_viewport_space(world: &mut ApplicationWorld) {
    let empty = viewport_empty_margin();
    world.click(empty);
    settle(world);
}

#[then("its appearance returns to neutral shading")]
fn occurrence_returns_to_neutral_shading(world: &mut ApplicationWorld) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    assert!(
        browser.selected_occurrence.is_none(),
        "expected occurrence selection cleared to return to neutral shading"
    );
    world.expect_drawn_region();
}

pub(super) fn right_click_in_viewport_to_end_repeat(world: &mut ApplicationWorld) {
    let empty = viewport_empty_margin();
    world.right_click(empty);
    settle(world);
}

#[then("the viewport context menu opens")]
fn viewport_context_menu_opens(world: &mut ApplicationWorld) {
    world.expect_text("Home View");
}

#[then("the context menu includes Home View, Previous View, and Help Topics")]
fn context_menu_includes_home_previous_help(world: &mut ApplicationWorld) {
    for label in ["Home View", "Previous View", "Help Topics"] {
        world.expect_text(label);
    }
}

#[then(
    "the marking menu offers Place Component, Measure, Constraint, Undo, Pattern Component, Free Rotate, Free Move, and Create Component"
)]
fn marking_menu_offers_assembly_commands(world: &mut ApplicationWorld) {
    for label in [
        "Place Component",
        "Measure",
        "Constraint",
        "Undo",
        "Pattern Component",
        "Free Rotate",
        "Free Move",
        "Create Component",
    ] {
        world.expect_text(label);
    }
}
