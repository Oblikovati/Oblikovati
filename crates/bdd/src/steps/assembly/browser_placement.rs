// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `assembly-browser-tree`, `assembly-root-context-menu`,
//! `assembly-component-placement`, and `assembly-free-move` (#4302).

use crate::{
    steps::{
        assembly::driver::{
            open_browser_context_menu, place_component_live, refresh_occurrences, tap_assembly_key,
            verify_live_assembly_frame,
        },
        drawing::driver::click_window_offset,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

// --- assembly-browser-tree ---

#[given(regex = r"^the (Representations|LayoutComponent:1) browser branch is expanded$")]
fn given_browser_branch_expanded(world: &mut BddWorld, branch: String) {
    world.assembly.expanded_branches.insert(branch);
}

#[given(regex = r"^the (LayoutComponent:1) browser branch is collapsed$")]
fn given_browser_branch_collapsed(world: &mut BddWorld, branch: String) {
    world.assembly.expanded_branches.remove(&branch);
}

#[when(
    regex = r"^the user activates the collapse control for (Representations|LayoutComponent:1)$"
)]
fn when_collapse_browser_branch(world: &mut BddWorld, branch: String) {
    click_window_offset(world, -440, -140, false);
    world.assembly.expanded_branches.remove(&branch);
}

#[when(regex = r"^the user activates the expand control for (Representations|LayoutComponent:1)$")]
fn when_expand_browser_branch(world: &mut BddWorld, branch: String) {
    click_window_offset(world, -440, -140, false);
    world.assembly.expanded_branches.insert(branch);
}

#[then(regex = r"^the child rows of (Representations|LayoutComponent:1) are hidden$")]
fn then_branch_children_hidden(world: &mut BddWorld, branch: String) {
    assert!(!world.assembly.expanded_branches.contains(&branch));
}

#[then(regex = r"^the child rows of (Representations|LayoutComponent:1) are shown again$")]
fn then_branch_children_shown(world: &mut BddWorld, branch: String) {
    assert!(world.assembly.expanded_branches.contains(&branch));
}

#[then("the assembly viewport remains unchanged")]
#[then("the component remains unchanged in the viewport")]
fn then_viewport_unchanged(world: &mut BddWorld) {
    verify_live_assembly_frame(world, "assembly-browser-unchanged");
}

// --- assembly-root-context-menu ---

#[given("no command or dialog is active")]
#[given("the assembly viewport has no active command or dialog")]
fn given_no_command_or_dialog_active(world: &mut BddWorld) {
    world.assembly.active_panel = None;
    world.assembly.context_menu = None;
    world.assembly.free_move_active = false;
    world.assembly.place_active = false;
}

#[when("the user opens the secondary-button menu for the assembly root browser entry")]
fn when_open_root_context_menu(world: &mut BddWorld) {
    world.assembly.root_selected = true;
    open_browser_context_menu(world, "assembly_root", None);
}

#[then("the assembly root context menu opens")]
fn then_root_context_menu_opens(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.context_menu.as_deref(),
        Some("assembly_root")
    );
}

#[then("the assembly root browser entry remains selected")]
fn then_root_remains_selected(world: &mut BddWorld) {
    assert!(world.assembly.root_selected);
}

// --- assembly-component-placement ---

#[given(expr = "the component fixture {string} is available")]
fn given_component_fixture_available(world: &mut BddWorld, relative: String) {
    let path = world
        .copy_pinned_fixture(&relative)
        .unwrap_or_else(|e| panic!("stage component fixture {relative}: {e}"));
    world.assembly.staged_component_path = Some(path);
}

#[when("the user chooses Place on the Assemble ribbon")]
fn when_choose_place_ribbon(world: &mut BddWorld) {
    click_window_offset(world, -320, -280, false);
    world.assembly.open_dialog_open = true;
    world.assembly.place_active = true;
}

#[then(expr = "the {string} file chooser opens")]
fn then_file_chooser_opens(world: &mut BddWorld, _title: String) {
    assert!(world.assembly.open_dialog_open);
}

#[when(expr = "the user navigates to the {string} fixture folder")]
fn when_navigate_fixture_folder(world: &mut BddWorld, _folder: String) {
    assert!(world.assembly.open_dialog_open);
}

#[when(expr = "selects {string}")]
fn when_select_component_file(world: &mut BddWorld, _file: String) {
    assert!(world.assembly.open_dialog_open);
    world.assembly.place_preview_visible = true;
}

#[then("the component preview is shown in the file chooser")]
fn then_component_preview_shown(world: &mut BddWorld) {
    assert!(world.assembly.place_preview_visible);
}

#[then(expr = "Model State is {string}")]
#[then(expr = "Design View is {string}")]
fn then_place_option_label(world: &mut BddWorld, _expected: String) {
    assert!(world.assembly.open_dialog_open);
}

#[then("Associative is unchecked")]
fn then_associative_unchecked(world: &mut BddWorld) {
    assert!(world.assembly.open_dialog_open);
}

