// SPDX-License-Identifier: GPL-2.0-only
//! Existing assembly in-place and visibility save steps for `assembly/assembly-document-saving`.
use super::*;
use cucumber::{given, then, when};

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

fn stage_disposable_assembly(
    world: &mut ApplicationWorld,
    fixture_rel: &str,
    folder_name: &str,
) -> PathBuf {
    let stage = world.scratch_folder().join(folder_name);
    let extrusion = stage.join("extrusion");
    fs::create_dir_all(&extrusion).expect("create disposable assembly staging folder");
    let src = fixture_path(fixture_rel);
    let dst = stage.join(src.file_name().expect("fixture file name"));
    fs::copy(&src, &dst).expect("copy assembly fixture");
    fs::copy(
        fixture_path(EXTRUSION_PART_SRC),
        extrusion.join("extrusion-rect-8mm.opd"),
    )
    .expect("copy relative extrusion component");
    dst
}

fn first_occurrence_name(world: &mut ApplicationWorld) -> String {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(!browser.occurrences.is_empty());
    browser.occurrences[0].name.clone()
}

#[given(
    "a fresh disposable copy of saved fixture \"fixtures/cad/single-occurrence.oad\" with one visible component occurrence is active in the MCAD Software"
)]
fn disposable_single_occurrence_active(world: &mut ApplicationWorld) {
    let path = stage_disposable_assembly(world, SINGLE_OCCURRENCE_SRC, "single-occ-visibility");
    world.saved_path = Some(path.clone());
    world.open_fixture(&path);
    settle(world);
    world.previous_document = Some(world.active_id());
    expect_occurrence_listed_and_visible(world, 1);
}

#[given(
    "a fresh disposable copy of saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active in the MCAD Software"
)]
fn disposable_two_occurrences_active(world: &mut ApplicationWorld) {
    let path = stage_disposable_assembly(world, SUPPRESSION_TWO_SRC, "two-occ-in-place");
    world.saved_path = Some(path.clone());
    world.open_fixture(&path);
    settle(world);
    world.previous_document = Some(world.active_id());
    expect_occurrence_listed_and_visible(world, 2);
}

#[when("the user right-clicks the occurrence browser row")]
fn right_click_occurrence_row(world: &mut ApplicationWorld) {
    let name = first_occurrence_name(world);
    let center = world.run_in_window("Model", &name).center();
    world.right_click(diagnostics::pointer_pixels(center));
    settle(world);
}

#[then("the occurrence context menu opens")]
fn occurrence_context_menu_opens(world: &mut ApplicationWorld) {
    world.expect_text("Visibility");
    world.expect_text("Grounded");
}

#[then("Visibility is checked in the occurrence context menu")]
fn visibility_checked_in_menu(world: &mut ApplicationWorld) {
    assert!(
        world.checked("Visibility"),
        "expected Visibility checked in occurrence context menu"
    );
}

#[then("Visibility is unchecked in the occurrence context menu")]
fn visibility_unchecked_in_menu(world: &mut ApplicationWorld) {
    assert!(
        !world.checked("Visibility"),
        "expected Visibility unchecked in occurrence context menu"
    );
}

#[when("the user selects Visibility")]
fn select_visibility_in_menu(world: &mut ApplicationWorld) {
    let item = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| world.frame.is_popup_row(run) && norm(&run.text) == "Visibility")
        .expect("expected Visibility popup row")
        .center();
    world.click(diagnostics::pointer_pixels(item));
    settle(world);
}

#[then("the occurrence remains listed in the assembly browser")]
fn occurrence_remains_listed(world: &mut ApplicationWorld) {
    let name = first_occurrence_name(world);
    assembly_document_basics::assert_window_contains(world, "Model", &name);
}

#[then("the component geometry is no longer displayed in the viewport")]
#[then("the component geometry remains hidden")]
fn component_geometry_hidden(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 1);
    assert!(
        browser.occurrences[0].hidden,
        "expected occurrence marked hidden"
    );
    assembly_document_basics::assert_viewport_empty(world);
}

#[then("the component geometry is displayed in the viewport")]
fn component_geometry_displayed(world: &mut ApplicationWorld) {
    expect_occurrence_listed_and_visible(world, 1);
}

#[then("the Save As window does not open")]
#[then("no Save As window opens")]
fn save_as_does_not_open(world: &mut ApplicationWorld) {
    settle(world);
    world.expect_no_text(SAVE_IN);
}

#[then("the saved assembly remains active")]
#[then("the same assembly remains active in its document tab")]
fn saved_assembly_remains_active(world: &mut ApplicationWorld) {
    let expected = world
        .previous_document
        .expect("expected previous assembly document");
    let path = world.saved_path.clone().expect("expected saved path");
    world.expect_active(expected);
    assert_eq!(
        world.state().document_storage[&expected].path.as_deref(),
        path.to_str()
    );
    let name = world.document_name(expected);
    world.expect_tab(&name);
}

#[then("the assembly root and its component occurrences remain listed in the browser")]
fn assembly_root_and_occurrences_listed(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assembly_document_basics::assert_window_contains(world, "Model", &browser.name);
    assert!(browser.occurrences.len() >= 2);
    for occ in &browser.occurrences {
        assembly_document_basics::assert_window_contains(world, "Model", &occ.name);
    }
}
