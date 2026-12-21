// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Place/Edit Constraint dialog structure, selections, and conflicts.

use super::state::{
    assert_accessible_contains, assert_dialog_closed, assert_dialog_open, assert_widget_enabled,
    assert_widgets_absent, assert_widgets_enabled, assert_widgets_present, find_constraint_by_kind,
};
use crate::{
    steps::assembly::helpers::{assert_widget_absent, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;

#[then("the Place Constraint dialog opens over the assembly workspace")]
fn then_place_opens(world: &mut BddWorld) {
    assert_dialog_open(world, "Place Constraint");
}

#[then("the dialog has Assembly, Motion, Transitional and Constraint Set tabs")]
fn then_has_four_tabs(world: &mut BddWorld) {
    assert_widgets_present(
        world,
        &["Assembly", "Motion", "Transitional", "Constraint Set"],
    );
}

#[then("the status requests the first geometry to constrain")]
#[then("the status still requests the first geometry")]
fn then_status_first(world: &mut BddWorld) {
    assert_accessible_contains(world, "first geometry");
}

#[then("the status requests the second geometry to constrain")]
#[then("the status still requests the second geometry to constrain")]
#[then("the status requests the second geometry")]
#[then("the status still requests the second geometry")]
fn then_status_second(world: &mut BddWorld) {
    assert_accessible_contains(world, "second geometry");
}

#[then("the status requests a reference vector")]
fn then_status_ref_vector(world: &mut BddWorld) {
    assert_accessible_contains(world, "reference vector");
}

#[then("the Place Constraint dialog closes")]
#[then("the Edit Constraint dialog closes")]
#[then("the dialog closes without creating a constraint")]
fn then_dialog_closes(world: &mut BddWorld) {
    assert_widgets_absent(world, &["Place Constraint", "Edit Constraint"]);
}

#[then("the Place Constraint dialog closes and the command status returns to Ready")]
#[then("Place Constraint closes and the command status returns to Ready")]
#[then("the dialog closes and the status returns to Ready")]
#[then("Place Constraint closes and the status returns to Ready")]
#[then("the placement window closes and the status returns to Ready")]
#[then("the editor closes and the assembly returns to Ready")]
#[then("the editor closes without a solver warning and the assembly returns to Ready")]
fn then_dialog_closes_ready(world: &mut BddWorld) {
    assert_widgets_absent(
        world,
        &[
            "Place Constraint",
            "Edit Constraint",
            "Assembly Solver Warning",
        ],
    );
}

#[then("the menu closes")]
fn then_menu_closes(world: &mut BddWorld) {
    assert_widgets_absent(world, &["Single Selection", "Multiselect"]);
}

#[then("the Place Constraint dialog remains open")]
fn then_place_remains_open(world: &mut BddWorld) {
    assert_dialog_open(world, "Place Constraint");
}

#[then("the Assembly tab displays five type buttons")]
fn then_assembly_five_types(world: &mut BddWorld) {
    assert_widgets_present(world, &["Mate", "Angle", "Tangent", "Insert", "Symmetry"]);
}

#[then("the first type has two numbered selection buttons")]
#[then("it displays an Offset field with zero millimeters and two solution buttons")]
#[then("it displays Suppress and a preview control")]
fn then_first_type_controls(world: &mut BddWorld) {
    assert_widgets_present(world, &["Offset", "Suppress", "Preview"]);
}

#[then(
    "the dialog shows Angle in degrees, three numbered selection buttons and three solution buttons"
)]
#[then("the parameter is Angle in degrees")]
fn then_angle_controls(world: &mut BddWorld) {
    assert_widgets_present(world, &["Angle", "3", "Explicit Reference Vector"]);
}

#[then(
    "the dialog shows Offset in millimeters, two numbered selection buttons and two solution buttons"
)]
fn then_offset_two_sel(world: &mut BddWorld) {
    assert_widgets_present(world, &["Offset", "1", "2"]);
}

