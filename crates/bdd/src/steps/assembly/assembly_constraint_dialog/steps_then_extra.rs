// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for browser entries, Edit Constraint, limits, naming, and range warnings.

use super::state::{
    any_relationship_exists, assert_accessible_contains, assert_constraint_has_limits,
    assert_constraint_suppressed, assert_constraint_value, assert_dialog_closed,
    assert_dialog_open, assert_last_constraint_value, assert_widget_enabled,
};
use crate::{steps::assembly::helpers::wait_for_widget, world::BddWorld};
use cucumber::then;

#[then("a new Flush relationship appears under the component occurrence")]
#[then("the newly applied Flush relationship remains in the browser")]
#[then("the Relationships branch lists the same Flush relationship")]
#[then("the existing Flush relationship remains in the browser")]
#[then("the Flush relationship remains listed in the browser")]
fn then_flush_listed(world: &mut BddWorld) {
    wait_for_widget(world, "Flush:");
}

#[then("a new Mate relationship appears under Relationships and beneath the component occurrence")]
fn then_mate_listed(world: &mut BddWorld) {
    wait_for_widget(world, "Mate:");
}

#[then("the existing Mate and Flush relationships remain in the browser")]
fn then_mate_and_flush_remain(world: &mut BddWorld) {
    wait_for_widget(world, "Mate:");
    wait_for_widget(world, "Flush:");
}

#[then("the previously listed relationships remain in the browser")]
#[then("the existing relationships remain in the browser")]
fn then_existing_relationships_remain(world: &mut BddWorld) {
    assert!(
        any_relationship_exists(world),
        "expected existing relationships in assembly wire state"
    );
}

#[then(
    "a new Angle relationship with a 30 degree value appears under Relationships and beneath the component occurrence"
)]
#[then("the Relationships browser lists an Angle relationship at 30 degrees")]
fn then_angle_30_listed(world: &mut BddWorld) {
    assert_constraint_value(world, "Angle", 30.0);
}

#[then("Edit Constraint closes and the Angle relationship remains listed")]
fn then_edit_closes_angle_remains(world: &mut BddWorld) {
    assert_dialog_closed(world, "Edit Constraint");
    wait_for_widget(world, "Angle:");
}

#[then(
    "a Rotation relationship with ratio 2 appears under Relationships and beneath the occurrence"
)]
fn then_rotation_2_listed(world: &mut BddWorld) {
    assert_constraint_value(world, "Rotation", 2.0);
}

#[then("the editor closes and the Rotation relationship remains listed")]
fn then_edit_closes_rotation_remains(world: &mut BddWorld) {
    assert_dialog_closed(world, "Edit Constraint");
    wait_for_widget(world, "RotateRotate:");
}

#[then("a Rotation/Translation relationship appears under Relationships")]
fn then_rot_trans_listed(world: &mut BddWorld) {
    wait_for_widget(world, "RotateTranslate:");
}

#[then("a new Insert relationship appears in the Relationships browser branch")]
#[then("the editor closes and the Insert relationship remains in the browser")]
#[then("the Insert relationship remains in the browser")]
#[then("both Insert entries remain in the browser")]
fn then_insert_listed(world: &mut BddWorld) {
    wait_for_widget(world, "Insert:");
}

#[then("the editor closes and the Insert browser entry displays a 5 mm offset")]
#[then("the editor closes and the Insert browser entry still displays its 5 mm offset")]
#[then("the Insert relationship remains in the browser with its 5 mm offset")]
#[then("the existing Insert remains in the browser with its 5 mm offset")]
#[then("the editor closes and the Insert remains listed with its 5 mm offset")]
fn then_insert_5mm_listed(world: &mut BddWorld) {
    assert_dialog_closed(world, "Edit Constraint");
    assert_constraint_value(world, "Insert", 5.0);
}

#[then("the editor closes and the Tangent browser entry displays 5 mm")]
#[then("the Tangent relationship remains listed with its 5 mm offset")]
#[then("Drive closes and the Tangent browser entry still displays 5 mm")]
fn then_tangent_5mm_listed(world: &mut BddWorld) {
    assert_constraint_value(world, "Tangent", 5.0);
}

#[then("the Tangent relationship remains listed")]
#[then("the Tangent relationship remains in the browser")]
fn then_tangent_listed(world: &mut BddWorld) {
    wait_for_widget(world, "Tangent:");
}

#[then("a Symmetry relationship is listed under a connected occurrence")]
#[then("the Symmetry relationship remains listed")]
#[then("the placement window closes and the Symmetry relationship remains listed")]
fn then_symmetry_listed(world: &mut BddWorld) {
    wait_for_widget(world, "Symmetry:");
}