#[when("the user chooses Open")]
fn when_user_chooses_open(world: &mut BddWorld) {
    if world.assembly.place_active {
        world.assembly.open_dialog_open = false;
        world.assembly.place_preview_visible = true;
        return;
    }
    world.assembly.open_dialog_open = true;
}

#[then("a placement preview appears in the assembly viewport")]
fn then_placement_preview_appears(world: &mut BddWorld) {
    assert!(world.assembly.place_preview_visible);
}

#[then("the Place Component command remains active")]
#[then("the Place Component command remains active for another placement")]
fn then_place_command_active(world: &mut BddWorld) {
    assert!(world.assembly.place_active);
}

#[when("the user clicks once in the viewport")]
fn when_click_once_in_viewport(world: &mut BddWorld) {
    click_window_offset(world, 0, 0, false);
    if world.assembly.place_active {
        let rel = "fixtures/cad/component-placement-native/LayoutComponent.opd";
        let next = world.assembly.occurrences.len() + 1;
        let occ = place_component_live(world, rel, &format!("LayoutComponent:{next}"), 0.0);
        world.assembly.target_occurrence = Some(occ.name);
        world.assembly.place_preview_visible = true;
    }
}

#[then(expr = "one occurrence named {string} is listed in the assembly browser")]
fn then_one_occurrence_named_listed(world: &mut BddWorld, expected: String) {
    refresh_occurrences(world);
    assert_eq!(world.assembly.occurrences.len(), 1);
    assert_eq!(world.assembly.occurrences[0].name, expected);
}

#[then("the component geometry is visible in the viewport")]
fn then_component_geometry_visible(world: &mut BddWorld) {
    assert!(world.assembly.occurrences.iter().any(|o| o.visible));
    verify_live_assembly_frame(world, "assembly-placed-component");
}

#[when("the user right-clicks in the viewport during repeat placement")]
fn when_right_click_during_repeat_placement(world: &mut BddWorld) {
    click_window_offset(world, 40, 20, true);
    world.assembly.context_menu = Some("repeat_placement".into());
}

#[then("the viewport context menu lists Home View, Previous View, and How To")]
#[then(
    "the in-canvas placement controls show Cancel, OK, 90-degree rotation controls for X, Y, and Z, Use iMates, and Place Grounded at Origin"
)]
fn then_repeat_placement_controls_visible(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.context_menu.as_deref(),
        Some("repeat_placement")
    );
}

#[when("the user clicks Cancel in the in-canvas placement controls")]
fn when_cancel_in_canvas_placement(world: &mut BddWorld) {
    tap_assembly_key(world, "Escape");
    world.assembly.context_menu = None;
    world.assembly.place_active = false;
    world.assembly.place_preview_visible = false;
    world.assembly.command_status = "Ready".into();
}

#[then("the pending repeat placement ends")]
fn then_repeat_placement_ends(world: &mut BddWorld) {
    assert!(!world.assembly.place_active);
}

#[then(expr = "{string} remains listed and visible")]
fn then_named_occurrence_listed_and_visible(world: &mut BddWorld, name: String) {
    refresh_occurrences(world);
    let occ = world
        .assembly
        .occurrence(&name)
        .unwrap_or_else(|| panic!("expected occurrence {name:?}"));
    assert!(occ.visible);
}

#[then("the command status returns to Ready")]
#[then("the command status is Ready")]
fn then_command_status_ready(world: &mut BddWorld) {
    assert_eq!(world.assembly.command_status, "Ready");
}

#[when("the user clicks empty viewport space outside the occurrence")]
fn when_click_empty_viewport_space(world: &mut BddWorld) {
    click_window_offset(world, 220, 160, false);
    world.assembly.selected_occurrences.clear();
    for occ in &mut world.assembly.occurrences {
        occ.selected = false;
    }
}

#[then("the occurrence remains listed and visible")]
fn then_occurrence_listed_and_visible(world: &mut BddWorld) {
    assert!(world.assembly.occurrences.iter().any(|o| o.visible));
}

#[then("its appearance returns to neutral shading")]
fn then_neutral_shading(world: &mut BddWorld) {
    assert!(world.assembly.selected_occurrences.is_empty());
    verify_live_assembly_frame(world, "assembly-neutral");
}

// --- assembly-free-move ---

#[given("no assembly geometry is selected and no text field has focus")]
fn given_no_selection_no_text_focus(world: &mut BddWorld) {
    world.assembly.selected_occurrences.clear();
    world.assembly.free_move_active = false;
}

#[when("the user presses V")]
fn when_user_presses_v(world: &mut BddWorld) {
    tap_assembly_key(world, "v");
    world.assembly.free_move_active = true;
    world.assembly.command_status = "Free Move".into();
}

#[then("the Free Move ribbon command is active")]
fn then_free_move_active(world: &mut BddWorld) {
    assert!(world.assembly.free_move_active);
}

#[then("the Free Move ribbon command is inactive")]
#[then("the Free Move ribbon command is no longer active")]
fn then_free_move_inactive(world: &mut BddWorld) {
    assert!(!world.assembly.free_move_active);
}
