// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `features/assembly/assembly-component-copy` (Background & Scenarios 1-5).
mod setup;
mod steps_part2;
mod steps_part3;

use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiCopyComponentsStage;
use oblikovati_model::assembly_copy::CopyComponentStatus;
use setup::{
    COPY_WINDOW, click_copy_control, click_occurrence_face_in_viewport, expect_placing_stage,
    expect_status_bar_text, has_triangle_color, is_blue, is_dark_preview, is_green, is_turquoise,
    move_and_click_viewport_placement, open_copy_components, open_staged_assembly,
    select_browser_occurrence, stage_assembly_fixture,
};

// ── Background ────────────────────────────────────────────────────────────────

#[given(
    "a writable disposable copy of the entire `fixtures/cad/assembly-constraint-curved-unique-candidate` directory is staged with its relative component paths intact"
)]
fn stage_disposable_assembly_copy(world: &mut ApplicationWorld) {
    stage_assembly_fixture(world);
}

#[given(
    "the staged copy of `fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad` is active in a fresh MCAD Software session"
)]
fn staged_assembly_active(world: &mut ApplicationWorld) {
    open_staged_assembly(world);
}

#[given(
    "Component:1 and Component:2 are visible file-backed solid occurrences from distinct source files"
)]
fn two_visible_file_backed_occurrences(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(browser.occurrences.len() >= 2);
    assert_eq!(browser.occurrences[0].name, "Component:1");
    assert_eq!(browser.occurrences[1].name, "Component:2");
    assert_ne!(
        browser.occurrences[0].component,
        browser.occurrences[1].component
    );
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected visible solid geometry"
    );
}

#[given("any new source-path copy files are written within the staged directory")]
fn new_copy_files_within_staged_directory(world: &mut ApplicationWorld) {
    assert!(world.saved_path.is_some(), "expected staged directory root");
}

// ── Scenario 1: Select a component for copying ────────────────────────────────

#[given("no component is selected")]
fn no_component_is_selected(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(browser.selected_occurrence.is_none());
}

#[when("the user chooses Copy on the Assemble ribbon")]
fn user_chooses_copy_on_assemble_ribbon(world: &mut ApplicationWorld) {
    open_copy_components(world);
}

#[then("Copy Components opens on the Status stage with an empty hierarchy and Next disabled")]
fn copy_components_opens_status_empty_next_disabled(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.stage, GuiCopyComponentsStage::Status);
    assert!(copy.rows.is_empty());
    assert!(!copy.can_advance_to_file_names());
    assert!(!world.run_is_enabled("Next"));
}

#[then("Copy Relationships is checked and Ground New Components is unchecked")]
fn copy_relationships_checked_ground_unchecked(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(copy.copy_relationships);
    assert!(!copy.ground_new_components);
}

#[when("the user selects the occurrence in the browser")]
fn user_selects_occurrence_in_browser(world: &mut ApplicationWorld) {
    select_browser_occurrence(world, "Component:1");
}

#[then("the occurrence appears beneath the assembly in the dialog hierarchy")]
fn occurrence_appears_in_dialog_hierarchy(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows.len(), 1);
    assert_eq!(copy.rows[0].occurrence_name, "Component:1");
    let text = super::world::squeezed(&world.window_text(COPY_WINDOW));
    assert!(
        text.contains("Component:1"),
        "expected Component:1 in {text}"
    );
}

#[then("Next is enabled")]
fn next_is_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Next"), "expected Next enabled");
}

#[when("the user expands the additional options")]
fn user_expands_additional_options(world: &mut ApplicationWorld) {
    click_copy_control(world, "AdditionalOptions>>");
}

#[then("Reuse Standard Content and Factory Parts is checked")]
fn reuse_standard_content_is_checked(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(copy.additional_options_expanded);
    assert!(copy.reuse_standard_content);
    let text = super::world::squeezed(&world.window_text(COPY_WINDOW));
    assert!(text.contains("ReuseStandardContentandFactoryParts"));
}

// ── Scenario 2: Name and place a copied component ─────────────────────────────

