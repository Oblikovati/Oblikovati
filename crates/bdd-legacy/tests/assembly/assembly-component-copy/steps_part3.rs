// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `features/assembly/assembly-component-copy` (Scenarios 11-14).
use super::super::*;
use super::setup::{
    COPY_WINDOW, MODEL_WINDOW, click_at, click_copy_control, expect_placing_stage,
    expect_status_bar_text, has_triangle_color, is_dark_preview, move_and_click_viewport_placement,
    open_copy_components, press_escape, select_browser_occurrence, set_copy_relationships,
    set_file_name_rule, set_ground_new_components,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiCopyComponentsAction;
use oblikovati_model::assembly_copy::CopyComponentStatus;

// ── Scenario 11: Place the included solid after excluding another ─────────────

#[given("the user copies Component:2 as a new file and places the resulting _CPY occurrence")]
fn copies_component_2_and_places(world: &mut ApplicationWorld) {
    open_copy_components(world);
    select_browser_occurrence(world, "Component:2");
    click_copy_control(world, "Next");
    click_copy_control(world, "OK");
    move_and_click_viewport_placement(world, [30.0, 28.0, 0.0]);
}

#[given("the user opens Copy Components again and selects Component:1 and the new _CPY occurrence")]
fn opens_copy_again_selects_1_and_cpy(world: &mut ApplicationWorld) {
    let cpy_name = world
        .state()
        .browser
        .expect("expected assembly browser")
        .occurrences
        .iter()
        .find(|occ| occ.name.contains("_CPY"))
        .expect("expected _CPY occurrence")
        .name
        .clone();
    open_copy_components(world);
    select_browser_occurrence(world, "Component:1");
    select_browser_occurrence(world, &cpy_name);
}

#[given(
    "the user changes Component:1 to gray exclusion status, leaves the new occurrence blue and enables Ground New Components and Copy Relationships"
)]
fn excludes_component_1_leaves_new_blue_enables_options(world: &mut ApplicationWorld) {
    click_copy_control(world, "Component:1");
    click_copy_control(world, "GrayExclude");
    set_ground_new_components(world, true);
    set_copy_relationships(world, true);
}

#[given("Copy Components contains two selected visible file-backed solid occurrences")]
fn copy_contains_two_selected_occurrences(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows.len(), 2);
}

#[given("the first occurrence has gray exclusion status and the second has blue new-file status")]
fn first_gray_second_blue(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[0].status, CopyComponentStatus::Exclude);
    assert_eq!(copy.rows[1].status, CopyComponentStatus::Copy);
}

#[given("Ground New Components and Copy Relationships are checked")]
fn ground_and_copy_relationships_checked(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(copy.ground_new_components);
    assert!(copy.copy_relationships);
}

#[then("the File Names table lists a component-file row only for the second occurrence")]
fn file_names_lists_only_second_occurrence(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    let copy_rows: Vec<_> = copy
        .rows
        .iter()
        .filter(|r| r.status == CopyComponentStatus::Copy)
        .collect();
    assert_eq!(copy_rows.len(), 1);
    assert!(copy_rows[0].output_base_name.ends_with("_CPY_CPY"));
}

#[when("the user accepts the proposed name")]
fn user_accepts_proposed_name(world: &mut ApplicationWorld) {
    click_copy_control(world, "OK");
}

#[then("one dark shaded solid preview appears at the placement pointer")]
fn one_dark_preview_appears(world: &mut ApplicationWorld) {
    expect_placing_stage(world);
    assert!(has_triangle_color(world, is_dark_preview));
}

#[then("one additional visible solid is placed and the assembly returns to Ready")]
fn one_additional_solid_placed_ready(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    expect_status_bar_text(world, "Ready");
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(
        browser.occurrences.len(),
        super::setup::INITIAL_OCCURRENCES + 2
    );
}

#[then(
    "the browser contains a new root occurrence named from the included component with another _CPY suffix"
)]
fn browser_has_double_cpy_occurrence(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser
            .occurrences
            .iter()
            .any(|occ| occ.name.contains("_CPY_CPY")),
        "expected _CPY_CPY occurrence in {:?}",
        browser.occurrences
    );
}

#[then("the excluded source occurrence remains in the assembly")]
fn excluded_source_remains(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser
            .occurrences
            .iter()
            .any(|occ| occ.name == "Component:1")
    );
}

// ── Scenario 12: Cancel a copied solid during viewport placement ──────────────

#[given(
    "the user opens Copy Components, selects Component:1, chooses Next and accepts the proposed new-file name"
)]
fn opens_copy_1_next_ok(world: &mut ApplicationWorld) {
    open_copy_components(world);
    select_browser_occurrence(world, "Component:1");
    click_copy_control(world, "Next");
    click_copy_control(world, "OK");
}

#[given("a visible solid has been selected for new-file copying")]
fn visible_solid_selected_for_copy(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_some());
}

#[given("the user has accepted the proposed name and sees the dark placement preview")]
fn user_sees_dark_placement_preview(world: &mut ApplicationWorld) {
    expect_placing_stage(world);
    assert!(has_triangle_color(world, is_dark_preview));
}

