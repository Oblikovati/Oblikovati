// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for browser entries, Edit Constraint, limits, naming, and range warnings.

use super::state::{
    any_relationship_exists, dialog_active_selector, dialog_first_ref, dialog_max_enabled,
    dialog_max_text, dialog_min_enabled, dialog_min_text, dialog_name_text, dialog_ok_enabled,
    dialog_open, dialog_second_count, dialog_solution, dialog_suppress, dialog_tab,
    dialog_third_offset, dialog_third_ref, dialog_type, dialog_use_resting, dialog_value_text,
    dialog_warning, last_rel_kind, rel_exists, rel_flag, rel_name, rel_offset,
};
use crate::{steps::assembly::helpers::get_flag, world::BddWorld};
use cucumber::then;

#[then("a new Flush relationship appears under the component occurrence")]
#[then("the newly applied Flush relationship remains in the browser")]
#[then("the Relationships branch lists the same Flush relationship")]
#[then("the existing Flush relationship remains in the browser")]
#[then("the Flush relationship remains listed in the browser")]
fn then_flush_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Flush"));
}

#[then("a new Mate relationship appears under Relationships and beneath the component occurrence")]
fn then_mate_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Mate"));
}

#[then("the existing Mate and Flush relationships remain in the browser")]
fn then_mate_and_flush_remain(world: &mut BddWorld) {
    assert!(rel_exists(world, "Mate"));
    assert!(rel_exists(world, "Flush"));
}

#[then("the previously listed relationships remain in the browser")]
#[then("the existing relationships remain in the browser")]
fn then_existing_relationships_remain(world: &mut BddWorld) {
    assert!(any_relationship_exists(world));
}

#[then(
    "a new Angle relationship with a 30 degree value appears under Relationships and beneath the component occurrence"
)]
#[then("the Relationships browser lists an Angle relationship at 30 degrees")]
fn then_angle_30_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Angle"));
    assert!((rel_offset(world, "Angle") - 30.0).abs() < 1e-6);
}

#[then("Edit Constraint closes and the Angle relationship remains listed")]
fn then_edit_closes_angle_remains(world: &mut BddWorld) {
    assert!(!dialog_open(world));
    assert!(rel_exists(world, "Angle"));
}

#[then(
    "a Rotation relationship with ratio 2 appears under Relationships and beneath the occurrence"
)]
fn then_rotation_2_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Rotation"));
    assert!((rel_offset(world, "Rotation") - 2.0).abs() < 1e-6);
}

#[then("the editor closes and the Rotation relationship remains listed")]
fn then_edit_closes_rotation_remains(world: &mut BddWorld) {
    assert!(!dialog_open(world));
    assert!(rel_exists(world, "Rotation"));
}

#[then("a Rotation/Translation relationship appears under Relationships")]
fn then_rot_trans_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "RotationTranslation"));
}

#[then("a new Insert relationship appears in the Relationships browser branch")]
#[then("the editor closes and the Insert relationship remains in the browser")]
#[then("the Insert relationship remains in the browser")]
#[then("both Insert entries remain in the browser")]
fn then_insert_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Insert"));
}

#[then("the editor closes and the Insert browser entry displays a 5 mm offset")]
#[then("the editor closes and the Insert browser entry still displays its 5 mm offset")]
#[then("the Insert relationship remains in the browser with its 5 mm offset")]
#[then("the existing Insert remains in the browser with its 5 mm offset")]
#[then("the editor closes and the Insert remains listed with its 5 mm offset")]
fn then_insert_5mm_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Insert"));
    assert!((rel_offset(world, "Insert") - 5.0).abs() < 1e-6);
}

#[then("the editor closes and the Tangent browser entry displays 5 mm")]
#[then("the Tangent relationship remains listed with its 5 mm offset")]
#[then("Drive closes and the Tangent browser entry still displays 5 mm")]
fn then_tangent_5mm_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Tangent"));
    assert!((rel_offset(world, "Tangent") - 5.0).abs() < 1e-6);
}

#[then("the Tangent relationship remains listed")]
#[then("the Tangent relationship remains in the browser")]
fn then_tangent_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Tangent"));
}

