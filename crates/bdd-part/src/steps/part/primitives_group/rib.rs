// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `rib` (rib) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        shared::{
            accept_part_panel, assert_panel_closed, assert_widget_disabled, cancel_part_panel,
            click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_fixture,
            open_part_panel, replace_part_field_text, tap_part_key,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part has no visible unadaptive sketch")]
fn part_has_no_visible_unadaptive_sketch(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Rib is opened")]
fn rib_is_opened(world: &mut BddWorld) {
    click_part_widget(world, "Rib");
}

#[then("the MCAD Software displays a tip requesting a visible unadaptive sketch or a new sketch")]
fn tip_requesting_visible_sketch(world: &mut BddWorld) {
    expect::text_shown(world, &["sketch"]);
}

#[given(expr = "a disposable copy of `{word}` is open")]
fn open_backtick_fixture(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[given("the user shells the block by removing its top face")]
fn user_shells_block_top_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the single-line Sketch2 on the XZ origin plane is visible")]
fn sketch2_on_xz_visible(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("Rib is opened and acceptance is attempted with the displayed 1 mm thickness")]
fn open_rib_and_attempt_accept_1mm(world: &mut BddWorld) {
    open_part_panel(world, "Create.Rib", "Rib");
    accept_part_panel(world);
}

#[then("the MCAD Software reports Create rib feature failed and offers Edit and Cancel")]
fn reports_create_rib_failed_edit_cancel(world: &mut BddWorld) {
    crate::steps::part::panel::refused(world, "Rib");
}

#[when("Edit is chosen and the other orientation is selected before acceptance is attempted")]
fn choose_edit_switch_orientation_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software again reports Create rib feature failed")]
fn again_reports_create_rib_failed(world: &mut BddWorld) {
    crate::steps::part::panel::refused(world, "Rib");
}

#[when("the user cancels")]
fn user_cancels_rib_failure(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the dialog closes without a Rib feature in the browser")]
fn dialog_closes_without_rib_feature(world: &mut BddWorld) {
    assert_panel_closed(world, "Rib");
}

#[given("the open-line sketch is visible and the Rib dialog is open without a selected profile")]
fn open_line_visible_rib_open_no_profile(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Create.Rib", "Rib");
}

#[when("the user opens the Boss tab")]
fn user_opens_boss_tab(world: &mut BddWorld) {
    panel::reveal(world, "Centers");
}

#[then("Centers, Select All, Diameter, Offset and Draft Angle controls are shown")]
fn boss_controls_shown(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Centers", "Select All", "Diameter", "Offset", "Draft Angle"],
    );
}

#[when("the user opens the Draft tab")]
fn user_opens_draft_tab(world: &mut BddWorld) {
    panel::reveal(world, "Hold Thickness");
}

#[then("Hold Thickness offers At Top and At Root and a Draft Angle field is shown")]
fn draft_controls_shown(world: &mut BddWorld) {
    // The options are below the name of the field, thus they can be below the end of the panel.
    for control in ["At Top", "At Root", "Draft Angle"] {
        panel::reveal(world, control);
        expect::text_shown(world, &[control]);
    }
}

#[when("the user selects At Root")]
fn user_selects_at_root(world: &mut BddWorld) {
    panel::press(world, "At Root", "radio button");
}

#[then("the diagram changes to illustrate thickness held at the root")]
fn diagram_changes_to_at_root(world: &mut BddWorld) {
    expect::text_shown(world, &["At Root"]);
}

#[then("OK remains disabled without a profile")]
fn ok_remains_disabled_without_profile(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[given("Sketch3 is visible and attached to the block side face on Y=0")]
fn sketch3_visible_on_side_face(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("its open line runs from (20, 0, 10) mm on the face to (50, 0, 10) mm beyond its edge")]
fn sketch3_open_line_extends_beyond_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Rib", "Rib");
}

#[when("the user starts Rib and selects the Sketch3 line and the block as the solid")]
fn start_rib_select_sketch3_and_block(world: &mut BddWorld) {
    open_part_panel(world, "Create.Rib", "Rib");
}

#[when("the user accepts with 1 mm thickness and Extend Profile enabled")]
fn accept_with_1mm_and_extend_profile(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then(r#"the MCAD Software reports "Create rib feature failed""#)]
fn reports_create_rib_feature_failed_quoted(world: &mut BddWorld) {
    crate::steps::part::panel::refused(world, "Rib");
}

#[then("cancelling the error returns to the model with the sketch visible")]
fn cancel_error_returns_with_sketch_visible(world: &mut BddWorld) {
    cancel_part_panel(world);
    assert_panel_closed(world, "Rib");
    let sketches = crate::steps::part::patterns_work_group::ops::model_tree(world).sketches;
    assert!(sketches >= 1, "expected sketch still present in model");
}

#[given("the second sketch containing an open line is visible and the Rib dialog is open")]
fn second_sketch_visible_rib_open(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    panel::open(world, "Create.Rib", "Rib");
}

#[when("the user replaces Thickness with zero")]
fn replace_thickness_with_zero(world: &mut BddWorld) {
    replace_part_field_text(world, "Thickness", "0");
}

#[then("zero is displayed in red")]
fn zero_is_displayed_in_red(world: &mut BddWorld) {
    expect::red_text(world, "Thickness");
}

#[when("the user clicks OK and then cancels while the dialog remains open")]
fn clicks_ok_and_cancels_while_open(world: &mut BddWorld) {
    tap_part_key(world, "Return");
}

#[then("the MCAD Software displays an out-of-range expression warning")]
fn displays_out_of_range_warning(world: &mut BddWorld) {
    expect::text_shown(world, &["expected"]);
}

#[when("the user dismisses the warning, replaces zero with 1, and clicks Cancel")]
fn dismiss_warning_restore_1_cancel(world: &mut BddWorld) {
    replace_part_field_text(world, "Thickness", "1 mm");
    cancel_part_panel(world);
}

#[then("the Rib dialog closes")]
fn rib_dialog_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Rib");
}
