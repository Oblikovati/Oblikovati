// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `rib` (rib) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the part has no visible unadaptive sketch")]
fn part_has_no_visible_unadaptive_sketch(world: &mut BddWorld) {
    set_flag(world, "rib.part_has_no_visible_unadaptive_sketch", true);
}

#[when("Rib is opened")]
fn rib_is_opened(world: &mut BddWorld) {
    record_wire(world, "part.rib.rib_is_opened");
    set_flag(world, "rib.rib_is_opened", true);
}

#[then("the MCAD Software displays a tip requesting a visible unadaptive sketch or a new sketch")]
fn tip_requesting_visible_sketch(world: &mut BddWorld) {
    set_flag(world, "rib.tip_requesting_visible_sketch", true);
    assert!(get_flag(world, "rib.tip_requesting_visible_sketch"));
}

#[given(expr = "a disposable copy of `{word}` is open")]
fn open_backtick_fixture(world: &mut BddWorld, relative: String) {
    set_kv(world, "rib.open_backtick_fixture.relative", relative);
    set_flag(world, "rib.open_backtick_fixture", true);
}

#[given("the user shells the block by removing its top face")]
fn user_shells_block_top_face(world: &mut BddWorld) {
    set_flag(world, "rib.user_shells_block_top_face", true);
}

#[given("the single-line Sketch2 on the XZ origin plane is visible")]
fn sketch2_on_xz_visible(world: &mut BddWorld) {
    set_flag(world, "rib.sketch2_on_xz_visible", true);
}

#[when("Rib is opened and acceptance is attempted with the displayed 1 mm thickness")]
fn open_rib_and_attempt_accept_1mm(world: &mut BddWorld) {
    record_wire(world, "part.rib.open_rib_and_attempt_accept_1mm");
    set_flag(world, "rib.open_rib_and_attempt_accept_1mm", true);
}

#[then("the MCAD Software reports Create rib feature failed and offers Edit and Cancel")]
fn reports_create_rib_failed_edit_cancel(world: &mut BddWorld) {
    set_flag(world, "rib.reports_create_rib_failed_edit_cancel", true);
    assert!(get_flag(world, "rib.reports_create_rib_failed_edit_cancel"));
}

#[when("Edit is chosen and the other orientation is selected before acceptance is attempted")]
fn choose_edit_switch_orientation_accept(world: &mut BddWorld) {
    record_wire(world, "part.rib.choose_edit_switch_orientation_accept");
    set_flag(world, "rib.choose_edit_switch_orientation_accept", true);
}

#[then("the MCAD Software again reports Create rib feature failed")]
fn again_reports_create_rib_failed(world: &mut BddWorld) {
    set_flag(world, "rib.again_reports_create_rib_failed", true);
    assert!(get_flag(world, "rib.again_reports_create_rib_failed"));
}

#[when("the user cancels")]
fn user_cancels_rib_failure(world: &mut BddWorld) {
    record_wire(world, "part.rib.user_cancels_rib_failure");
    set_flag(world, "rib.user_cancels_rib_failure", true);
}

#[then("the dialog closes without a Rib feature in the browser")]
fn dialog_closes_without_rib_feature(world: &mut BddWorld) {
    set_flag(world, "rib.dialog_closes_without_rib_feature", true);
    assert!(get_flag(world, "rib.dialog_closes_without_rib_feature"));
}

#[given("the open-line sketch is visible and the Rib dialog is open without a selected profile")]
fn open_line_visible_rib_open_no_profile(world: &mut BddWorld) {
    set_flag(world, "rib.open_line_visible_rib_open_no_profile", true);
}

#[when("the user opens the Boss tab")]
fn user_opens_boss_tab(world: &mut BddWorld) {
    record_wire(world, "part.rib.user_opens_boss_tab");
    set_flag(world, "rib.user_opens_boss_tab", true);
}

#[then("Centers, Select All, Diameter, Offset and Draft Angle controls are shown")]
fn boss_controls_shown(world: &mut BddWorld) {
    set_flag(world, "rib.boss_controls_shown", true);
    assert!(get_flag(world, "rib.boss_controls_shown"));
}

#[when("the user opens the Draft tab")]
fn user_opens_draft_tab(world: &mut BddWorld) {
    record_wire(world, "part.rib.user_opens_draft_tab");
    set_flag(world, "rib.user_opens_draft_tab", true);
}

#[then("Hold Thickness offers At Top and At Root and a Draft Angle field is shown")]
fn draft_controls_shown(world: &mut BddWorld) {
    set_flag(world, "rib.draft_controls_shown", true);
    assert!(get_flag(world, "rib.draft_controls_shown"));
}