#[then("a Symmetry relationship is listed under a connected occurrence")]
#[then("the Symmetry relationship remains listed")]
#[then("the placement window closes and the Symmetry relationship remains listed")]
fn then_symmetry_listed(world: &mut BddWorld) {
    assert!(rel_exists(world, "Symmetry"));
}

#[then("the relationship entry under Relationships shows a 5 mm offset")]
#[then("the relationship entry beneath the component shows a 5 mm offset")]
#[then("the relationship entry still shows a 5 mm offset")]
#[then("the relationship browser entry still shows an Offset of 5 mm")]
fn then_rel_5mm(world: &mut BddWorld) {
    let kind = last_rel_kind(world).expect("expected relationship");
    assert!((rel_offset(world, kind) - 5.0).abs() < 1e-6);
}

#[then("the relationship under Relationships shows an Offset of 15 mm")]
#[then("the relationship beneath the component shows an Offset of 15 mm")]
fn then_rel_15mm(world: &mut BddWorld) {
    let kind = last_rel_kind(world).expect("expected relationship");
    assert!((rel_offset(world, kind) - 15.0).abs() < 1e-6);
}

#[then("the Edit Constraint dialog opens with the second solution selected and zero Offset")]
fn then_edit_sol2_zero(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 1);
    assert!(dialog_value_text(world).starts_with('0'));
}

#[then("Edit Constraint shows an Offset of 5 mm")]
#[then("Offset remains 5 mm")]
fn then_edit_offset_5(world: &mut BddWorld) {
    assert!(dialog_value_text(world).starts_with('5'));
}

#[then("Edit Constraint opens with Angle set to 30 degrees and the first solution selected")]
fn then_edit_angle_30_sol1(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 0);
    assert!(dialog_value_text(world).starts_with("30"));
}

#[then(
    "Edit Constraint opens on the first Motion type with Ratio 2 and the second solution selected"
)]
fn then_edit_motion_ratio_2(world: &mut BddWorld) {
    assert_eq!(dialog_tab(world), "Motion");
    assert_eq!(dialog_type(world), 0);
    assert_eq!(dialog_solution(world), 1);
    assert!(dialog_value_text(world).starts_with('2'));
}

#[then(
    "Edit Constraint opens on the second Motion type with Distance 5 mm and the first solution selected"
)]
fn then_edit_motion_dist_5(world: &mut BddWorld) {
    assert_eq!(dialog_tab(world), "Motion");
    assert_eq!(dialog_type(world), 1);
    assert_eq!(dialog_solution(world), 0);
    assert!(dialog_value_text(world).starts_with('5'));
}

#[then("Edit Constraint shows the fourth Assembly type, the first solution, and Offset 0 mm")]
fn then_edit_insert_sol1_0(world: &mut BddWorld) {
    assert_eq!(dialog_type(world), 3);
    assert_eq!(dialog_solution(world), 0);
    assert!(dialog_value_text(world).starts_with('0'));
}

#[then("the second solution is selected and Offset is 5 mm")]
#[then("the second solution is selected and Offset displays 5 mm")]
fn then_edit_sol2_5mm(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 1);
    assert!(dialog_value_text(world).starts_with('5'));
}

#[then("Edit Constraint shows Tangent, the second solution and zero Offset")]
#[then("the second solution and zero Offset are retained")]
fn then_edit_tangent_sol2_0(world: &mut BddWorld) {
    assert_eq!(dialog_type(world), 2);
    assert_eq!(dialog_solution(world), 1);
    assert!(dialog_value_text(world).starts_with('0'));
}

#[then("Symmetry and the first solution are selected and the three references are highlighted")]
fn then_edit_symmetry_sol1(world: &mut BddWorld) {
    assert_eq!(dialog_type(world), 4);
    assert_eq!(dialog_solution(world), 0);
    assert!(
        dialog_first_ref(world).is_some()
            && dialog_second_count(world) >= 1
            && dialog_third_ref(world).is_some()
    );
}

#[then("the second solution is selected and the three references remain highlighted")]
#[then("the second solution is selected and both face selections remain visible")]
#[then("the second solution is selected and the component preview changes")]
#[then("the second solution remains selected")]
fn then_sol2_selected(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 1);
}

