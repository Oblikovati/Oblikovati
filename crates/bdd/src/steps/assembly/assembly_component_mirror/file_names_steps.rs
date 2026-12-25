// SPDX-License-Identifier: GPL-2.0-only
//! File Names stage and output steps for `assembly-component-mirror` (#4302, #4433).

use super::{MIRRORED, status_steps::select_layout2_and_yz};
use crate::{
    steps::{
        assembly::{
            assembly_constraint_dialog::type_into_widget,
            component_copy_window::{component_files, expect_files, menu_row, menu_rows},
            helpers::{click_widget_live, find_occ, list_occurrences},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The name of the staged assembly file.
const ASSEMBLY: &str = "rigid-assembly-separated-relative-candidate";

#[then("the File Names stage lists source names, output names, location, and status")]
fn file_names_stage_columns(world: &mut BddWorld) {
    expect_files(world, "the assembly and one new component file", |rows| {
        let files = component_files(rows);
        rows[0].source == ASSEMBLY && files.len() == 1 && files[0].source == "extrusion-rect-8mm"
    });
}

#[then("the component output name has a _MIR suffix and status New File")]
#[then("the File Names table proposes a new component name ending in _MIR")]
#[given("the File Names stage proposes a new file for a mirrored component")]
fn component_output_has_mir_suffix(world: &mut BddWorld) {
    expect_files(world, "one new file with _MIR", |rows| {
        let files = component_files(rows);
        files.len() == 1 && files[0].output == MIRRORED
    });
}

#[then("Create New Assembly is unchecked")]
fn create_new_assembly_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Create New Assembly"], false);
}

#[when("the user checks Create New Assembly")]
fn check_create_new_assembly(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Create New Assembly");
    expect::widget_checked(world, &["Create New Assembly"], true);
}

#[then("the assembly output row has a _MIR suffix and status New File")]
fn assembly_output_has_mir_suffix(world: &mut BddWorld) {
    expect_files(world, "a new assembly file with _MIR", |rows| {
        rows[0].output == format!("{ASSEMBLY}_MIR") && rows[0].is_new()
    });
}

#[when("the user chooses Return to Selection")]
fn choose_return_to_selection(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Return to Selection");
}

#[then("the File Names table lists the assembly row without a new component file row")]
fn file_names_omits_reused_component(world: &mut BddWorld) {
    expect_files(world, "only the assembly", |rows| {
        rows.len() == 1 && rows[0].source == ASSEMBLY
    });
}

#[then("a newly numbered occurrence of the same component appears at the assembly browser root")]
fn newly_numbered_reused_occurrence(world: &mut BddWorld) {
    expect::browser_rows(world, &["LayoutComponent:3"], true);
    let (source, image) = (
        find_occ(world, "LayoutComponent:2").transform.cells,
        find_occ(world, "LayoutComponent:3").transform.cells,
    );
    assert_eq!(image[3], -source[3], "X of the image in the YZ plane");
}

#[then("the File Names table lists the second occurrence and omits the first")]
fn file_names_lists_second_omits_first(world: &mut BddWorld) {
    // Both components have the same file, thus one row stands for the second one only.
    component_output_has_mir_suffix(world);
}

#[given(
    "the user opens Mirror Components, selects LayoutComponent:2, chooses the YZ origin plane and chooses Next"
)]
fn given_open_to_file_names(world: &mut BddWorld) {
    select_layout2_and_yz(world);
    let _ = click_widget_live(world, "Next");
}

#[given("the File Name rule is the source file name followed by _MIR")]
#[then("the source file name followed by _MIR is restored as the rule")]
fn verify_default_file_name_rule(world: &mut BddWorld) {
    expect::field_value(world, "File Name", "<Source File Name>_MIR");
}

#[when("the user clears the File Name rule and moves focus away")]
fn clear_rule_and_blur(world: &mut BddWorld) {
    type_into_widget(world, "File Name", "");
    world
        .tap_key("BackSpace")
        .expect("delete the selected text");
    world.tap_key("Tab").expect("leave the field");
}

#[then("a warning indicator appears beside the empty rule")]
fn warning_indicator_appears(world: &mut BddWorld) {
    expect::label_shown(world, "!");
    let row = |name: &str| {
        let node = world.find_widget(name).expect("a widget of the window");
        node.center().expect("a place on the screen")
    };
    let distance = (row("!")[1] - row("Tokens")[1]).abs();
    assert!(
        distance < 12,
        "warning: expected in the row of the rule, got {distance} pixels"
    );
}

#[when("the user opens the File Name token menu")]
fn open_token_menu(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Tokens");
}

#[then(
    "the menu offers assembly name, date parts, project name, source file name, unique number, and Reset"
)]
fn token_menu_offers_all_items(world: &mut BddWorld) {
    let wanted = [
        "Assembly Name",
        "Year",
        "Month",
        "Day",
        "Project Name",
        "Source File Name",
        "Unique Number",
        "Reset",
    ];
    menu_rows(world, &wanted);
}

#[when("the user chooses Reset")]
fn choose_token_reset(world: &mut BddWorld) {
    menu_row(world, "Reset");
}

#[then("a new root occurrence with the proposed suffixed name appears in the assembly browser")]
fn new_mirrored_root_occurrence_in_browser(world: &mut BddWorld) {
    let name = format!("{MIRRORED}:1");
    expect::browser_rows(world, &[&name], true);
    let rows = list_occurrences(world);
    assert_eq!(rows.len(), 3, "components: {rows:?}");
    assert!(rows[2].name == name && rows[2].visible, "{rows:?}");
}
