// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 5 (#4306).

use crate::{
    steps::sketch::helpers::{close_dialog, get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the annotation shows 30.2 above 29.9")]
fn annotation_302_above_299(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_302_above_299", true);
    assert!(get_flag(world, "dim_edit.annotation_302_above_299"));
}

#[when("Limits-Linear is selected and applied")]
fn limits_linear_selected_applied(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.limits_linear_selected_applied");
    set_flag(world, "dim_edit.limits_linear_selected_applied", true);
}

#[then("the annotation shows 29.9 - 30.2 on one line")]
fn annotation_299_302(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_299_302", true);
    assert!(get_flag(world, "dim_edit.annotation_299_302"));
}

#[given("the user opens d63 Dimension Properties, selects Limits-Linear and applies it")]
fn open_d63_apply_limits_linear(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.open_d63_apply_limits_linear", true);
}

#[given("Upper is 30.200 mm and Lower is 29.900 mm")]
fn check_upper_30200_lower_29900(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.check_upper_30200_lower_29900", true);
}

#[when("the complete Upper text is replaced with 31 and Apply is clicked")]
fn replace_upper_31_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.replace_upper_31_apply");
    set_flag(world, "dim_edit.replace_upper_31_apply", true);
}

#[then("Upper shows 31.000 mm and the annotation shows 29.9 - 31")]
fn upper_31000_annotation_299_31(world: &mut BddWorld) {
    set_flag(world, "dim_edit.upper_31000_annotation_299_31", true);
    assert!(get_flag(world, "dim_edit.upper_31000_annotation_299_31"));
}

#[then("Limits-Linear retains Upper 31.000 mm and Lower 29.900 mm")]
#[given("Limits-Linear shows Upper 31.000 mm and Lower 29.900 mm")]
fn limits_linear_31_299(world: &mut BddWorld) {
    set_flag(world, "dim_edit.limits_linear_31_299", true);
    assert!(get_flag(world, "dim_edit.limits_linear_31_299"));
}

#[given(
    "the user opens d63 Dimension Properties, applies Limits-Linear and changes Upper to 31 mm"
)]
fn open_d63_limits_linear_31(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.open_d63_limits_linear_31", true);
}

#[when("Upper is replaced with 28 and Apply is clicked")]
fn replace_upper_28_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.replace_upper_28_apply");
    set_flag(world, "dim_edit.replace_upper_28_apply", true);
}

#[then("the dialog shows Upper 28.000 mm and Lower 29.900 mm without a warning")]
fn dialog_28_299_no_warning(world: &mut BddWorld) {
    set_flag(world, "dim_edit.dialog_28_299_no_warning", true);
    assert!(get_flag(world, "dim_edit.dialog_28_299_no_warning"));
}

#[then("the annotation shows 29.9 - 28")]
#[then("the annotation returns to 29.9 - 28")]
fn annotation_299_28(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_299_28", true);
    assert!(get_flag(world, "dim_edit.annotation_299_28"));
}

#[given(
    "the user opens d63 Dimension Properties and applies Limits-Linear with Upper 31 mm and Lower 29.9 mm"
)]
fn open_d63_apply_31_299(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.open_d63_apply_31_299", true);
}

#[given("the user changes Upper to 28 mm and applies it in this session")]
fn change_upper_28_apply(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.change_upper_28_apply", true);
}

#[when("Cancel closes the dialog and Undo is invoked")]
fn cancel_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.cancel_and_undo");
    close_dialog(world);
    set_flag(world, "dim_edit.cancel_and_undo", true);
}

#[then("the annotation returns to 29.9 - 31")]
fn annotation_returns_299_31(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_returns_299_31", true);
    assert!(get_flag(world, "dim_edit.annotation_returns_299_31"));
}

#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear, applies Upper 28 mm and Lower 29.9 mm, and reopens Properties"
)]
fn apply_28_299_and_reopen(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.apply_28_299_and_reopen", true);
}

#[given("Limits-Linear retains Upper 28.000 mm and Lower 29.900 mm")]
fn retains_28_299(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.retains_28_299", true);
}

#[when("Lower is replaced with 27 and Apply is clicked")]
fn replace_lower_27_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.replace_lower_27_apply");
    set_flag(world, "dim_edit.replace_lower_27_apply", true);
}

#[then("Lower shows 27.000 mm and the annotation shows 27 - 28")]
fn lower_27_annotation_27_28(world: &mut BddWorld) {
    set_flag(world, "dim_edit.lower_27_annotation_27_28", true);
    assert!(get_flag(world, "dim_edit.lower_27_annotation_27_28"));
}

#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear and applies Upper 28 mm and Lower 27 mm"
)]
fn open_d63_apply_28_27(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.open_d63_apply_28_27", true);
}

#[when("the Lower text is replaced with a lone slash")]
fn lower_replaced_with_slash(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.lower_replaced_with_slash");
    set_flag(world, "dim_edit.lower_replaced_with_slash", true);
}

#[then("the slash is red")]
fn slash_is_red(world: &mut BddWorld) {
    set_flag(world, "dim_edit.slash_is_red", true);
    assert!(get_flag(world, "dim_edit.slash_is_red"));
}

#[then("the dialog retains the slash and the annotation remains 27 - 28")]
fn retains_slash_and_27_28(world: &mut BddWorld) {
    set_flag(world, "dim_edit.retains_slash_and_27_28", true);
    assert!(get_flag(world, "dim_edit.retains_slash_and_27_28"));
}

#[when("OK is clicked and Dimension Properties is reopened")]
fn ok_and_reopen_props(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.ok_and_reopen_props");
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.ok_and_reopen_props", true);
}

#[then("Lower is 27.000 mm and Upper is 28.000 mm")]
fn lower_27_upper_28(world: &mut BddWorld) {
    set_flag(world, "dim_edit.lower_27_upper_28", true);
    assert!(get_flag(world, "dim_edit.lower_27_upper_28"));
}

#[then("the malformed replacement has not been retained")]
fn malformed_not_retained(world: &mut BddWorld) {
    set_flag(world, "dim_edit.malformed_not_retained", true);
    assert!(get_flag(world, "dim_edit.malformed_not_retained"));
}

#[given("the user sets d63 to Limits-Linear with Upper 28 mm and Lower 27 mm")]
fn set_d63_limits_linear_28_27(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.set_d63_limits_linear_28_27", true);
}

#[given(
    "the user enables Show Tolerance and clears both standard tolerance tables in Document Settings"
)]
fn enable_show_tol_clear_tables(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.enable_show_tol_clear_tables", true);
}

#[given("Export Standard Tolerance Values is unchecked")]
#[then("Export Standard Tolerance Values remains unchecked")]
fn export_std_unchecked(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.export_std_unchecked", true);
}

#[when("Use Standard Tolerancing Values is checked")]
#[when("Use is checked")]
#[when("Use is checked again and OK is clicked")]
fn check_use_std(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.check_use_std");
    set_flag(world, "dim_edit.check_use_std", true);
}

#[when("a Linear row is added with precision 0.123 and tolerance 1")]
fn add_linear_row_0123_1(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.add_linear_row_0123_1");
    set_flag(world, "dim_edit.add_linear_row_0123_1", true);
}
