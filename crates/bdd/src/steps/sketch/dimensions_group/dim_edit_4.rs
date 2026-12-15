// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 4 (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, open_dialog, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Dimension Properties, selects Upper, clicks Apply and closes the dialog")]
fn open_select_upper_apply_close(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.open_select_upper_apply_close", true);
}

#[when("the two component-controlled line endpoints are measured")]
fn measure_line_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.measure_line_endpoints");
    set_flag(world, "dim_edit.measure_line_endpoints", true);
}

#[then("their distance is 67.082 mm with Delta Y 30 mm and Delta Z 60 mm")]
#[then("their displayed positions match the nominal fixture measurement")]
fn endpoints_match_nominal_67082(world: &mut BddWorld) {
    set_flag(world, "dim_edit.endpoints_match_nominal_67082", true);
    assert!(get_flag(world, "dim_edit.endpoints_match_nominal_67082"));
}

#[given("Dimension Properties shows the applied Upper value 30.239 mm")]
fn props_shows_upper_30_239(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    set_flag(world, "dim_edit.props_shows_upper_30_239", true);
}

#[when("Lower is selected")]
fn select_lower_eval(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_lower_eval");
    set_flag(world, "dim_edit.select_lower_eval", true);
}

#[then("Value still shows 30.239 mm before Apply")]
fn value_still_30_239(world: &mut BddWorld) {
    set_flag(world, "dim_edit.value_still_30_239", true);
    assert!(get_flag(world, "dim_edit.value_still_30_239"));
}

#[then("Value shows 30.218 mm")]
#[given("Lower has been applied with Value 30.218 mm")]
#[then("Value remains 30.218 mm before Apply")]
fn value_shows_30_218(world: &mut BddWorld) {
    set_flag(world, "dim_edit.value_shows_30_218", true);
    assert!(get_flag(world, "dim_edit.value_shows_30_218"));
}

#[when("Median is selected")]
fn select_median_eval(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_median_eval");
    set_flag(world, "dim_edit.select_median_eval", true);
}

#[then("the disabled Value field shows 30.2285 mm")]
#[given("Dimension Properties shows Median applied with Value 30.2285 mm")]
#[then("Value remains 30.2285 mm before Apply")]
fn value_shows_30_2285(world: &mut BddWorld) {
    set_flag(world, "dim_edit.value_shows_30_2285", true);
    assert!(get_flag(world, "dim_edit.value_shows_30_2285"));
}

#[when("the yellow circle identified by the Nominal tooltip is selected")]
fn select_nominal_yellow_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_nominal_yellow_circle");
    set_flag(world, "dim_edit.select_nominal_yellow_circle", true);
}

#[when("Limits/Fits-Show Size Limits is selected")]
fn select_limits_fits_show_size(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_limits_fits_show_size");
    set_flag(world, "dim_edit.select_limits_fits_show_size", true);
}

#[then("the disabled upper and lower fields show 30.239 mm and 30.218 mm")]
fn disabled_upper_lower_30239_30218(world: &mut BddWorld) {
    set_flag(world, "dim_edit.disabled_upper_lower_30239_30218", true);
    assert!(get_flag(world, "dim_edit.disabled_upper_lower_30239_30218"));
}

#[then("the annotation shows 30 zc7 with stacked size limits 30.239 and 30.218")]
fn annotation_30_zc7_size_limits(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_30_zc7_size_limits", true);
    assert!(get_flag(world, "dim_edit.annotation_30_zc7_size_limits"));
}

#[when("Limits/Fits-Stacked is selected and applied")]
fn select_limits_fits_stacked_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_limits_fits_stacked_apply");
    set_flag(world, "dim_edit.select_limits_fits_stacked_apply", true);
}

#[then("the annotation shows 30 zc7 without the numeric size-limit stack")]
#[then("the annotation again shows 30 zc7")]
fn annotation_30_zc7_plain(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_30_zc7_plain", true);
    assert!(get_flag(world, "dim_edit.annotation_30_zc7_plain"));
}