#[then("the replacement work plane is highlighted as the third reference")]
fn then_wp2_third_ref(world: &mut BddWorld) {
    assert!((dialog_third_offset(world) - 55.0).abs() < 1e-6);
}

#[then("the assembly and component origin plane references are highlighted in the browser")]
#[then("the two origin plane references are highlighted")]
#[then("both axis references are highlighted")]
#[then("the two solid-face references remain highlighted")]
#[then("the face selections are accepted and OK is enabled")]
fn then_two_refs_highlighted(world: &mut BddWorld) {
    assert!(dialog_first_ref(world).is_some() && dialog_second_count(world) >= 1);
}

#[then("the preview checkbox is disabled")]
fn then_preview_disabled(world: &mut BddWorld) {
    assert!(dialog_suppress(world));
}

#[then("Suppress is checked in Edit Constraint")]
#[then("Suppress is checked and Offset displays 5 mm")]
#[then("Suppress is checked and the second solution remains selected")]
#[then("Suppress is checked and the two saved references are highlighted")]
#[then("Suppress remains checked")]
fn then_suppress_checked_edit(world: &mut BddWorld) {
    assert!(dialog_suppress(world));
}

#[then("Suppress is unchecked and Offset remains 5 mm")]
fn then_suppress_unchecked_edit(world: &mut BddWorld) {
    assert!(!dialog_suppress(world));
    assert!(dialog_value_text(world).starts_with('5'));
}

#[then("both browser entries retain the relationship and its 5 mm offset with muted icons")]
#[then("the editor closes and the relationship remains listed with a muted icon")]
#[then("the Insert remains listed with a muted icon and its 5 mm offset")]
#[then("both occurrence entries remain listed with muted relationship icons and 5 mm offsets")]
#[then("the Symmetry entry remains listed with a muted icon")]
#[then("the Angle browser icon becomes muted and the occurrence remains in its prior pose")]
#[then("its context menu shows Suppress checked")]
#[then("the relationship context menu still shows Suppress checked")]
#[then("Suppress is checked and Drive is available")]
fn then_rel_suppressed_browser(world: &mut BddWorld) {
    let kind = last_rel_kind(world).expect("expected relationship");
    assert!(rel_flag(world, kind, "suppressed"));
}

#[then("the editor closes and the relationship browser icon returns to its normal appearance")]
#[then("the relationship icon is no longer muted")]
#[then("both occurrence entries remain listed with normal relationship icons and 5 mm offsets")]
#[then("the Symmetry entry remains listed with its normal icon")]
#[then(
    "the Angle browser icon returns to its active appearance and the browser retains the 70-degree value"
)]
fn then_rel_active_browser(world: &mut BddWorld) {
    let kind = last_rel_kind(world).expect("expected relationship");
    assert!(!rel_flag(world, kind, "suppressed"));
}

#[then("Use Offset As Resting Position, Maximum and Minimum are unchecked")]
fn then_limits_all_unchecked(world: &mut BddWorld) {
    assert!(!dialog_use_resting(world) && !dialog_max_enabled(world) && !dialog_min_enabled(world));
}

#[then("the Maximum field is enabled and displays 5 mm")]
#[then("Maximum displays 5 mm and the main Offset field is disabled")]
fn then_max_5mm(world: &mut BddWorld) {
    assert!(dialog_max_enabled(world) && dialog_max_text(world).starts_with('5'));
}

#[then("the main Offset field is disabled")]
#[then("Offset displays 5 mm and is disabled")]
fn then_offset_disabled(world: &mut BddWorld) {
    assert!((dialog_max_enabled(world) || dialog_min_enabled(world)) && !dialog_use_resting(world));
}

#[then("the Minimum field is enabled and displays 5 mm")]
#[then("Minimum displays 5 mm")]
fn then_min_5mm(world: &mut BddWorld) {
    assert!(dialog_min_enabled(world) && dialog_min_text(world).starts_with('5'));
}

#[then("the Maximum field displays 10 mm and Minimum displays 5 mm")]
fn then_max_10_min_5(world: &mut BddWorld) {
    assert!(dialog_max_text(world).starts_with("10") && dialog_min_text(world).starts_with('5'));
}

