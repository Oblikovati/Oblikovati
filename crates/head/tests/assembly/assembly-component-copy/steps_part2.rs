// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `features/assembly/assembly-component-copy` (Scenarios 6-10).
use super::super::*;
use super::setup::{
    COPY_WINDOW, MODEL_WINDOW, click_copy_control, click_occurrence_face_in_viewport,
    expect_placing_stage, expect_status_bar_text, has_triangle_color, is_blue, is_dark_preview,
    is_turquoise, move_and_click_viewport_placement, open_copy_components,
    select_browser_occurrence, set_copy_relationships, set_display_name_rule, set_file_name_rule,
    set_ground_new_components,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiCopyComponentsStage;
use oblikovati_model::assembly_copy::CopyComponentStatus;

// ── Scenario 6: Exclude one of two selected components ────────────────────────

#[given("the assembly contains two distinct visible file-backed solid components")]
fn assembly_has_two_distinct_solids(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(browser.occurrences.len() >= 2);
}

#[given("Copy Components is open with an empty selection")]
fn copy_open_empty_selection(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(copy.rows.is_empty());
}

#[when("the user clicks each solid in succession in the viewport without a modifier")]
fn clicks_each_solid_in_viewport(world: &mut ApplicationWorld) {
    click_occurrence_face_in_viewport(world, 0);
    click_occurrence_face_in_viewport(world, 1);
}

#[then("both whole occurrences are highlighted blue and listed in the status hierarchy")]
fn both_occurrences_blue_and_listed(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows.len(), 2);
    assert!(has_triangle_color(world, is_blue));
}

#[when("the user selects the first occurrence row")]
fn selects_first_occurrence_row(world: &mut ApplicationWorld) {
    click_copy_control(world, "Component:1");
}

#[then("the first solid is highlighted turquoise while the second remains blue")]
fn first_turquoise_second_blue(world: &mut ApplicationWorld) {
    assert!(has_triangle_color(world, is_turquoise));
    assert!(has_triangle_color(world, is_blue));
}

#[when("the user changes the first occurrence to the gray exclusion status")]
fn changes_first_to_gray(world: &mut ApplicationWorld) {
    click_copy_control(world, "GrayExclude");
}

#[then("Next remains enabled")]
fn next_remains_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Next"));
}

#[then("the File Names table lists the second component with a proposed name ending in _CPY")]
fn file_names_lists_second_cpy(world: &mut ApplicationWorld) {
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
    assert_eq!(copy_rows[0].occurrence_name, "Component:2");
    assert!(copy_rows[0].output_base_name.ends_with("_CPY"));
}

#[then("the excluded first component has no component-file row")]
fn excluded_first_has_no_row(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[0].status, CopyComponentStatus::Exclude);
    assert!(copy.rows[0].output_base_name.is_empty());
}

#[then("the copy dialog closes without placing a new component")]
fn copy_dialog_closes_no_new_component(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), super::setup::INITIAL_OCCURRENCES);
}

// ── Scenario 7: Toggle the new assembly output name ───────────────────────────

#[given(
    "the user opens Copy Components, selects Component:1 and Component:2 for new-file copying and chooses Next"
)]
fn opens_copy_selects_both_and_next(world: &mut ApplicationWorld) {
    open_copy_components(world);
    select_browser_occurrence(world, "Component:1");
    select_browser_occurrence(world, "Component:2");
    click_copy_control(world, "Next");
}

#[given(
    "Copy Components is on the File Names stage with two visible components selected for new-file copying"
)]
#[given("Copy Components is on the File Names stage for two distinct file-backed solid components")]
fn copy_on_file_names_two_components(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.stage, GuiCopyComponentsStage::FileNames);
    assert_eq!(copy.rows.len(), 2);
}

#[when("the user checks Create New Assembly")]
fn checks_create_new_assembly(world: &mut ApplicationWorld) {
    click_copy_control(world, "CreateNewAssembly");
}

#[then("the assembly row proposes a name ending in _CPY and has New File status")]
fn assembly_row_proposes_cpy_new_file(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(copy.create_new_assembly);
    assert!(copy.proposed_assembly_name.ends_with("_CPY"));
    let text = super::super::world::squeezed(&world.window_text(COPY_WINDOW));
    assert!(text.contains("_CPY.oad"));
}

#[then("both proposed component-file rows remain listed")]
fn both_component_rows_remain_listed(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(
        copy.rows
            .iter()
            .filter(|r| r.status == CopyComponentStatus::Copy)
            .count(),
        2
    );
}

#[when("the user clears Create New Assembly")]
fn clears_create_new_assembly(world: &mut ApplicationWorld) {
    click_copy_control(world, "CreateNewAssembly");
}

#[then("the assembly row again shows the original assembly name without New File status")]
fn assembly_row_reverts_to_original(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(!copy.create_new_assembly);
    let text = super::super::world::squeezed(&world.window_text(COPY_WINDOW));
    assert!(!text.contains("_CPY.oad"));
}

#[then("no new assembly is created by the canceled operation")]
#[then("no component is placed by the canceled operation")]
fn nothing_created_by_canceled_operation(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), super::setup::INITIAL_OCCURRENCES);
}

// ── Scenario 8: Ground a newly copied solid component ─────────────────────────

#[given("the user enables Copy Relationships if it is unchecked")]
fn enables_copy_relationships_if_unchecked(world: &mut ApplicationWorld) {
    set_copy_relationships(world, true);
}