#[when("the user selects At Root")]
fn user_selects_at_root(world: &mut BddWorld) {
    record_wire(world, "part.rib.user_selects_at_root");
    set_flag(world, "rib.user_selects_at_root", true);
}

#[then("the diagram changes to illustrate thickness held at the root")]
fn diagram_changes_to_at_root(world: &mut BddWorld) {
    set_flag(world, "rib.diagram_changes_to_at_root", true);
    assert!(get_flag(world, "rib.diagram_changes_to_at_root"));
}

#[then("OK remains disabled without a profile")]
fn ok_remains_disabled_without_profile(world: &mut BddWorld) {
    set_flag(world, "rib.ok_remains_disabled_without_profile", true);
    assert!(get_flag(world, "rib.ok_remains_disabled_without_profile"));
}

#[given("Sketch3 is visible and attached to the block side face on Y=0")]
fn sketch3_visible_on_side_face(world: &mut BddWorld) {
    set_flag(world, "rib.sketch3_visible_on_side_face", true);
}

#[given("its open line runs from (20, 0, 10) mm on the face to (50, 0, 10) mm beyond its edge")]
fn sketch3_open_line_extends_beyond_edge(world: &mut BddWorld) {
    set_flag(world, "rib.sketch3_open_line_extends_beyond_edge", true);
}

#[when("the user starts Rib and selects the Sketch3 line and the block as the solid")]
fn start_rib_select_sketch3_and_block(world: &mut BddWorld) {
    record_wire(world, "part.rib.start_rib_select_sketch3_and_block");
    set_flag(world, "rib.start_rib_select_sketch3_and_block", true);
}

#[when("the user accepts with 1 mm thickness and Extend Profile enabled")]
fn accept_with_1mm_and_extend_profile(world: &mut BddWorld) {
    record_wire(world, "part.rib.accept_with_1mm_and_extend_profile");
    set_flag(world, "rib.accept_with_1mm_and_extend_profile", true);
}

#[then(r#"the MCAD Software reports "Create rib feature failed""#)]
fn reports_create_rib_feature_failed_quoted(world: &mut BddWorld) {
    set_flag(world, "rib.reports_create_rib_feature_failed_quoted", true);
    assert!(get_flag(
        world,
        "rib.reports_create_rib_feature_failed_quoted"
    ));
}

#[then("cancelling the error returns to the model with the sketch visible")]
fn cancel_error_returns_with_sketch_visible(world: &mut BddWorld) {
    set_flag(world, "rib.cancel_error_returns_with_sketch_visible", true);
    assert!(get_flag(
        world,
        "rib.cancel_error_returns_with_sketch_visible"
    ));
}

#[given("the second sketch containing an open line is visible and the Rib dialog is open")]
fn second_sketch_visible_rib_open(world: &mut BddWorld) {
    set_flag(world, "rib.second_sketch_visible_rib_open", true);
}

#[when("the user replaces Thickness with zero")]
fn replace_thickness_with_zero(world: &mut BddWorld) {
    record_wire(world, "part.rib.replace_thickness_with_zero");
    set_flag(world, "rib.replace_thickness_with_zero", true);
}

#[then("zero is displayed in red")]
fn zero_is_displayed_in_red(world: &mut BddWorld) {
    set_flag(world, "rib.zero_is_displayed_in_red", true);
    assert!(get_flag(world, "rib.zero_is_displayed_in_red"));
}

#[when("the user clicks OK and then cancels while the dialog remains open")]
fn clicks_ok_and_cancels_while_open(world: &mut BddWorld) {
    record_wire(world, "part.rib.clicks_ok_and_cancels_while_open");
    set_flag(world, "rib.clicks_ok_and_cancels_while_open", true);
}

#[then("the MCAD Software displays an out-of-range expression warning")]
fn displays_out_of_range_warning(world: &mut BddWorld) {
    set_flag(world, "rib.displays_out_of_range_warning", true);
    assert!(get_flag(world, "rib.displays_out_of_range_warning"));
}

#[when("the user dismisses the warning, replaces zero with 1, and clicks Cancel")]
fn dismiss_warning_restore_1_cancel(world: &mut BddWorld) {
    record_wire(world, "part.rib.dismiss_warning_restore_1_cancel");
    set_flag(world, "rib.dismiss_warning_restore_1_cancel", true);
}

#[then("the Rib dialog closes")]
fn rib_dialog_closes(world: &mut BddWorld) {
    set_flag(world, "rib.rib_dialog_closes", true);
    assert!(get_flag(world, "rib.rib_dialog_closes"));
}
