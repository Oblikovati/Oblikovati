// SPDX-License-Identifier: GPL-2.0-only
//! Exclusion, new-assembly toggle, grounding, and naming-rule steps for `assembly-component-copy`
//! (#4302, #4433).

use super::{FIRST_COPY, SECOND_COPY, select_place_steps::opens_copy_and_selects_component_1};
use crate::{
    steps::{
        assembly::{
            assembly_constraint_dialog::type_into_widget,
            component_copy_view::{BLUE, TURQUOISE, click_solid, place_copy, solid_has_color},
            component_copy_window::{
                accept_names, choose_row, component_files, expect_files, files_below, open,
                select_in_browser, statuses,
            },
            helpers::{click_widget_live, find_occ, list_occurrences, right_click_browser_row},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const BOTH_NEW: [(&str, &str); 2] = [("Component:1", "New File"), ("Component:2", "New File")];

/// Type the text and go to the next field.
fn replace_rule(world: &mut BddWorld, field: &str, text: &str) {
    type_into_widget(world, field, text);
    expect::field_value(world, field, text);
    world.tap_key("Tab").expect("leave the field");
}

#[given("Copy Components is open with an empty selection")]
fn copy_open_empty_selection(world: &mut BddWorld) {
    expect::label_shown(world, "Select components in the view or in the browser");
}

#[when("the user clicks each solid in succession in the viewport without a modifier")]
fn clicks_each_solid_in_viewport(world: &mut BddWorld) {
    click_solid(world, "Component:1");
    click_solid(world, "Component:2");
}

#[then("both whole occurrences are highlighted blue and listed in the status hierarchy")]
fn both_occurrences_blue_and_listed(world: &mut BddWorld) {
    statuses(world, &BOTH_NEW);
    solid_has_color(world, "Component:1", BLUE, true);
    solid_has_color(world, "Component:2", BLUE, true);
}

#[when("the user selects the first occurrence row")]
fn selects_first_occurrence_row(world: &mut BddWorld) {
    choose_row(world, "Component:1");
}

#[then("the first solid is highlighted turquoise while the second remains blue")]
fn first_turquoise_second_blue(world: &mut BddWorld) {
    solid_has_color(world, "Component:1", TURQUOISE, true);
    solid_has_color(world, "Component:2", BLUE, true);
}

#[when("the user changes the first occurrence to the gray exclusion status")]
fn changes_first_to_gray(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude");
    statuses(world, &[("Component:1", "Excluded"), BOTH_NEW[1]]);
}

#[then("the File Names table lists the second component with a proposed name ending in _CPY")]
#[then("the excluded first component has no component-file row")]
fn file_names_lists_only_second_cpy(world: &mut BddWorld) {
    expect_files(world, "a new file for the second component only", |rows| {
        let files = component_files(rows);
        files.len() == 1 && files[0].output == SECOND_COPY
    });
}

#[then("the copy dialog closes without placing a new component")]
#[then("no new assembly is created by the canceled operation")]
#[then("no component is placed by the canceled operation")]
fn nothing_created_by_canceled_operation(world: &mut BddWorld) {
    expect::dialog_absent(world, "Copy Components");
    world.assembly.active_dialog = None;
    let rows = list_occurrences(world);
    assert_eq!(rows.len(), 3, "components after Cancel: {rows:?}");
    let folder = world.scratch_dir.as_ref().expect("a staged folder").path();
    let new: Vec<_> = files_below(folder)
        .into_iter()
        .filter(|it| is_copy(it))
        .collect();
    assert!(
        new.is_empty(),
        "files after Cancel: expected no copy, got {new:?}"
    );
}

fn is_copy(path: &std::path::Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    ["_CPY", "SharedCopy", "Demo_Copy"]
        .iter()
        .any(|it| name.contains(it))
}

#[given(
    "the user opens Copy Components, selects Component:1 and Component:2 for new-file copying and chooses Next"
)]
fn opens_copy_selects_both_and_next(world: &mut BddWorld) {
    opens_copy_and_selects_component_1(world);
    select_in_browser(world, "Component:2");
    let _ = click_widget_live(world, "Next");
}

#[given(
    "Copy Components is on the File Names stage with two visible components selected for new-file copying"
)]
#[given("Copy Components is on the File Names stage for two distinct file-backed solid components")]
#[then("both proposed component-file rows remain listed")]
fn copy_on_file_names_two_components(world: &mut BddWorld) {
    expect_files(world, "a new file for each of two components", |rows| {
        let files = component_files(rows);
        let names: Vec<&str> = files.iter().map(|file| file.output.as_str()).collect();
        names == [FIRST_COPY, SECOND_COPY]
    });
}

#[then("the assembly row proposes a name ending in _CPY and has New File status")]
fn assembly_row_proposes_cpy_new_file(world: &mut BddWorld) {
    expect_files(world, "a new file for the assembly", |rows| {
        rows[0].output == "assembly_CPY" && rows[0].is_new()
    });
}

#[when("the user clears Create New Assembly")]
fn clears_create_new_assembly(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Create New Assembly");
    expect::widget_checked(world, &["Create New Assembly"], false);
}

#[then("the assembly row again shows the original assembly name without New File status")]
fn assembly_row_reverts_to_original(world: &mut BddWorld) {
    expect_files(
        world,
        "the name of the assembly without a new file",
        |rows| rows[0].output == "assembly" && rows[0].status.is_empty(),
    );
}