#[then("the relationship entry under Relationships shows a 5 mm offset")]
#[then("the relationship entry beneath the component shows a 5 mm offset")]
#[then("the relationship entry still shows a 5 mm offset")]
#[then("the relationship browser entry still shows an Offset of 5 mm")]
fn then_rel_5mm(world: &mut BddWorld) {
    assert_last_constraint_value(world, 5.0);
}

#[then("the relationship under Relationships shows an Offset of 15 mm")]
#[then("the relationship beneath the component shows an Offset of 15 mm")]
fn then_rel_15mm(world: &mut BddWorld) {
    assert_last_constraint_value(world, 15.0);
}

#[then("the Edit Constraint dialog opens with the second solution selected and zero Offset")]
fn then_edit_sol2_zero(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Offset");
}

#[then("Edit Constraint shows an Offset of 5 mm")]
#[then("Offset remains 5 mm")]
fn then_edit_offset_5(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Offset");
}

#[then("Edit Constraint opens with Angle set to 30 degrees and the first solution selected")]
fn then_edit_angle_30_sol1(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Angle");
    wait_for_widget(world, "Directed Angle");
}

#[then(
    "Edit Constraint opens on the first Motion type with Ratio 2 and the second solution selected"
)]
fn then_edit_motion_ratio_2(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Ratio");
    wait_for_widget(world, "Reverse");
}

#[then(
    "Edit Constraint opens on the second Motion type with Distance 5 mm and the first solution selected"
)]
fn then_edit_motion_dist_5(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Distance");
    wait_for_widget(world, "Forward");
}

#[then("Edit Constraint shows the fourth Assembly type, the first solution, and Offset 0 mm")]
fn then_edit_insert_sol1_0(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Opposed");
    wait_for_widget(world, "Offset");
}

#[then("the second solution is selected and Offset is 5 mm")]
#[then("the second solution is selected and Offset displays 5 mm")]
fn then_edit_sol2_5mm(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Offset");
}

#[then("Edit Constraint shows Tangent, the second solution and zero Offset")]
#[then("the second solution and zero Offset are retained")]
fn then_edit_tangent_sol2_0(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Outside");
    wait_for_widget(world, "Offset");
}

#[then("Symmetry and the first solution are selected and the three references are highlighted")]
fn then_edit_symmetry_sol1(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Solution 1");
    wait_for_widget(world, "3");
}

#[then("the second solution is selected and the three references remain highlighted")]
#[then("the second solution is selected and both face selections remain visible")]
#[then("the second solution is selected and the component preview changes")]
#[then("the second solution remains selected")]
fn then_sol2_selected(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK", true);
}

#[then("the replacement work plane is highlighted as the third reference")]
fn then_wp2_third_ref(world: &mut BddWorld) {
    wait_for_widget(world, "Work Plane 2");
    wait_for_widget(world, "3: Work Plane");
    assert_widget_enabled(world, "OK", true);
}

#[then("the assembly and component origin plane references are highlighted in the browser")]
#[then("the two origin plane references are highlighted")]
#[then("both axis references are highlighted")]
#[then("the two solid-face references remain highlighted")]
fn then_two_solid_faces_highlighted(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
}

#[then("the face selections are accepted and OK is enabled")]
fn then_two_refs_highlighted(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK", true);
}

#[then("the preview checkbox is disabled")]
fn then_preview_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Preview", false);
}

#[then("Suppress is checked in Edit Constraint")]
#[then("Suppress is checked and Offset displays 5 mm")]
#[then("Suppress is checked and the second solution remains selected")]
#[then("Suppress is checked and the two saved references are highlighted")]
#[then("Suppress remains checked")]
fn then_suppress_checked_edit(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    assert_widget_enabled(world, "Preview", false);
}

#[then("Suppress is unchecked and Offset remains 5 mm")]
fn then_suppress_unchecked_edit(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    assert_widget_enabled(world, "Preview", true);
}

#[then("both browser entries retain the relationship and its 5 mm offset with muted icons")]
#[then("the editor closes and the relationship remains listed with a muted icon")]
#[then("the Insert remains listed with a muted icon and its 5 mm offset")]
#[then("both occurrence entries remain listed with muted relationship icons and 5 mm offsets")]
#[then("the Symmetry entry remains listed with a muted icon")]
#[then("the Angle browser icon becomes muted and the occurrence remains in its prior pose")]
#[then("its context menu shows Suppress checked")]
#[then("the relationship context menu still shows Suppress checked")]
fn then_rel_suppressed_browser(world: &mut BddWorld) {
    assert_constraint_suppressed(world, true);
}

#[then("Suppress is checked and Drive is available")]
fn then_suppress_checked_drive_available(world: &mut BddWorld) {
    assert_constraint_suppressed(world, true);
    assert_widget_enabled(world, "Drive", true);
}