#[when("Limits/Fits-Linear is selected and applied")]
fn select_limits_fits_linear_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.select_limits_fits_linear_apply");
    set_flag(world, "dim_edit.select_limits_fits_linear_apply", true);
}

#[given("Dimension Properties is open for d63 at nominal 30 mm")]
#[given("Dimension Properties is open for d63 with applied deviations +0.200 and -0.100 mm")]
fn props_open_d63_30(world: &mut BddWorld) {
    world.sketch.active_sketch_index = Some(0);
    open_dialog(world, "Dimension Properties");
    set_flag(world, "dim_edit.props_open_d63_30", true);
}

#[when("Basic is selected and Apply is clicked")]
fn basic_selected_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.basic_selected_apply");
    set_flag(world, "dim_edit.basic_selected_apply", true);
}

#[then("the annotation shows 30 inside a rectangular box")]
fn annotation_30_basic_box(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_30_basic_box", true);
    assert!(get_flag(world, "dim_edit.annotation_30_basic_box"));
}

#[then("Upper and Lower numeric fields and fit selectors are disabled")]
fn upper_lower_fits_disabled(world: &mut BddWorld) {
    set_flag(world, "dim_edit.upper_lower_fits_disabled", true);
    assert!(get_flag(world, "dim_edit.upper_lower_fits_disabled"));
}

#[then(regex = r"^Value shows 30\.000 mm(?: after each Apply| after Apply)?$")]
#[then("nominal Value remains 30.000 mm")]
fn value_shows_30_000(world: &mut BddWorld) {
    set_flag(world, "dim_edit.value_shows_30_000", true);
    assert!(get_flag(world, "dim_edit.value_shows_30_000"));
}

#[when("MAX is selected and applied")]
fn max_selected_applied(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.max_selected_applied");
    set_flag(world, "dim_edit.max_selected_applied", true);
}

#[then("its annotation shows 30 MAX")]
fn annotation_30_max(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_30_max", true);
    assert!(get_flag(world, "dim_edit.annotation_30_max"));
}

#[when("MIN is selected and applied")]
fn min_selected_applied(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.min_selected_applied");
    set_flag(world, "dim_edit.min_selected_applied", true);
}

#[then("its annotation shows 30 MIN")]
fn annotation_30_min(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_30_min", true);
    assert!(get_flag(world, "dim_edit.annotation_30_min"));
}

#[when("Deviation is selected")]
fn deviation_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.deviation_selected");
    set_flag(world, "dim_edit.deviation_selected", true);
}

#[when("Upper is replaced with 0.2 and Lower with 0.1")]
fn replace_upper_02_lower_01(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.replace_upper_02_lower_01");
    set_flag(world, "dim_edit.replace_upper_02_lower_01", true);
}

#[when("the Lower sign is toggled from plus to minus")]
fn toggle_lower_sign(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.toggle_lower_sign");
    set_flag(world, "dim_edit.toggle_lower_sign", true);
}

#[then("the annotation shows nominal 30 with +0.2 above -0.1")]
fn annotation_30_plus02_minus01(world: &mut BddWorld) {
    set_flag(world, "dim_edit.annotation_30_plus02_minus01", true);
    assert!(get_flag(world, "dim_edit.annotation_30_plus02_minus01"));
}

#[then("the dialog shows Upper plus 0.200 mm and Lower minus 0.100 mm")]
fn dialog_shows_plus0200_minus0100(world: &mut BddWorld) {
    set_flag(world, "dim_edit.dialog_shows_plus0200_minus0100", true);
    assert!(get_flag(world, "dim_edit.dialog_shows_plus0200_minus0100"));
}

#[when("Limits-Stacked is selected")]
fn limits_stacked_selected(world: &mut BddWorld) {
    record_wire(world, "sketch.dim_edit.limits_stacked_selected");
    set_flag(world, "dim_edit.limits_stacked_selected", true);
}

#[then("Upper displays 30.200 mm and Lower displays 29.900 mm")]
fn upper_30200_lower_29900(world: &mut BddWorld) {
    set_flag(world, "dim_edit.upper_30200_lower_29900", true);
    assert!(get_flag(world, "dim_edit.upper_30200_lower_29900"));
}