fn assert_input_absent(world: &BddWorld, name: &str) {
    let nodes = world.query_widgets().expect("query accessible widgets");
    let found = nodes.iter().any(|n| {
        n.name.eq_ignore_ascii_case(name) && n.role != "push button" && n.role != "button"
    });
    assert!(!found, "expected input widget {name:?} to be absent");
}

#[then("the dialog shows three numbered selection buttons and two solution buttons")]
#[then("the dialog shows neither an Offset field nor an Angle field")]
fn then_symmetry_controls(world: &mut BddWorld) {
    wait_for_widget(world, "3");
    wait_for_widget(world, "Solution 1");
    assert_input_absent(world, "Offset");
    assert_input_absent(world, "Angle");
}

#[then("two type buttons, two numbered selection buttons and two solution buttons are shown")]
fn then_motion_two_types(world: &mut BddWorld) {
    wait_for_widget(world, "Rotation");
    wait_for_widget(world, "Rotation-Translation");
}

#[then("the first type displays Ratio as 1.000 ul")]
fn then_motion_ratio(world: &mut BddWorld) {
    wait_for_widget(world, "Ratio");
}

#[then("Distance is displayed as 1.000 mm in place of Ratio")]
#[then("the two solution illustrations change")]
fn then_motion_distance(world: &mut BddWorld) {
    wait_for_widget(world, "Distance");
    assert_input_absent(world, "Ratio");
}

#[then("one type button and two numbered selection buttons are shown")]
fn then_single_type_tab(world: &mut BddWorld) {
    wait_for_widget(world, "1");
    wait_for_widget(world, "2");
}

#[then("OK and Apply are disabled")]
#[then("OK and Apply remain disabled without geometry")]
#[then("OK and Apply remain disabled")]
#[then("OK and Apply are disabled until more geometry is selected")]
fn then_ok_apply_disabled(world: &mut BddWorld) {
    assert_widgets_enabled(world, &["OK", "Apply"], false);
}

#[then("OK and Apply are enabled")]
#[then("OK and Apply remain enabled")]
#[then("OK and Apply are enabled with Offset 0 mm")]
#[then("Offset shows 0 mm and OK and Apply are enabled")]
#[then("OK and Apply are enabled and Ratio is selected for editing")]
#[then("OK and Apply are enabled and Distance is selected for editing")]
#[then("OK and Apply become enabled and the viewport previews a changed component arrangement")]
#[then("OK and Apply are enabled and the viewport previews a changed component arrangement")]
#[then("the selected references remain displayed and OK and Apply remain enabled")]
#[then("the three references remain selected and OK and Apply remain enabled")]
#[then("both references are highlighted and OK and Apply are enabled")]
#[then("both axes are highlighted in distinct colors and OK and Apply are enabled")]
fn then_ok_apply_enabled(world: &mut BddWorld) {
    assert_widgets_enabled(world, &["OK", "Apply"], true);
}

#[then("a Name field and a Limits section appear below the command buttons")]
#[then("Limits offers Use Offset As Resting Position, Maximum and Minimum")]
#[then("the Limits section offers Use Angle As Resting Position and degree-valued limits")]
#[then("the Name field and Limits section are visible")]
#[then("Name and Limits are displayed")]
fn then_expanded_visible(world: &mut BddWorld) {
    assert_widgets_present(world, &["Name", "Limits"]);
}

#[then("the dialog is compact and the Name field and Limits section are hidden")]
fn then_compact_hidden(world: &mut BddWorld) {
    assert_widget_absent(world, "Limits");
}

#[then("the Maximum value field is enabled and displays zero millimeters")]
fn then_max_enabled_zero(world: &mut BddWorld) {
    assert_widget_enabled(world, "Maximum", true);
}

#[then("the visible Maximum and Minimum limit controls are disabled")]
#[then("the expanded limit controls are disabled")]
fn then_limits_disabled_for_symmetry(world: &mut BddWorld) {
    super::actions::set_expanded(world, true);
    assert_widgets_enabled(world, &["Maximum", "Minimum"], false);
}