#[given("the user opens Copy Components and selects Component:1 in the browser")]
#[given("the user opens Copy Components and selects Component:1")]
#[given("the user opens Copy Components and selects Component:1 for new-file copying")]
fn opens_copy_and_selects_component_1(world: &mut ApplicationWorld) {
    open_copy_components(world);
    select_browser_occurrence(world, "Component:1");
}

#[given("Copy Components has a selected file-backed occurrence")]
#[given("Copy Components contains one selected visible solid occurrence in its status hierarchy")]
#[given("Copy Components contains one selected visible solid occurrence")]
#[given("Copy Components contains a visible file-backed solid selected for a new-file copy")]
fn copy_has_one_selected_occurrence(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows.len(), 1);
    assert_eq!(copy.rows[0].status, CopyComponentStatus::Copy);
}

#[then("the File Names stage proposes a new component name ending in _CPY")]
fn file_names_proposes_cpy(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.stage, GuiCopyComponentsStage::FileNames);
    assert!(
        copy.rows[0].output_base_name.ends_with("_CPY"),
        "expected _CPY suffix, saw {:?}",
        copy.rows[0].output_base_name
    );
}

#[then("its location is Source Path and its status is New File")]
fn location_source_path_status_new_file(world: &mut ApplicationWorld) {
    let text = super::world::squeezed(&world.window_text(COPY_WINDOW));
    assert!(
        text.contains("SourcePath"),
        "expected Source Path in {text}"
    );
    assert!(text.contains("NewFile"), "expected New File in {text}");
}

#[then("Create New Assembly is unchecked")]
#[given("Create New Assembly is unchecked")]
fn create_new_assembly_unchecked(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(!copy.create_new_assembly);
}

#[then("the naming dialog closes and the status bar prompts Place components")]
fn naming_dialog_closes_and_prompts_place(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(COPY_WINDOW).is_none(),
        "expected Copy Components dialog to close"
    );
    expect_placing_stage(world);
    expect_status_bar_text(world, "Place components");
}

#[when("the user clicks in the viewport")]
fn user_clicks_in_viewport(world: &mut ApplicationWorld) {
    move_and_click_viewport_placement(world, [0.0, 28.0, 0.0]);
}

#[then("the assembly returns to Ready")]
fn assembly_returns_to_ready(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    expect_status_bar_text(world, "Ready");
}

#[then("a root occurrence with the proposed _CPY name appears in the browser")]
fn root_occurrence_with_cpy_appears(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser
            .occurrences
            .iter()
            .any(|occ| occ.name.contains("_CPY")),
        "expected _CPY occurrence in {:?}",
        browser.occurrences
    );
    let staged = world.saved_path.as_ref().expect("staged dir");
    assert!(
        staged.join("extrusion/extrusion-rect-8mm_CPY.opd").exists(),
        "expected copied .opd file inside staged directory"
    );
}

// ── Scenario 3: Select and place a visible copied solid ───────────────────────

#[given("the user opens Copy Components with no selected occurrences")]
fn opens_copy_with_no_selected_occurrences(world: &mut ApplicationWorld) {
    open_copy_components(world);
}

#[given("the assembly contains a visible solid component and Copy Components is open")]
fn assembly_has_visible_solid_and_copy_open(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_some());
    assert!(!world.app().window.scene_triangles.is_empty());
}

#[when("the user clicks a visible face of the component in the viewport")]
fn user_clicks_visible_face_in_viewport(world: &mut ApplicationWorld) {
    click_occurrence_face_in_viewport(world, 0);
}

#[then("the whole occurrence is highlighted in blue and appears in the selection hierarchy")]
fn whole_occurrence_blue_and_in_hierarchy(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows.len(), 1);
    assert!(
        has_triangle_color(world, is_blue),
        "expected blue highlight on selected occurrence"
    );
}

#[when("the user chooses Next and accepts the proposed copy name")]
fn chooses_next_and_accepts_copy_name(world: &mut ApplicationWorld) {
    click_copy_control(world, "Next");
    click_copy_control(world, "OK");
}

#[then("the status bar prompts Place components")]
fn status_bar_prompts_place_components(world: &mut ApplicationWorld) {
    expect_placing_stage(world);
    expect_status_bar_text(world, "Place components");
}

#[then("a dark shaded preview of the copied solid appears at the pointer")]
fn dark_shaded_preview_appears(world: &mut ApplicationWorld) {
    assert!(
        has_triangle_color(world, is_dark_preview),
        "expected dark shaded preview triangles"
    );
}