#[given("Copy Relationships is checked")]
fn copy_relationships_is_checked(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert!(copy.copy_relationships);
}

#[when("the user checks Ground New Components")]
fn checks_ground_new_components(world: &mut ApplicationWorld) {
    set_ground_new_components(world, true);
}

#[when("chooses Next and accepts the proposed file name")]
#[when("chooses Next and accepts the proposed new-file name")]
fn chooses_next_and_accepts_file_name(world: &mut ApplicationWorld) {
    click_copy_control(world, "Next");
    click_copy_control(world, "OK");
}

#[then("a dark shaded copy preview follows the placement pointer")]
fn dark_copy_preview_follows_pointer(world: &mut ApplicationWorld) {
    expect_placing_stage(world);
    assert!(has_triangle_color(world, is_dark_preview));
}

#[then("the copied solid is visible and the assembly returns to Ready")]
fn copied_solid_visible_returns_ready(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    expect_status_bar_text(world, "Ready");
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(browser.occurrences.len() > super::setup::INITIAL_OCCURRENCES);
}

#[when("the user opens the copied occurrence context menu")]
fn opens_copied_occurrence_context_menu(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    let copied = browser
        .occurrences
        .iter()
        .find(|occ| occ.name.contains("_CPY"))
        .expect("expected copied _CPY occurrence")
        .name
        .clone();
    let center = world.run_in_window(MODEL_WINDOW, &copied).center();
    let pixel = diagnostics::pointer_pixels(center);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: pixel,
            modifiers: Default::default(),
        },
    )]);
    world.right_click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Grounded is checked")]
fn grounded_is_checked(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    let copied = browser
        .occurrences
        .iter()
        .find(|occ| occ.name.contains("_CPY"))
        .expect("expected copied _CPY occurrence");
    assert!(copied.grounded, "expected copied occurrence to be grounded");
    world.expect_text("Grounded");
}

// ── Scenario 9 & 10: Naming rules & session grounding retention ───────────────

#[given("the user opens Copy Components, selects Component:1 and chooses Next")]
fn opens_copy_selects_1_and_next(world: &mut ApplicationWorld) {
    open_copy_components(world);
    select_browser_occurrence(world, "Component:1");
    click_copy_control(world, "Next");
}

#[given("Copy Components is on the File Names stage for one selected file-backed solid")]
fn copy_on_file_names_one_solid(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.stage, GuiCopyComponentsStage::FileNames);
    assert_eq!(copy.rows.len(), 1);
}

#[given("the Display Name rule is <File Name>")]
#[given("Display Name is set to <File Name>")]
fn display_name_rule_is_file_name(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.display_name_rule, "<File Name>");
}

#[when("the user replaces the File Name rule with Demo_Copy and leaves the field")]
fn replaces_file_name_rule_demo_copy(world: &mut ApplicationWorld) {
    set_file_name_rule(world, "Demo_Copy");
}

#[then("the component row shows Demo_Copy as the output file base name and display name")]
fn row_shows_demo_copy_both(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[0].output_base_name, "Demo_Copy");
    assert_eq!(copy.rows[0].display_name, "Demo_Copy");
}

#[when("the user replaces the Display Name rule with Display Demo and leaves the field")]
fn replaces_display_name_rule_display_demo(world: &mut ApplicationWorld) {
    set_display_name_rule(world, "Display Demo");
}

#[then("the component row shows Display Demo as its display name")]
fn row_shows_display_demo(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[0].display_name, "Display Demo");
}

#[then("its output file base name remains Demo_Copy")]
fn output_file_base_remains_demo_copy(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.rows[0].output_base_name, "Demo_Copy");
}

#[when("the user chooses Return to Selection and then Next")]
fn chooses_return_to_selection_and_next(world: &mut ApplicationWorld) {
    click_copy_control(world, "ReturntoSelection");
    click_copy_control(world, "Next");
}

#[then("the selected occurrence and both edited names are retained")]
fn selected_occurrence_and_both_names_retained(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.stage, GuiCopyComponentsStage::FileNames);
    assert_eq!(copy.rows.len(), 1);
    assert_eq!(copy.rows[0].output_base_name, "Demo_Copy");
    assert_eq!(copy.rows[0].display_name, "Display Demo");
}

#[given(
    "the user opens Copy Components, selects Component:1, checks Ground New Components and completes placement of a new-file copy"
)]
fn completes_grounded_copy_placement(world: &mut ApplicationWorld) {
    open_copy_components(world);
    select_browser_occurrence(world, "Component:1");
    set_ground_new_components(world, true);
    click_copy_control(world, "Next");
    click_copy_control(world, "OK");
    move_and_click_viewport_placement(world, [0.0, 28.0, 0.0]);
}

#[given("the user has completed a copy with Ground New Components checked")]
fn user_completed_grounded_copy(world: &mut ApplicationWorld) {
    assert!(world.state().copy_components.is_none());
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(browser.occurrences.len() > super::setup::INITIAL_OCCURRENCES);
}

#[when("the user starts Copy Components again in the same application session")]
fn starts_copy_components_again(world: &mut ApplicationWorld) {
    open_copy_components(world);
}

#[then("Ground New Components is checked on the Status stage")]
fn ground_new_components_checked_on_status(world: &mut ApplicationWorld) {
    let copy = world
        .state()
        .copy_components
        .expect("expected Copy Components open");
    assert_eq!(copy.stage, GuiCopyComponentsStage::Status);
    assert!(copy.ground_new_components);
}
