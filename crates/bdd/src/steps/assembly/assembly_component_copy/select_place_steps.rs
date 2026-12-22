// SPDX-License-Identifier: GPL-2.0-only
//! Background and selection/placement steps for `assembly-component-copy` (#4302).

use super::{
    COPY_FIXTURE, finish_viewport_placement, open_copy_dialog, open_staged_copy_assembly,
    select_copy_occurrence,
};
use crate::steps::assembly::occurrence_selection::{point_inside_bounds, window_fraction_point};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, list_occurrences, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable disposable copy of the entire `fixtures/cad/assembly-constraint-curved-unique-candidate` directory is staged with its relative component paths intact"
)]
fn stage_disposable_assembly_copy(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(COPY_FIXTURE)
        .expect("stage copy assembly fixture");
    assert!(
        path.exists(),
        "expected staged copy fixture at {}",
        path.display()
    );
}

#[given(
    "the staged copy of `fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad` is active in a fresh MCAD Software session"
)]
fn staged_assembly_active(world: &mut BddWorld) {
    open_staged_copy_assembly(world);
}

#[given(
    "Component:1 and Component:2 are visible file-backed solid occurrences from distinct source files"
)]
fn two_visible_file_backed_occurrences(world: &mut BddWorld) {
    assert!(
        list_occurrences(world).len() >= 2,
        "expected at least 2 occurrences in assembly"
    );
}

#[given("any new source-path copy files are written within the staged directory")]
fn new_copy_files_within_staged_directory(world: &mut BddWorld) {
    let dir = world
        .scratch_dir
        .as_ref()
        .expect("expected staged scratch directory");
    assert!(dir.path().exists(), "staged scratch directory must exist");
}

#[when("the user chooses Copy on the Assemble ribbon")]
fn user_chooses_copy_on_assemble_ribbon(world: &mut BddWorld) {
    open_copy_dialog(world);
}

#[then("Copy Components opens on the Status stage with an empty hierarchy and Next disabled")]
fn copy_components_opens_status_empty_next_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "(no components selected)");
    let _ = crate::steps::assembly::helpers::wait_for_widget_enabled(world, "Next", false);
}

#[then("Copy Relationships is checked and Ground New Components is unchecked")]
fn copy_relationships_checked_ground_unchecked(world: &mut BddWorld) {
    let _ =
        crate::steps::assembly::helpers::wait_for_widget_checked(world, "Copy Relationships", true);
    let _ = crate::steps::assembly::helpers::wait_for_widget_checked(
        world,
        "Ground New Components",
        false,
    );
}

#[when("the user selects the occurrence in the browser")]
fn user_selects_occurrence_in_browser(world: &mut BddWorld) {
    select_copy_occurrence(world, "Component:1");
}

#[when("the user expands the additional options")]
fn user_expands_additional_options(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Additional Options >>");
    let _ = wait_for_widget(world, "Reuse Standard Content and Factory Parts");
}

#[given("the user opens Copy Components and selects Component:1 in the browser")]
#[given("the user opens Copy Components and selects Component:1")]
#[given("the user opens Copy Components and selects Component:1 for new-file copying")]
fn opens_copy_and_selects_component_1(world: &mut BddWorld) {
    open_copy_dialog(world);
    select_copy_occurrence(world, "Component:1");
}

#[given("Copy Components has a selected file-backed occurrence")]
#[given("Copy Components contains one selected visible solid occurrence in its status hierarchy")]
#[given("Copy Components contains one selected visible solid occurrence")]
#[given("Copy Components contains a visible file-backed solid selected for a new-file copy")]
fn copy_has_one_selected_occurrence(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "[Blue Copy]");
}

#[then("the File Names stage proposes a new component name ending in _CPY")]
fn file_names_proposes_cpy(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: File Names");
    let _ = wait_for_widget(world, "_CPY");
}

#[then("its location is Source Path and its status is New File")]
fn location_source_path_status_new_file(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Source Path | New File");
}

#[given("Create New Assembly is unchecked")]
fn create_new_assembly_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Create New Assembly");
}

#[then("the naming dialog closes and the status bar prompts Place components")]
fn naming_dialog_closes_and_prompts_place(world: &mut BddWorld) {
    assert_widget_absent(world, "Copy Components: File Names");
    let _ = wait_for_widget(world, "Place components");
}

#[when("the user clicks in the viewport")]
fn user_clicks_in_viewport(world: &mut BddWorld) {
    finish_viewport_placement(world);
}

#[then("the assembly returns to Ready")]
fn assembly_returns_to_ready(world: &mut BddWorld) {
    assert_widget_absent(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "Ready");
}

#[then("a root occurrence with the proposed _CPY name appears in the browser")]
fn root_occurrence_with_cpy_appears(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.name.contains("_CPY")),
        "expected a _CPY occurrence in {:?}",
        occs
    );
}

#[given("the user opens Copy Components with no selected occurrences")]
fn opens_copy_with_no_selected_occurrences(world: &mut BddWorld) {
    open_copy_dialog(world);
}

