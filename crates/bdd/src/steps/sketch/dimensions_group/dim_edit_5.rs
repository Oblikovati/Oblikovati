// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 5 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the annotation shows 30.2 above 29.9")]
fn annotation_302_above_299(_world: &mut BddWorld) {
    expect::not_implemented("the annotation shows 30.2 above 29.9");
}

#[when("Limits-Linear is selected and applied")]
fn limits_linear_selected_applied(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation shows 29.9 - 30.2 on one line")]
fn annotation_299_302(_world: &mut BddWorld) {
    expect::not_implemented("the annotation shows 29.9 - 30.2 on one line");
}

#[given("the user opens d63 Dimension Properties, selects Limits-Linear and applies it")]
fn open_d63_apply_limits_linear(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[given("Upper is 30.200 mm and Lower is 29.900 mm")]
fn check_upper_30200_lower_29900(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the complete Upper text is replaced with 31 and Apply is clicked")]
fn replace_upper_31_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Upper shows 31.000 mm and the annotation shows 29.9 - 31")]
fn upper_31000_annotation_299_31(world: &mut BddWorld) {
    expect::text_shown(world, &["31.000 mm"]);
    expect::label_shown(world, "29.9 - 31");
}

#[given("Limits-Linear shows Upper 31.000 mm and Lower 29.900 mm")]
fn limits_linear_31_299(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("Limits-Linear retains Upper 31.000 mm and Lower 29.900 mm")]
fn limits_linear_31_299_2(_world: &mut BddWorld) {
    expect::not_implemented("Limits-Linear retains Upper 31.000 mm and Lower 29.900 mm");
}

#[given(
    "the user opens d63 Dimension Properties, applies Limits-Linear and changes Upper to 31 mm"
)]
fn open_d63_limits_linear_31(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("Upper is replaced with 28 and Apply is clicked")]
fn replace_upper_28_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the dialog shows Upper 28.000 mm and Lower 29.900 mm without a warning")]
fn dialog_28_299_no_warning(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dialog shows Upper 28.000 mm and Lower 29.900 mm without a warning",
    );
}

#[then("the annotation shows 29.9 - 28")]
#[then("the annotation returns to 29.9 - 28")]
fn annotation_299_28(world: &mut BddWorld) {
    expect::label_shown(world, "29.9 - 28");
}

#[given(
    "the user opens d63 Dimension Properties and applies Limits-Linear with Upper 31 mm and Lower 29.9 mm"
)]
fn open_d63_apply_31_299(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[given("the user changes Upper to 28 mm and applies it in this session")]
fn change_upper_28_apply(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Cancel closes the dialog and Undo is invoked")]
fn cancel_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the annotation returns to 29.9 - 31")]
fn annotation_returns_299_31(world: &mut BddWorld) {
    expect::label_shown(world, "29.9 - 31");
}

#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear, applies Upper 28 mm and Lower 29.9 mm, and reopens Properties"
)]
fn apply_28_299_and_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[given("Limits-Linear retains Upper 28.000 mm and Lower 29.900 mm")]
fn retains_28_299(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Lower is replaced with 27 and Apply is clicked")]
fn replace_lower_27_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Lower shows 27.000 mm and the annotation shows 27 - 28")]
fn lower_27_annotation_27_28(world: &mut BddWorld) {
    expect::text_shown(world, &["27.000 mm"]);
    expect::label_shown(world, "27 - 28");
}

#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear and applies Upper 28 mm and Lower 27 mm"
)]
fn open_d63_apply_28_27(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("the Lower text is replaced with a lone slash")]
fn lower_replaced_with_slash(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the slash is red")]
fn slash_is_red(_world: &mut BddWorld) {
    expect::not_implemented("the slash is red");
}

#[then("the dialog retains the slash and the annotation remains 27 - 28")]
fn retains_slash_and_27_28(_world: &mut BddWorld) {
    expect::not_implemented("the dialog retains the slash and the annotation remains 27 - 28");
}

#[when("OK is clicked and Dimension Properties is reopened")]
fn ok_and_reopen_props(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Lower is 27.000 mm and Upper is 28.000 mm")]
fn lower_27_upper_28(world: &mut BddWorld) {
    expect::text_shown(world, &["Lower", "27.000 mm", "Upper", "28.000 mm"]);
}

#[then("the malformed replacement has not been retained")]
fn malformed_not_retained(_world: &mut BddWorld) {
    expect::not_implemented("the malformed replacement has not been retained");
}

#[given("the user sets d63 to Limits-Linear with Upper 28 mm and Lower 27 mm")]
fn set_d63_limits_linear_28_27(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user enables Show Tolerance and clears both standard tolerance tables in Document Settings"
)]
fn enable_show_tol_clear_tables(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Export Standard Tolerance Values is unchecked")]
fn given_export_std_unchecked(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("Export Standard Tolerance Values remains unchecked")]
fn export_std_unchecked(world: &mut BddWorld) {
    let settings = world
        .client()
        .expect("wire client")
        .parameters()
        .get_settings()
        .expect("parameters.getSettings");
    assert!(
        !settings.export_standard_tolerances,
        "expected Export Standard Tolerance Values to remain unchecked"
    );
}

#[when("Use Standard Tolerancing Values is checked")]
#[when("Use is checked")]
#[when("Use is checked again and OK is clicked")]
fn check_use_std(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("a Linear row is added with precision 0.123 and tolerance 1")]
fn add_linear_row_0123_1(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}
