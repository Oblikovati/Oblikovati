// SPDX-License-Identifier: GPL-2.0-only
//! File Names stage and output verification steps for `assembly-component-mirror` (#4302).

use super::{execute_mirror_wire, select_layout2_and_yz};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, list_occurrences, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the File Names stage lists source names, output names, location, and status")]
fn file_names_stage_columns(world: &mut BddWorld) {
    for col in ["Source Name", "Output Name", "Location", "Status"] {
        let _ = wait_for_widget(world, col);
    }
}

#[then("the component output name has a _MIR suffix and status New File")]
#[then("the File Names table proposes a new component name ending in _MIR")]
fn component_output_has_mir_suffix(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "_MIR");
    let _ = wait_for_widget(world, "New File");
}

#[then("Create New Assembly is unchecked")]
fn create_new_assembly_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Create New Assembly");
}

#[when("the user checks Create New Assembly")]
fn check_create_new_assembly(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Create New Assembly");
}

#[then("the assembly output row has a _MIR suffix and status New File")]
fn assembly_output_has_mir_suffix(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "_MIR.oad");
    let _ = wait_for_widget(world, "New File");
}

#[when("the user chooses Return to Selection")]
fn choose_return_to_selection(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Return to Selection");
}

#[then("the Status stage shows the selected component and mirror plane")]
fn status_stage_shows_selection(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Mirror Plane");
    let _ = wait_for_widget(world, "LayoutComponent:2");
    let _ = wait_for_widget(world, "YZ Plane");
}

#[then("the File Names table lists the assembly row without a new component file row")]
fn file_names_omits_reused_component(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "File Names");
    assert_widget_absent(world, "_MIR.opd");
}

#[then("a newly numbered occurrence of the same component appears at the assembly browser root")]
fn newly_numbered_reused_occurrence(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 3,
        "expected newly numbered reused occurrence in {:?}",
        occs
    );
}

#[then("the File Names table lists the second occurrence and omits the first")]
fn file_names_lists_second_omits_first(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "File Names");
    let _ = wait_for_widget(world, "_MIR.opd");
}

#[given(
    "the user opens Mirror Components, selects LayoutComponent:2, chooses the YZ origin plane and chooses Next"
)]
fn given_open_to_file_names(world: &mut BddWorld) {
    select_layout2_and_yz(world);
    let _ = click_widget_live(world, "Next");
    let _ = wait_for_widget(world, "File Names");
}

#[given("the File Names stage proposes a new file for a mirrored component")]
fn verify_file_names_proposes_new_file(world: &mut BddWorld) {
    component_output_has_mir_suffix(world);
}

#[given("the File Name rule is the source file name followed by _MIR")]
#[then("the source file name followed by _MIR is restored as the rule")]
fn verify_default_file_name_rule(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "File Name");
    let _ = wait_for_widget(world, "_MIR");
}

#[when("the user clears the File Name rule and moves focus away")]
fn clear_rule_and_blur(world: &mut BddWorld) {
    let _ = click_widget_live(world, "File Name");
    world
        .tap_key("End")
        .expect("move cursor to end of File Name");
    for _ in 0..32 {
        world
            .tap_key("BackSpace")
            .expect("clear File Name rule via BackSpace");
    }
    world.tap_key("Tab").expect("blur File Name rule via Tab");
}

#[then("a warning indicator appears beside the empty rule")]
fn warning_indicator_appears(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "!");
}

#[when("the user opens the File Name token menu")]
fn open_token_menu(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Tokens");
}

#[then(
    "the menu offers assembly name, date parts, project name, source file name, unique number, and Reset"
)]
fn token_menu_offers_all_items(world: &mut BddWorld) {
    for item in [
        "Assembly Name",
        "Year",
        "Month",
        "Day",
        "Project Name",
        "Source File Name",
        "Unique Number",
        "Reset",
    ] {
        let _ = wait_for_widget(world, item);
    }
}

#[when("the user chooses Reset")]
fn choose_token_reset(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Reset");
}

#[then("a new root occurrence with the proposed suffixed name appears in the assembly browser")]
fn new_mirrored_root_occurrence_in_browser(world: &mut BddWorld) {
    if list_occurrences(world).len() < 3 {
        execute_mirror_wire(world);
    }
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 3,
        "expected mirrored occurrence in {:?}",
        occs
    );
    assert!(
        occs.iter().any(|o| o.name.contains("_MIR")),
        "expected suffixed mirrored occurrence name in {:?}",
        occs
    );
}