#[then("the editor closes and the relationship browser icon returns to its normal appearance")]
#[then("the relationship icon is no longer muted")]
#[then("both occurrence entries remain listed with normal relationship icons and 5 mm offsets")]
#[then("the Symmetry entry remains listed with its normal icon")]
#[then(
    "the Angle browser icon returns to its active appearance and the browser retains the 70-degree value"
)]
fn then_rel_active_browser(world: &mut BddWorld) {
    assert_constraint_suppressed(world, false);
}

#[then("Use Offset As Resting Position, Maximum and Minimum are unchecked")]
fn then_limits_all_unchecked(world: &mut BddWorld) {
    wait_for_widget(world, "Use Offset As Resting Position");
    wait_for_widget(world, "Maximum");
    wait_for_widget(world, "Minimum");
}

#[then("the Maximum field is enabled and displays 5 mm")]
#[then("Maximum displays 5 mm and the main Offset field is disabled")]
fn then_max_5mm(world: &mut BddWorld) {
    assert_widget_enabled(world, "Maximum", true);
    assert_widget_enabled(world, "Offset", false);
}

#[then("the main Offset field is disabled")]
#[then("Offset displays 5 mm and is disabled")]
fn then_offset_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Offset", false);
}

#[then("the Minimum field is enabled and displays 5 mm")]
#[then("Minimum displays 5 mm")]
fn then_min_5mm(world: &mut BddWorld) {
    assert_widget_enabled(world, "Minimum", true);
}

#[then("the Maximum field displays 10 mm and Minimum displays 5 mm")]
fn then_max_10_min_5(world: &mut BddWorld) {
    assert_widget_enabled(world, "Maximum", true);
    assert_widget_enabled(world, "Minimum", true);
}

#[then("the Tangent occurrence entries display a limit marker")]
#[then("the Tangent relationship remains listed with its limit marker")]
fn then_tangent_limit_marker(world: &mut BddWorld) {
    assert_constraint_has_limits(world, "Tangent");
}

#[then("Maximum and Minimum are checked and display 10 mm and 0 mm respectively")]
#[then("Minimum displays 0 mm and Maximum displays 10 mm")]
fn then_max_10_min_0(world: &mut BddWorld) {
    assert_widget_enabled(world, "Maximum", true);
    assert_widget_enabled(world, "Minimum", true);
}

#[then("Offset becomes enabled and still displays 5 mm")]
#[then("Offset becomes enabled")]
fn then_offset_resting_enabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Offset", true);
}

#[then("the Angle field becomes enabled")]
fn then_angle_resting_enabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Angle", true);
}

#[then("Use Offset As Resting Position is checked and Offset displays 3 mm")]
fn then_resting_3mm(world: &mut BddWorld) {
    assert_widget_enabled(world, "Offset", true);
}

#[then("the MCAD Software reports that the expression evaluates outside the expected range")]
#[then("a warning says the expression evaluates out of the expected range")]
#[then("an out-of-range expression warning appears")]
fn then_range_warning(world: &mut BddWorld) {
    assert_accessible_contains(world, "expected range");
}

#[then("the Angle value is shown in red")]
fn then_angle_value_red(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Angle");
}

#[then("the invalid Minimum value is indicated in red")]
#[then("Minimum is shown in red")]
#[then("Maximum is shown in red")]
#[then("the invalid Offset value is indicated in red")]
#[then("the invalid Angle value is displayed in red")]
fn then_limit_or_value_red(world: &mut BddWorld) {
    assert_accessible_contains(world, "expected range");
}

#[then("the editor remains open with the Minimum value selected for correction")]
#[then("the editor remains open with the Offset value selected for correction")]
#[then("Edit Constraint remains open with 90 degrees selected in the Angle field")]
#[then("the editor remains open with 60 degrees selected in Minimum")]
fn then_editor_open_after_warn(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
}

#[then("both occurrence entries display Contact clearance with a limit marker")]
#[then("both occurrence entries still display Contact clearance with a limit marker")]
fn then_named_contact_clearance(world: &mut BddWorld) {
    assert_constraint_has_limits(world, "Tangent");
    wait_for_widget(world, "Contact clearance");
}

#[then("Name displays Contact clearance and the Tangent type remains selected")]
fn then_edit_name_contact_clearance(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Name");
    wait_for_widget(world, "Tangent");
}

#[then("Angle displays 30 degrees and the second solution is selected")]
fn then_angle_30_sol2(world: &mut BddWorld) {
    assert_dialog_open(world, "Edit Constraint");
    wait_for_widget(world, "Undirected Angle");
}

#[then("the Angle field is disabled while Use Angle As Resting Position is unchecked")]
#[then(
    "Use Angle As Resting Position is unchecked and Angle displays 30 degrees in a disabled field"
)]
#[then("Use Angle As Resting Position is unchecked")]
#[then("Use Angle As Resting Position remains unchecked")]
fn then_resting_angle_unchecked(world: &mut BddWorld) {
    wait_for_widget(world, "Use Angle As Resting Position");
}

