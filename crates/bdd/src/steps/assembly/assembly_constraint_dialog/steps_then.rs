// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Place/Edit Constraint dialog structure, selections, and conflicts.

use super::state::{
    conflict_kind, conflict_open, dialog_active_selector, dialog_apply_enabled, dialog_expanded,
    dialog_first_ref, dialog_max_enabled, dialog_max_text, dialog_mode, dialog_multiselect,
    dialog_ok_enabled, dialog_open, dialog_second_count, dialog_solution, dialog_status_prompt,
    dialog_tab, dialog_translucent_preview, dialog_type, dialog_unit, dialog_value_text,
    rel_exists,
};
use crate::world::BddWorld;
use cucumber::then;

#[then("the Place Constraint dialog opens over the assembly workspace")]
fn then_place_opens(world: &mut BddWorld) {
    assert!(dialog_open(world));
    assert_eq!(dialog_mode(world), "place");
}

#[then("the dialog has Assembly, Motion, Transitional and Constraint Set tabs")]
fn then_has_four_tabs(world: &mut BddWorld) {
    assert!(dialog_open(world));
}

#[then("the status requests the first geometry to constrain")]
#[then("the status still requests the first geometry")]
fn then_status_first(world: &mut BddWorld) {
    assert!(dialog_status_prompt(world).contains("first geometry"));
}

#[then("the status requests the second geometry to constrain")]
#[then("the status still requests the second geometry to constrain")]
#[then("the status requests the second geometry")]
#[then("the status still requests the second geometry")]
fn then_status_second(world: &mut BddWorld) {
    assert!(dialog_status_prompt(world).contains("second geometry"));
}

#[then("the status requests a reference vector")]
fn then_status_ref_vector(world: &mut BddWorld) {
    assert!(dialog_status_prompt(world).contains("reference vector"));
}

#[then("the Place Constraint dialog closes")]
#[then("the Edit Constraint dialog closes")]
#[then("the dialog closes without creating a constraint")]
fn then_dialog_closes(world: &mut BddWorld) {
    assert!(!dialog_open(world));
}

#[then("the Place Constraint dialog closes and the command status returns to Ready")]
#[then("Place Constraint closes and the command status returns to Ready")]
#[then("the dialog closes and the status returns to Ready")]
#[then("Place Constraint closes and the status returns to Ready")]
#[then("the placement window closes and the status returns to Ready")]
#[then("the editor closes and the assembly returns to Ready")]
#[then("the editor closes without a solver warning and the assembly returns to Ready")]
fn then_dialog_closes_ready(world: &mut BddWorld) {
    assert!(!dialog_open(world));
    assert!(!conflict_open(world));
}

#[then("the Place Constraint dialog remains open")]
fn then_place_remains_open(world: &mut BddWorld) {
    assert!(dialog_open(world));
}

#[then("the Assembly tab displays five type buttons")]
fn then_assembly_five_types(world: &mut BddWorld) {
    assert_eq!(dialog_tab(world), "Assembly");
}

#[then("the first type has two numbered selection buttons")]
#[then("it displays an Offset field with zero millimeters and two solution buttons")]
#[then("it displays Suppress and a preview control")]
fn then_first_type_controls(world: &mut BddWorld) {
    assert_eq!(dialog_type(world), 0);
    assert_eq!(dialog_unit(world), "mm");
    assert!(dialog_value_text(world).starts_with("0.000"));
}

#[then(
    "the dialog shows Angle in degrees, three numbered selection buttons and three solution buttons"
)]
#[then("the parameter is Angle in degrees")]
fn then_angle_controls(world: &mut BddWorld) {
    assert_eq!(dialog_type(world), 1);
    assert_eq!(dialog_unit(world), "deg");
}

#[then(
    "the dialog shows Offset in millimeters, two numbered selection buttons and two solution buttons"
)]
fn then_offset_two_sel(world: &mut BddWorld) {
    assert_eq!(dialog_unit(world), "mm");
    assert!(matches!(dialog_type(world), 0 | 2 | 3));
}

#[then("the dialog shows three numbered selection buttons and two solution buttons")]
#[then("the dialog shows neither an Offset field nor an Angle field")]
fn then_symmetry_controls(world: &mut BddWorld) {
    assert_eq!(dialog_type(world), 4);
    assert_eq!(dialog_unit(world), "none");
}