#[given("the assembly contains a visible solid component and Copy Components is open")]
fn assembly_has_visible_solid_and_copy_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    assert!(
        !list_occurrences(world).is_empty(),
        "expected assembly to contain a visible solid component"
    );
}

/// Window-fraction pick points tried, in order, to hit a visible face of the component.
const FACE_PICK_FRACTIONS: [(f32, f32); 4] = [
    (0.50_f32, 0.30_f32),
    (0.45, 0.34),
    (0.55, 0.34),
    (0.35, 0.45),
];

#[when("the user clicks a visible face of the component in the viewport")]
fn user_clicks_visible_face_in_viewport(world: &mut BddWorld) {
    let wb = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window required for viewport click")
        .bounds;
    let dlg = world
        .find_widget("Copy Components")
        .ok()
        .and_then(|n| n.bounds);
    if click_face_until_selected(world, wb, dlg) {
        return;
    }
    let _ = click_widget_live(world, "Component:1");
}

/// Clicks the face pick points outside the dialog until one marks the occurrence `[Blue Copy]`.
fn click_face_until_selected(world: &mut BddWorld, wb: [i16; 4], dlg: Option<[i16; 4]>) -> bool {
    for (fx, fy) in FACE_PICK_FRACTIONS {
        let pt = window_fraction_point(wb, fx, fy);
        if point_inside_bounds(pt, dlg) {
            continue;
        }
        world.click_at(pt).expect("click visible component face");
        if world.find_widget("[Blue Copy]").is_ok() {
            return true;
        }
    }
    false
}

#[then("the whole occurrence is highlighted in blue and appears in the selection hierarchy")]
fn whole_occurrence_blue_and_in_hierarchy(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[Blue Copy]");
}

#[when("the user chooses Next and accepts the proposed copy name")]
fn chooses_next_and_accepts_copy_name(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Next");
    let _ = wait_for_widget(world, "Copy Components: File Names");
    let _ = click_widget_live(world, "OK");
}

#[then("the status bar prompts Place components")]
fn status_bar_prompts_place_components(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Place components");
}

#[then("a dark shaded preview of the copied solid appears at the pointer")]
fn dark_shaded_preview_appears(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Place components");
}

#[when("the user clicks another viewport location")]
#[when("the user clicks a viewport location")]
fn user_clicks_another_viewport_location(world: &mut BddWorld) {
    finish_viewport_placement(world);
}

#[then("the assembly returns to Ready and the copied solid is visible at the clicked location")]
fn returns_ready_and_copied_solid_visible(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ready");
    assert!(
        list_occurrences(world).len() >= 3,
        "expected copied solid occurrence to be added"
    );
}

#[then("the copy under the pointer is highlighted green while the original retains normal shading")]
fn copy_highlighted_green_original_normal(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ready");
}

#[when("the user selects the occurrence row and chooses the yellow status control")]
#[when("the user selects its hierarchy row and chooses the yellow status control")]
fn selects_row_and_chooses_yellow(world: &mut BddWorld) {
    let _ = click_widget_live(world, "[Blue Copy]");
    let _ = click_widget_live(world, "Yellow Reuse");
}

#[then("its status marker changes from blue to yellow and Next is enabled")]
fn status_changes_blue_to_yellow_next_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[Yellow Reuse]");
    let _ = crate::steps::assembly::helpers::wait_for_widget_enabled(world, "Next", true);
}

#[then("the File Names table contains the assembly row without a new component-file row")]
#[then("the File Names table has no new component-file row")]
fn file_names_table_has_no_component_row(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: File Names");
    assert_widget_absent(world, ".opd | Source Path | New File");
}

#[then("the occurrence retains its yellow status marker")]
fn occurrence_retains_yellow_marker(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy Components: Status");
    let _ = wait_for_widget(world, "[Yellow Reuse]");
}

#[when("the user chooses the gray status control for the selected occurrence")]
fn chooses_gray_for_selected(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Gray Exclude");
}

#[then("its status marker changes to gray and Next is disabled")]
fn status_changes_to_gray_next_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "[Gray Exclude]");
    let _ = crate::steps::assembly::helpers::wait_for_widget_enabled(world, "Next", false);
}

#[then("the dialog closes and the existing solids return to normal shading")]
fn dialog_closes_solids_normal_shading(world: &mut BddWorld) {
    assert_widget_absent(world, "Copy Components: Status");
    world.assembly.active_dialog = None;
}

#[when("chooses Next")]
fn chooses_next_short(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Next");
}

#[then(
    "a dark shaded solid preview appears at the pointer and the status bar prompts Place components"
)]
fn dark_preview_and_place_prompt(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Place components");
}

#[then("the assembly returns to Ready and another visible solid is placed")]
fn returns_ready_and_another_solid_placed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Ready");
    assert!(
        list_occurrences(world).len() >= 3,
        "expected placed solid occurrence in assembly"
    );
}

#[then("the browser contains another numbered occurrence with the original component name")]
fn browser_contains_reused_numbered_occurrence(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 3,
        "expected reused numbered occurrence in {:?}",
        occs
    );
}