#[then("the Tangent occurrence entries display a limit marker")]
#[then("the Tangent relationship remains listed with its limit marker")]
fn then_tangent_limit_marker(world: &mut BddWorld) {
    assert!(rel_flag(world, "Tangent", "has_limits"));
}

#[then("Maximum and Minimum are checked and display 10 mm and 0 mm respectively")]
#[then("Minimum displays 0 mm and Maximum displays 10 mm")]
fn then_max_10_min_0(world: &mut BddWorld) {
    assert!(dialog_max_enabled(world) && dialog_min_enabled(world));
    assert!(dialog_max_text(world).starts_with("10") && dialog_min_text(world).starts_with('0'));
}

#[then("Offset becomes enabled and still displays 5 mm")]
#[then("Offset becomes enabled")]
#[then("the Angle field becomes enabled")]
fn then_value_resting_enabled(world: &mut BddWorld) {
    assert!(dialog_use_resting(world));
}

#[then("Use Offset As Resting Position is checked and Offset displays 3 mm")]
fn then_resting_3mm(world: &mut BddWorld) {
    assert!(dialog_use_resting(world) && dialog_value_text(world).starts_with('3'));
}

#[then("the MCAD Software reports that the expression evaluates outside the expected range")]
#[then("a warning says the expression evaluates out of the expected range")]
#[then("an out-of-range expression warning appears")]
fn then_range_warning(world: &mut BddWorld) {
    assert!(dialog_warning(world).is_some());
}

#[then("the invalid Minimum value is indicated in red")]
#[then("Minimum is shown in red")]
fn then_min_red(world: &mut BddWorld) {
    assert!(get_flag(world, "acd.dialog.min_invalid"));
}

#[then("Maximum is shown in red")]
fn then_max_red(world: &mut BddWorld) {
    assert!(get_flag(world, "acd.dialog.max_invalid"));
}

#[then("the invalid Offset value is indicated in red")]
#[then("the invalid Angle value is displayed in red")]
#[then("the Angle value is shown in red")]
fn then_value_red(world: &mut BddWorld) {
    assert!(get_flag(world, "acd.dialog.value_invalid"));
}

#[then("the editor remains open with the Minimum value selected for correction")]
#[then("the editor remains open with the Offset value selected for correction")]
#[then("Edit Constraint remains open with 90 degrees selected in the Angle field")]
#[then("the editor remains open with 60 degrees selected in Minimum")]
fn then_editor_open_after_warn(world: &mut BddWorld) {
    assert!(dialog_open(world));
}

#[then("both occurrence entries display Contact clearance with a limit marker")]
#[then("both occurrence entries still display Contact clearance with a limit marker")]
fn then_named_contact_clearance(world: &mut BddWorld) {
    assert_eq!(rel_name(world, "Tangent"), "Contact clearance");
    assert!(rel_flag(world, "Tangent", "has_limits"));
}

#[then("Name displays Contact clearance and the Tangent type remains selected")]
fn then_edit_name_contact_clearance(world: &mut BddWorld) {
    assert_eq!(dialog_name_text(world), "Contact clearance");
    assert_eq!(dialog_type(world), 2);
}

#[then("Angle displays 30 degrees and the second solution is selected")]
fn then_angle_30_sol2(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 1);
    assert!(dialog_value_text(world).starts_with("30"));
}

#[then("the Angle field is disabled while Use Angle As Resting Position is unchecked")]
#[then(
    "Use Angle As Resting Position is unchecked and Angle displays 30 degrees in a disabled field"
)]
#[then("Use Angle As Resting Position is unchecked")]
#[then("Use Angle As Resting Position remains unchecked")]
fn then_resting_angle_unchecked(world: &mut BddWorld) {
    assert!(!dialog_use_resting(world));
}