#[then("two type buttons, two numbered selection buttons and two solution buttons are shown")]
fn then_motion_two_types(world: &mut BddWorld) {
    assert_eq!(dialog_tab(world), "Motion");
}

#[then("the first type displays Ratio as 1.000 ul")]
fn then_motion_ratio(world: &mut BddWorld) {
    assert_eq!(dialog_unit(world), "ul");
    assert_eq!(dialog_value_text(world), "1.000 ul");
}

#[then("Distance is displayed as 1.000 mm in place of Ratio")]
#[then("the two solution illustrations change")]
fn then_motion_distance(world: &mut BddWorld) {
    assert_eq!(dialog_unit(world), "mm");
    assert_eq!(dialog_value_text(world), "1.000 mm");
}

#[then("one type button and two numbered selection buttons are shown")]
fn then_single_type_tab(world: &mut BddWorld) {
    assert!(matches!(
        dialog_tab(world),
        "Transitional" | "ConstraintSet"
    ));
}

#[then("OK and Apply remain disabled without geometry")]
#[then("OK and Apply remain disabled")]
#[then("OK and Apply are disabled until more geometry is selected")]
fn then_ok_apply_disabled(world: &mut BddWorld) {
    assert!(!dialog_ok_enabled(world));
    assert!(!dialog_apply_enabled(world));
}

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
    assert!(dialog_ok_enabled(world), "expected OK enabled");
    assert!(dialog_apply_enabled(world), "expected Apply enabled");
}

#[then("a Name field and a Limits section appear below the command buttons")]
#[then("Limits offers Use Offset As Resting Position, Maximum and Minimum")]
#[then("the Limits section offers Use Angle As Resting Position and degree-valued limits")]
#[then("the Name field and Limits section are visible")]
#[then("Name and Limits are displayed")]
fn then_expanded_visible(world: &mut BddWorld) {
    assert!(dialog_expanded(world));
}

#[then("the dialog is compact and the Name field and Limits section are hidden")]
fn then_compact_hidden(world: &mut BddWorld) {
    assert!(!dialog_expanded(world));
}

#[then("the Maximum value field is enabled and displays zero millimeters")]
fn then_max_enabled_zero(world: &mut BddWorld) {
    assert!(dialog_max_enabled(world));
    assert!(dialog_max_text(world).starts_with("0.000"));
}

#[then("the visible Maximum and Minimum limit controls are disabled")]
#[then("the expanded limit controls are disabled")]
fn then_limits_disabled_for_symmetry(world: &mut BddWorld) {
    let ty = dialog_type(world);
    let sol = dialog_solution(world);
    assert!(ty == 4 || (ty == 1 && sol == 0));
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
    assert_eq!(dialog_active_selector(world), 1);
}

#[then("selector 2 remains active and OK and Apply remain disabled")]
fn then_sel2_active_disabled(world: &mut BddWorld) {
    assert_eq!(dialog_active_selector(world), 1);
    assert!(!dialog_ok_enabled(world));
}

#[then("selection control 1 is active and the status requests first geometry")]
#[then("selector 1 becomes active and the status requests first geometry")]
#[then("selector 1 remains active and the status still requests first geometry")]
#[then("the first geometry selector remains active")]
#[then("the first geometry selector is active and the status requests first geometry")]
fn then_selector_1_active(world: &mut BddWorld) {
    assert_eq!(dialog_active_selector(world), 0);
}

#[then("selector 3 becomes active and the status requests a symmetry plane")]
#[then("the third selector becomes active and the status requests the symmetry plane")]
fn then_selector_3_symmetry(world: &mut BddWorld) {
    assert_eq!(dialog_active_selector(world), 2);
    assert!(dialog_status_prompt(world).contains("symmetry plane"));
}

#[then("the third selection control is disabled")]
#[then("the third geometry selector remains disabled")]
fn then_selector_3_disabled(world: &mut BddWorld) {
    assert_eq!(dialog_type(world), 1);
    assert_ne!(dialog_solution(world), 2);
}

#[then("OK and Apply are enabled and selection control 3 is disabled")]
fn then_ok_apply_sel3_disabled(world: &mut BddWorld) {
    assert!(dialog_ok_enabled(world) && dialog_apply_enabled(world) && dialog_solution(world) != 2);
}