#[when("the user presses Escape twice without clicking to place the copy")]
fn presses_escape_twice(world: &mut ApplicationWorld) {
    press_escape(world);
    press_escape(world);
}

#[then("the placement preview disappears and the assembly returns to Ready")]
fn placement_preview_disappears_ready(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    expect_status_bar_text(world, "Ready");
    assert!(!has_triangle_color(world, is_dark_preview));
}

#[then("no new solid occurrence appears in the viewport or browser")]
fn no_new_occurrence_in_viewport_or_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), super::setup::INITIAL_OCCURRENCES);
}

// ── Scenario 13: Disambiguate one literal naming rule ─────────────────────────

#[given("both component rows have New File status and Source Path location")]
#[then("both component rows retain New File status and Source Path location")]
fn both_rows_new_file_source_path(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(COPY_WINDOW));
    assert!(text.contains("SourcePath"));
    assert!(text.contains("NewFile"));
}

#[when("the user replaces the File Name rule with SharedCopy and leaves the field")]
fn replaces_file_name_rule_shared_copy(world: &mut ApplicationWorld) {
    set_file_name_rule(world, "SharedCopy");
}

#[then("the first component output base name and display name are SharedCopy")]
fn first_component_shared_copy(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[0].output_base_name, "SharedCopy");
    assert_eq!(copy.rows[0].display_name, "SharedCopy");
}

#[then("the second component output base name and display name are SharedCopy1")]
fn second_component_shared_copy_1(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[1].output_base_name, "SharedCopy1");
    assert_eq!(copy.rows[1].display_name, "SharedCopy1");
}

#[then("Increment is unchecked and disabled")]
fn increment_unchecked_and_disabled(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(!copy.increment_checked);
    assert!(!copy.increment_enabled);
    assert!(!world.run_is_enabled("Increment"));
}

// ── Scenario 14: Copy a solid without its visible Flush relationship ──────────

#[given(
    "the user creates a zero-offset Flush between the assembly and Component:2 corresponding XY origin planes"
)]
fn creates_zero_offset_flush_on_component_2(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    let path = browser.occurrences[1].path.clone();
    world
        .app()
        .owner
        .copy_components_from_gui(GuiCopyComponentsAction::AddFlushRelationship {
            path,
            plane: "XY Plane".into(),
            offset: 0.0,
        })
        .expect("expected Flush relationship creation");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the user opens Copy Components and selects Component:2 for new-file copying")]
fn opens_copy_and_selects_component_2(world: &mut ApplicationWorld) {
    open_copy_components(world);
    select_browser_occurrence(world, "Component:2");
}

#[given(
    "a visible file-backed solid occurrence has a Flush relationship listed beneath it in the browser"
)]
fn occurrence_has_flush_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser.occurrences[1]
            .relationships
            .iter()
            .any(|rel| rel.starts_with("Flush:")),
        "expected Flush relationship under Component:2"
    );
}

#[given("Copy Components contains that occurrence with new-file status")]
fn copy_contains_that_occurrence_new_file(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows.len(), 1);
    assert_eq!(copy.rows[0].occurrence_name, "Component:2");
    assert_eq!(copy.rows[0].status, CopyComponentStatus::Copy);
}

#[when("the user clears Copy Relationships and checks Ground New Components")]
fn clears_copy_relationships_checks_ground(world: &mut ApplicationWorld) {
    set_copy_relationships(world, false);
    set_ground_new_components(world, true);
}

#[when("clicks in the viewport to place the copied solid")]
fn clicks_viewport_to_place_copied_solid(world: &mut ApplicationWorld) {
    move_and_click_viewport_placement(world, [30.0, 28.0, 0.0]);
}

#[then("the source occurrence still lists its Flush relationship")]
fn source_still_lists_flush(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser.occurrences[1]
            .relationships
            .iter()
            .any(|rel| rel.starts_with("Flush:")),
        "expected Component:2 to retain its Flush relationship"
    );
}

#[when("the user expands the new copied occurrence in the browser")]
fn expands_new_copied_occurrence_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    let copied = browser
        .occurrences
        .iter()
        .find(|occ| occ.name.contains("_CPY"))
        .expect("expected copied _CPY occurrence")
        .name
        .clone();
    let run = world.run_in_window(MODEL_WINDOW, &copied);
    let arrow = [
        run.minimum[0] - 10.0,
        (run.minimum[1] + run.maximum[1]) * 0.5,
    ];
    click_at(world, diagnostics::pointer_pixels(arrow));
}

#[then("the new occurrence shows Representations, Model State and Origin entries")]
fn new_occurrence_shows_entries(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(MODEL_WINDOW));
    for expected in ["Representations", "ModelState", "Origin"] {
        assert!(
            text.contains(expected),
            "expected {expected} under expanded copied occurrence, saw {text}"
        );
    }
}

#[then("no Flush relationship is listed under the new occurrence")]
fn no_flush_under_new_occurrence(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    let copied = browser
        .occurrences
        .iter()
        .find(|occ| occ.name.contains("_CPY"))
        .expect("expected copied _CPY occurrence");
    assert!(
        copied.relationships.is_empty(),
        "expected no Flush relationship under copied occurrence, saw {:?}",
        copied.relationships
    );
}