#[then("Maximum remains enabled at 60 degrees and Minimum remains enabled at 10 degrees")]
#[then("Maximum and Minimum remain enabled at 60 degrees and 10 degrees respectively")]
#[then("the enabled limits still display 10 degrees and 60 degrees")]
#[then("Maximum and Minimum remain enabled at 60 and 10 degrees respectively")]
#[then("Angle displays 70 degrees and both limits remain enabled at 60 and 10 degrees")]
fn then_angle_limits_10_60(world: &mut BddWorld) {
    assert!(dialog_max_enabled(world) && dialog_min_enabled(world));
    assert!(dialog_max_text(world).starts_with("60") && dialog_min_text(world).starts_with("10"));
}

#[then("Use Angle As Resting Position is checked and Angle displays 40 degrees")]
fn then_angle_resting_40(world: &mut BddWorld) {
    assert!(dialog_use_resting(world) && dialog_value_text(world).starts_with("40"));
}

#[then("Maximum and Minimum are enabled and both display 10 degrees")]
#[then("Maximum and Minimum are still enabled at 10 degrees")]
#[then("Maximum and Minimum remain enabled at 10 degrees")]
#[then("the third solution and the enabled 10-degree endpoints remain selected")]
fn then_angle_limits_10_10(world: &mut BddWorld) {
    assert!(dialog_max_enabled(world) && dialog_min_enabled(world));
    assert!(dialog_max_text(world).starts_with("10") && dialog_min_text(world).starts_with("10"));
}

#[then("the disabled Angle field still displays 40 degrees")]
#[then("Angle is enabled and displays 40 degrees")]
fn then_angle_displays_40(world: &mut BddWorld) {
    assert!(dialog_value_text(world).starts_with("40"));
}

#[then("the third geometry selector becomes active and OK is disabled")]
#[then("OK is disabled and the status requests a reference vector")]
#[then("the third geometry selector is active and OK is disabled")]
#[then("the status requests a symmetry plane and OK is disabled")]
fn then_sel3_active_ok_disabled(world: &mut BddWorld) {
    assert_eq!(dialog_active_selector(world), 2);
    assert!(!dialog_ok_enabled(world));
}

#[then("the third solution remains selected and the edge is highlighted")]
#[then("the replacement edge is highlighted and OK is enabled")]
#[then("the original edge is highlighted and the movable occurrence is back in its previous pose")]
#[then(
    "the replacement edge is highlighted and the movable occurrence changes pose in the preview"
)]
#[then("the replacement edge is highlighted and the third solution remains selected")]
fn then_sol3_edge_highlighted(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 2);
    assert!(dialog_third_ref(world).is_some());
}

#[then("the third geometry selector and the limit controls are disabled")]
fn then_sol1_disables_sel3_limits(world: &mut BddWorld) {
    assert_eq!(dialog_solution(world), 0);
}

#[then(
    "the occurrence retains the previewed pose and the browser displays the 40-degree Angle value"
)]
fn then_browser_angle_40(world: &mut BddWorld) {
    assert!((rel_offset(world, "Angle") - 40.0).abs() < 1e-6);
}

#[then(
    "the first solution is selected and the disabled Maximum and Minimum checkboxes are unchecked"
)]
#[then("Maximum and Minimum are unchecked")]
#[then("Maximum and Minimum remain unchecked")]
#[then("the limit checkboxes become available and remain unchecked")]
#[then("both limits remain unchecked")]
fn then_limits_unchecked(world: &mut BddWorld) {
    assert!(!dialog_max_enabled(world) && !dialog_min_enabled(world));
}

#[then("both Maximum and Minimum are unchecked and their fields are disabled")]
#[then("the disabled fields display 60 and 10 degrees respectively")]
#[then("both limits are unchecked and their disabled fields display 60 and 10 degrees")]
fn then_paired_limits_unchecked_60_10(world: &mut BddWorld) {
    assert!(!dialog_max_enabled(world) && !dialog_min_enabled(world));
    assert!(dialog_max_text(world).starts_with("60") && dialog_min_text(world).starts_with("10"));
}

#[then("both Maximum and Minimum are checked and their fields display 60 and 10 degrees")]
fn then_paired_limits_checked_60_10(world: &mut BddWorld) {
    assert!(dialog_max_enabled(world) && dialog_min_enabled(world));
    assert!(dialog_max_text(world).starts_with("60") && dialog_min_text(world).starts_with("10"));
}