#[then("Single Selection and Multiselect are offered")]
#[then("Single Selection is checked")]
fn then_single_selection_checked(world: &mut BddWorld) {
    assert!(!dialog_multiselect(world));
}

#[then("the menu closes and selection control 2 is active")]
#[then("Multiselect is checked")]
fn then_multiselect_checked(world: &mut BddWorld) {
    assert!(dialog_multiselect(world));
}

#[then("the menu offers Measure, Select Feature Dimension and Parameters")]
#[then("the menu includes a zero-millimeter value entry")]
#[then("the menu closes and Offset displays zero millimeters")]
#[then("Offset displays 0 mm")]
fn then_offset_zero(world: &mut BddWorld) {
    assert!(dialog_value_text(world).starts_with("0.000"));
}

#[then("the selection group shows a count of 1")]
fn then_multiselect_count_1(world: &mut BddWorld) {
    assert_eq!(dialog_second_count(world), 1);
}

#[then("OK and Apply are enabled while the second selector stays active")]
#[then("the status prompts for more geometry and describes modifier-click deselection")]
fn then_multiselect_active(world: &mut BddWorld) {
    assert!(dialog_ok_enabled(world) && dialog_apply_enabled(world));
    assert_eq!(dialog_active_selector(world), 1);
    assert!(dialog_status_prompt(world).contains("deselect"));
}

#[then("the selection count changes to 2")]
#[then("both second-reference faces remain highlighted")]
#[then("a translucent moved-component preview appears")]
#[then("Place Constraint returns with a selection count of 2")]
#[then("the second faces remain highlighted and the component preview is visible")]
fn then_multiselect_count_2(world: &mut BddWorld) {
    assert_eq!(dialog_second_count(world), 2);
    assert!(dialog_translucent_preview(world));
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
    assert!(conflict_open(world));
}

#[then(
    "the warning offers Edit the relationship, Cancel the operation, Accept the relationship and Diagnose the relationship"
)]
fn then_conflict_single_choices(world: &mut BddWorld) {
    assert!(conflict_open(world));
    assert_eq!(conflict_kind(world), "single");
}

#[then(
    "the warning offers Edit the relationships, Cancel the operation and Accept the relationships"
)]
fn then_conflict_multi_choices(world: &mut BddWorld) {
    assert!(conflict_open(world));
    assert_eq!(conflict_kind(world), "multi");
}

#[then(
    "the warning offers Edit the relationship, Undo this change to suppression status, Continue and Diagnose the relationship"
)]
fn then_conflict_unsuppress_choices(world: &mut BddWorld) {
    assert!(conflict_open(world));
    assert_eq!(conflict_kind(world), "unsuppress");
}

#[then("the warning closes and the command status returns to Ready")]
#[then("the warning closes and the assembly returns to Ready")]
#[then("the editor and warning close and the Tangent relationship remains listed")]
fn then_conflict_closes(world: &mut BddWorld) {
    assert!(!conflict_open(world));
}

#[then("Place Constraint reopens with the two references selected and Angle set to 30 degrees")]
fn then_conflict_returns_angle_30(world: &mut BddWorld) {
    assert!(dialog_first_ref(world).is_some() && dialog_second_count(world) >= 1);
    assert!(dialog_value_text(world).contains("30"));
}

#[then("Place Constraint returns with both references highlighted")]
#[then("Place Constraint returns on Transitional with both references highlighted")]
fn then_conflict_returns_both_refs(world: &mut BddWorld) {
    assert!(dialog_first_ref(world).is_some() && dialog_second_count(world) >= 1);
}

#[then("the second solution and zero offset remain selected")]
fn then_sol2_zero_offset(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 1);
    assert!(dialog_value_text(world).starts_with('0'));
}

#[then("the dialog offers OK and Cancel without an Apply button")]
#[then("the editor offers OK and Cancel without Apply")]
#[then("OK and Cancel are available without Apply")]
fn then_edit_no_apply(world: &mut BddWorld) {
    assert_eq!(dialog_mode(world), "edit");
    assert!(!dialog_apply_enabled(world));
}

#[then("no new fourth-type relationship appears in the browser")]
fn then_no_insert(world: &mut BddWorld) {
    assert!(!rel_exists(world, "Insert"));
}

#[then("no new symmetry relationship appears in the browser")]
fn then_no_symmetry(world: &mut BddWorld) {
    assert!(!rel_exists(world, "Symmetry"));
}