#[when("the user clicks another viewport location")]
#[when("the user clicks a viewport location")]
fn user_clicks_another_viewport_location(world: &mut ApplicationWorld) {
    move_and_click_viewport_placement(world, [0.0, 28.0, 0.0]);
}

#[then("the assembly returns to Ready and the copied solid is visible at the clicked location")]
fn returns_ready_and_copied_solid_visible(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    expect_status_bar_text(world, "Ready");
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(browser.occurrences.len() > setup::INITIAL_OCCURRENCES);
}

#[then("the copy under the pointer is highlighted green while the original retains normal shading")]
fn copy_highlighted_green_original_normal(world: &mut ApplicationWorld) {
    assert!(
        has_triangle_color(world, is_green),
        "expected green highlight on copy under pointer"
    );
    assert!(
        has_triangle_color(world, |c| !is_green(c) && !is_blue(c) && !is_turquoise(c)),
        "expected original solid to retain normal shading"
    );
}

// ── Scenario 4 & 5: Reuse and exclusion ───────────────────────────────────────

#[when("the user selects the occurrence row and chooses the yellow status control")]
#[when("the user selects its hierarchy row and chooses the yellow status control")]
fn selects_row_and_chooses_yellow(world: &mut ApplicationWorld) {
    click_copy_control(world, "Component:1");
    click_copy_control(world, "YellowReuse");
}

#[then("its status marker changes from blue to yellow and Next is enabled")]
fn status_changes_blue_to_yellow_next_enabled(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[0].status, CopyComponentStatus::Reuse);
    assert!(world.run_is_enabled("Next"));
}

#[then("the File Names table contains the assembly row without a new component-file row")]
#[then("the File Names table has no new component-file row")]
fn file_names_table_has_no_component_row(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.stage, GuiCopyComponentsStage::FileNames);
    assert!(
        !copy
            .rows
            .iter()
            .any(|row| row.status == CopyComponentStatus::Copy)
    );
    let text = super::world::squeezed(&world.window_text(COPY_WINDOW));
    assert!(!text.contains(".opd"), "expected no .opd row in {text}");
}

#[when("the user chooses Return to Selection")]
fn chooses_return_to_selection(world: &mut ApplicationWorld) {
    click_copy_control(world, "ReturntoSelection");
}

#[then("the occurrence retains its yellow status marker")]
fn occurrence_retains_yellow_marker(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.stage, GuiCopyComponentsStage::Status);
    assert_eq!(copy.rows[0].status, CopyComponentStatus::Reuse);
}

#[when("the user chooses the gray status control for the selected occurrence")]
fn chooses_gray_for_selected(world: &mut ApplicationWorld) {
    click_copy_control(world, "GrayExclude");
}

#[then("its status marker changes to gray and Next is disabled")]
fn status_changes_to_gray_next_disabled(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[0].status, CopyComponentStatus::Exclude);
    assert!(!world.run_is_enabled("Next"));
}

#[then("the dialog closes and the existing solids return to normal shading")]
fn dialog_closes_solids_normal_shading(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    assert!(!has_triangle_color(world, is_blue));
    assert!(!has_triangle_color(world, is_turquoise));
}

#[when("chooses Next")]
fn chooses_next_short(world: &mut ApplicationWorld) {
    click_copy_control(world, "Next");
}

#[then(
    "a dark shaded solid preview appears at the pointer and the status bar prompts Place components"
)]
fn dark_preview_and_place_prompt(world: &mut ApplicationWorld) {
    expect_placing_stage(world);
    expect_status_bar_text(world, "Place components");
    assert!(has_triangle_color(world, is_dark_preview));
}

#[then("the assembly returns to Ready and another visible solid is placed")]
fn returns_ready_and_another_solid_placed(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    expect_status_bar_text(world, "Ready");
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), setup::INITIAL_OCCURRENCES + 1);
}

#[then("the browser contains another numbered occurrence with the original component name")]
fn browser_contains_reused_numbered_occurrence(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser
            .occurrences
            .iter()
            .any(|occ| occ.name == "Component:4"),
        "expected Component:4 in {:?}",
        browser.occurrences
    );
}