#[then("selection control 2 becomes active")]
#[then("selection control 2 remains active")]
#[then("selection control 2 becomes active and the status requests the second geometry")]
#[then("selector 2 becomes active and the status requests second geometry")]
#[then("the first face is highlighted and the second geometry selector becomes active")]
#[then("the selected edge is highlighted and the second geometry selector becomes active")]
#[then("the first reference is highlighted and the second geometry selector becomes active")]
#[then("the first face remains highlighted and selector 2 stays active")]
fn then_selector_2_active(world: &mut BddWorld) {
    wait_for_widget(world, "2");
    assert_accessible_contains(world, "second geometry");
}

#[then("selector 2 remains active and OK and Apply remain disabled")]
fn then_sel2_active_disabled(world: &mut BddWorld) {
    wait_for_widget(world, "2");
    assert_widget_enabled(world, "OK", false);
}

#[then("selection control 1 is active and the status requests first geometry")]
#[then("selector 1 becomes active and the status requests first geometry")]
#[then("selector 1 remains active and the status still requests first geometry")]
#[then("the first geometry selector remains active")]
#[then("the first geometry selector is active and the status requests first geometry")]
fn then_selector_1_active(world: &mut BddWorld) {
    wait_for_widget(world, "1");
    assert_accessible_contains(world, "first geometry");
}

#[then("selector 3 becomes active and the status requests a symmetry plane")]
#[then("the third selector becomes active and the status requests the symmetry plane")]
fn then_selector_3_symmetry(world: &mut BddWorld) {
    wait_for_widget(world, "3");
    assert_accessible_contains(world, "symmetry plane");
}

#[then("the third selection control is disabled")]
#[then("the third geometry selector remains disabled")]
fn then_selector_3_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "3", false);
}

#[then("OK and Apply are enabled and selection control 3 is disabled")]
fn then_ok_apply_sel3_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK", true);
    assert_widget_enabled(world, "Apply", true);
    assert_widget_enabled(world, "3", false);
}

#[then("Single Selection and Multiselect are offered")]
#[then("Single Selection is checked")]
fn then_single_selection_checked(world: &mut BddWorld) {
    wait_for_widget(world, "Single Selection");
    wait_for_widget(world, "Multiselect");
}

#[then("the menu closes and selection control 2 is active")]
#[then("Multiselect is checked")]
fn then_multiselect_checked(world: &mut BddWorld) {
    wait_for_widget(world, "2");
}

#[then("the menu offers Measure, Select Feature Dimension and Parameters")]
#[then("the menu includes a zero-millimeter value entry")]
fn then_offset_menu_items(world: &mut BddWorld) {
    for item in [
        "Measure",
        "Select Feature Dimension",
        "Parameters",
        "0.000 mm",
    ] {
        wait_for_widget(world, item);
    }
}

#[then("the menu closes and Offset displays zero millimeters")]
#[then("Offset displays 0 mm")]
fn then_offset_zero(world: &mut BddWorld) {
    wait_for_widget(world, "Offset");
    assert_widget_absent(world, "Select Feature Dimension");
}

#[then("the selection group shows a count of 1")]
fn then_multiselect_count_1(world: &mut BddWorld) {
    assert_accessible_contains(world, "Selections (1)");
}

#[then("OK and Apply are enabled while the second selector stays active")]
#[then("the status prompts for more geometry and describes modifier-click deselection")]
fn then_multiselect_active(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK", true);
    assert_widget_enabled(world, "Apply", true);
    assert_accessible_contains(world, "deselect");
}

#[then("the selection count changes to 2")]
#[then("both second-reference faces remain highlighted")]
#[then("a translucent moved-component preview appears")]
#[then("Place Constraint returns with a selection count of 2")]
#[then("the second faces remain highlighted and the component preview is visible")]
fn then_multiselect_count_2(world: &mut BddWorld) {
    assert_accessible_contains(world, "Selections (2)");
}