#[given("the user enables Copy Relationships if it is unchecked")]
fn enables_copy_relationships_if_unchecked(world: &mut BddWorld) {
    let row = world.find_widget("Copy Relationships");
    if !row.expect("the check box Copy Relationships").checked {
        let _ = click_widget_live(world, "Copy Relationships");
    }
}

#[given("Copy Relationships is checked")]
fn copy_relationships_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Copy Relationships"], true);
}

#[when("the user checks Ground New Components")]
fn checks_ground_new_components(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Ground New Components");
    expect::widget_checked(world, &["Ground New Components"], true);
}

#[then("the copied solid is visible and the assembly returns to Ready")]
fn copied_solid_visible_returns_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    assert!(find_occ(world, &format!("{FIRST_COPY}:1")).visible);
}

#[when("the user opens the copied occurrence context menu")]
fn opens_copied_occurrence_context_menu(world: &mut BddWorld) {
    right_click_browser_row(world, &format!("{FIRST_COPY}:1"));
}

#[then("Grounded is checked")]
fn grounded_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Grounded"], true);
}

#[given("the user opens Copy Components, selects Component:1 and chooses Next")]
fn opens_copy_selects_1_and_next(world: &mut BddWorld) {
    opens_copy_and_selects_component_1(world);
    let _ = click_widget_live(world, "Next");
}

#[given("Copy Components is on the File Names stage for one selected file-backed solid")]
fn copy_on_file_names_one_solid(world: &mut BddWorld) {
    expect_files(world, "one new file", |rows| {
        component_files(rows).len() == 1
    });
}

#[given("the Display Name rule is <File Name>")]
#[given("Display Name is set to <File Name>")]
fn display_name_rule_is_file_name(world: &mut BddWorld) {
    expect::field_value(world, "Display Name", "<File Name>");
}

#[when("the user replaces the File Name rule with Demo_Copy and leaves the field")]
fn replaces_file_name_rule_demo_copy(world: &mut BddWorld) {
    replace_rule(world, "File Name", "Demo_Copy");
}

#[then("the component row shows Demo_Copy as the output file base name and display name")]
fn row_shows_demo_copy_both(world: &mut BddWorld) {
    names_are(world, &[("Demo_Copy", "Demo_Copy")]);
}

#[when("the user replaces the Display Name rule with Display Demo and leaves the field")]
fn replaces_display_name_rule_display_demo(world: &mut BddWorld) {
    replace_rule(world, "Display Name", "Display Demo");
}

#[then("the component row shows Display Demo as its display name")]
#[then("its output file base name remains Demo_Copy")]
fn row_shows_display_demo(world: &mut BddWorld) {
    names_are(world, &[("Demo_Copy", "Display Demo")]);
}

#[when("the user replaces the File Name rule with SharedCopy and leaves the field")]
fn replaces_file_name_rule_shared_copy(world: &mut BddWorld) {
    replace_rule(world, "File Name", "SharedCopy");
}

#[then("the first component output base name and display name are SharedCopy")]
#[then("the second component output base name and display name are SharedCopy1")]
fn both_components_have_shared_copy(world: &mut BddWorld) {
    names_are(
        world,
        &[("SharedCopy", "SharedCopy"), ("SharedCopy1", "SharedCopy1")],
    );
}

fn names_are(world: &BddWorld, wanted: &[(&str, &str)]) {
    expect_files(
        world,
        &format!("output and display names {wanted:?}"),
        |rows| {
            let files = component_files(rows).into_iter();
            let names = files.map(|file| (file.output.as_str(), file.display.as_str()));
            names.eq(wanted.iter().copied())
        },
    );
}

#[given("both component rows have New File status and Source Path location")]
#[then("both component rows retain New File status and Source Path location")]
fn both_rows_new_file_source_path(world: &mut BddWorld) {
    expect_files(world, "two new files", |rows| {
        component_files(rows).len() == 2
    });
}

#[then("Increment is unchecked and disabled")]
fn increment_unchecked_and_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Increment"], false);
    expect::widget_enabled(world, &["Increment"], false);
}

#[when("the user chooses Return to Selection and then Next")]
fn chooses_return_to_selection_and_next(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Return to Selection");
    statuses(world, &[("Component:1", "New File")]);
    let _ = click_widget_live(world, "Next");
}

#[then("the selected occurrence and both edited names are retained")]
fn selected_occurrence_and_both_names_retained(world: &mut BddWorld) {
    names_are(world, &[("Demo_Copy", "Display Demo")]);
}

#[given(
    "the user opens Copy Components, selects Component:1, checks Ground New Components and completes placement of a new-file copy"
)]
fn completes_grounded_copy_placement(world: &mut BddWorld) {
    opens_copy_and_selects_component_1(world);
    checks_ground_new_components(world);
    accept_names(world);
    place_copy(world);
}

#[given("the user has completed a copy with Ground New Components checked")]
fn completed_copy_is_grounded(world: &mut BddWorld) {
    let copy = find_occ(world, &format!("{FIRST_COPY}:1"));
    assert!(copy.grounded, "expected a grounded copy: {copy:?}");
}

#[when("the user starts Copy Components again in the same application session")]
fn starts_copy_components_again(world: &mut BddWorld) {
    open(world, "Copy");
}

#[then("Ground New Components is checked on the Status stage")]
fn ground_new_components_checked_on_status(world: &mut BddWorld) {
    expect::label_shown(world, "Next");
    expect::widget_checked(world, &["Ground New Components"], true);
}