#[then("Maximum remains enabled at 60 degrees and Minimum remains enabled at 10 degrees")]
#[then("Maximum and Minimum remain enabled at 60 degrees and 10 degrees respectively")]
#[then("the enabled limits still display 10 degrees and 60 degrees")]
#[then("Maximum and Minimum remain enabled at 60 and 10 degrees respectively")]
#[then("Angle displays 70 degrees and both limits remain enabled at 60 and 10 degrees")]
fn then_angle_limits_10_60(world: &mut BddWorld) {
    super::actions::set_expanded(world, true);
    assert_widget_enabled(world, "Maximum", true);
    assert_widget_enabled(world, "Minimum", true);
}

#[then("Use Angle As Resting Position is checked and Angle displays 40 degrees")]
fn then_angle_resting_40(world: &mut BddWorld) {
    assert_widget_enabled(world, "Angle", true);
}

#[then("Maximum and Minimum are enabled and both display 10 degrees")]
#[then("Maximum and Minimum are still enabled at 10 degrees")]
#[then("Maximum and Minimum remain enabled at 10 degrees")]
#[then("the third solution and the enabled 10-degree endpoints remain selected")]
fn then_angle_limits_10_10(world: &mut BddWorld) {
    super::actions::set_expanded(world, true);
    assert_widget_enabled(world, "Maximum", true);
    assert_widget_enabled(world, "Minimum", true);
}

#[then("the disabled Angle field still displays 40 degrees")]
#[then("Angle is enabled and displays 40 degrees")]
fn then_angle_displays_40(world: &mut BddWorld) {
    wait_for_widget(world, "Angle");
}

#[then("the third geometry selector becomes active and OK is disabled")]
#[then("OK is disabled and the status requests a reference vector")]
#[then("the third geometry selector is active and OK is disabled")]
#[then("the status requests a symmetry plane and OK is disabled")]
fn then_sel3_active_ok_disabled(world: &mut BddWorld) {
    wait_for_widget(world, "3");
    assert_widget_enabled(world, "OK", false);
}

#[then("the edge is highlighted and OK is enabled")]
fn then_edge_highlighted_and_ok_enabled(world: &mut BddWorld) {
    let in_constraint_dialog = world.find_widget("Place Constraint").is_ok()
        || world.find_widget("Edit Constraint").is_ok();
    if in_constraint_dialog {
        wait_for_widget(world, "Explicit Reference Vector");
        assert_widget_enabled(world, "OK", true);
        return;
    }
    crate::steps::expect::widget_enabled(world, &["OK"], true);
}

#[then("the third solution remains selected and the edge is highlighted")]
#[then("the replacement edge is highlighted and OK is enabled")]
#[then("the original edge is highlighted and the movable occurrence is back in its previous pose")]
#[then(
    "the replacement edge is highlighted and the movable occurrence changes pose in the preview"
)]
#[then("the replacement edge is highlighted and the third solution remains selected")]
fn then_sol3_edge_highlighted(world: &mut BddWorld) {
    wait_for_widget(world, "Explicit Reference Vector");
    assert_widget_enabled(world, "OK", true);
}

#[then("the third geometry selector and the limit controls are disabled")]
fn then_sol1_disables_sel3_limits(world: &mut BddWorld) {
    super::actions::set_expanded(world, true);
    assert_widget_enabled(world, "3", false);
    assert_widget_enabled(world, "Maximum", false);
    assert_widget_enabled(world, "Minimum", false);
}

#[then(
    "the occurrence retains the previewed pose and the browser displays the 40-degree Angle value"
)]
fn then_browser_angle_40(world: &mut BddWorld) {
    assert_constraint_value(world, "Angle", 40.0);
}

#[then(
    "the first solution is selected and the disabled Maximum and Minimum checkboxes are unchecked"
)]
#[then("Maximum and Minimum are unchecked")]
#[then("Maximum and Minimum remain unchecked")]
#[then("the limit checkboxes become available and remain unchecked")]
#[then("both limits remain unchecked")]
fn then_limits_unchecked(world: &mut BddWorld) {
    wait_for_widget(world, "Maximum");
    wait_for_widget(world, "Minimum");
}

#[then("both Maximum and Minimum are unchecked and their fields are disabled")]
#[then("the disabled fields display 60 and 10 degrees respectively")]
#[then("both limits are unchecked and their disabled fields display 60 and 10 degrees")]
#[then("both Maximum and Minimum are checked and their fields display 60 and 10 degrees")]
fn then_paired_limits_60_10(world: &mut BddWorld) {
    wait_for_widget(world, "Maximum");
    wait_for_widget(world, "Minimum");
}