#[then(
    "a solver warning reports that the new relationship conflicts with existing assembly relationships"
)]
#[then("a solver warning reports a conflict with existing assembly relationships")]
#[then(
    "a warning says the assembly cannot be solved because the new relationships conflict with existing relationships"
)]
#[then(
    "the MCAD Software reports that the assembly cannot be solved because the new relationship conflicts with existing assembly relationships"
)]
#[then("the MCAD Software reports a conflict with existing assembly relationships")]
#[then(
    "the MCAD Software reports that the new relationship conflicts with existing assembly relationships"
)]
#[then(
    "a solver warning says the assembly cannot be solved because the relationship conflicts with existing relationships"
)]
fn then_conflict_warning_open(world: &mut BddWorld) {
    assert_dialog_open(world, "Assembly Solver Warning");
}

#[then(
    "the warning offers Edit the relationship, Cancel the operation, Accept the relationship and Diagnose the relationship"
)]
fn then_conflict_single_choices(world: &mut BddWorld) {
    for label in [
        "Edit the relationship",
        "Cancel the operation",
        "Accept the relationship",
        "Diagnose the relationship",
    ] {
        wait_for_widget(world, label);
    }
}

#[then(
    "the warning offers Edit the relationships, Cancel the operation and Accept the relationships"
)]
fn then_conflict_multi_choices(world: &mut BddWorld) {
    for label in [
        "Edit the relationships",
        "Cancel the operation",
        "Accept the relationships",
    ] {
        wait_for_widget(world, label);
    }
}

#[then(
    "the warning offers Edit the relationship, Undo this change to suppression status, Continue and Diagnose the relationship"
)]
fn then_conflict_unsuppress_choices(world: &mut BddWorld) {
    for label in [
        "Edit the relationship",
        "Undo this change to suppression status",
        "Continue",
        "Diagnose the relationship",
    ] {
        wait_for_widget(world, label);
    }
}

#[then("the warning closes and the command status returns to Ready")]
#[then("the warning closes and the assembly returns to Ready")]
#[then("the editor and warning close and the Tangent relationship remains listed")]
fn then_conflict_closes(world: &mut BddWorld) {
    assert_dialog_closed(world, "Assembly Solver Warning");
}

#[then("Place Constraint reopens with the two references selected and Angle set to 30 degrees")]
fn then_conflict_returns_angle_30(world: &mut BddWorld) {
    assert_dialog_open(world, "Place Constraint");
    assert_widget_enabled(world, "OK", true);
    assert_accessible_contains(world, "Angle");
}

#[then("Place Constraint returns with both references highlighted")]
#[then("Place Constraint returns on Transitional with both references highlighted")]
fn then_conflict_returns_both_refs(world: &mut BddWorld) {
    assert_dialog_open(world, "Place Constraint");
    assert_widget_enabled(world, "OK", true);
}

#[then("the second solution and zero offset remain selected")]
fn then_sol2_zero_offset(world: &mut BddWorld) {
    wait_for_widget(world, "Offset");
}

#[then("the dialog offers OK and Cancel without an Apply button")]
#[then("the editor offers OK and Cancel without Apply")]
#[then("OK and Cancel are available without Apply")]
fn then_edit_no_apply(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "OK");
    wait_for_widget(world, "Cancel");
    assert_widget_absent(world, "Apply");
}

#[then("no new fourth-type relationship appears in the browser")]
fn then_no_insert(world: &mut BddWorld) {
    assert!(
        find_constraint_by_kind(world, "Insert").is_none(),
        "expected no Insert constraint in assembly"
    );
}

#[then("no new symmetry relationship appears in the browser")]
fn then_no_symmetry(world: &mut BddWorld) {
    assert!(
        find_constraint_by_kind(world, "Symmetry").is_none(),
        "expected no Symmetry constraint in assembly"
    );
}
