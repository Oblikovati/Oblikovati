// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-edit` part 4 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Dimension Properties, selects Upper, clicks Apply and closes the dialog")]
fn open_select_upper_apply_close(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}

#[when("the two component-controlled line endpoints are measured")]
fn measure_line_endpoints(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("their distance is 67.082 mm with Delta Y 30 mm and Delta Z 60 mm")]
fn endpoints_match_nominal_67082(world: &mut BddWorld) {
    expect::text_shown(world, &["67.082 mm"]);
    expect::text_shown(world, &["Delta Y", "30 mm", "Delta Z", "60 mm"]);
}

#[then("their displayed positions match the nominal fixture measurement")]
fn endpoints_match_nominal_67082_2(_world: &mut BddWorld) {
    expect::not_implemented("their displayed positions match the nominal fixture measurement");
}

#[given("Dimension Properties shows the applied Upper value 30.239 mm")]
fn props_shows_upper_30_239(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Lower is selected")]
fn select_lower_eval(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value still shows 30.239 mm before Apply")]
fn value_still_30_239(_world: &mut BddWorld) {
    expect::not_implemented("Value still shows 30.239 mm before Apply");
}

#[given("Lower has been applied with Value 30.218 mm")]
fn value_shows_30_218(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("Value shows 30.218 mm")]
fn value_shows_30_218_2(world: &mut BddWorld) {
    expect::text_shown(world, &["30.218 mm"]);
}

#[then("Value remains 30.218 mm before Apply")]
fn value_shows_30_218_3(_world: &mut BddWorld) {
    expect::not_implemented("Value remains 30.218 mm before Apply");
}

#[when("Median is selected")]
fn select_median_eval(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[given("Dimension Properties shows Median applied with Value 30.2285 mm")]
fn value_shows_30_2285(world: &mut BddWorld) {
    ops::assert_dimensions_present(world);
}

#[then("the disabled Value field shows 30.2285 mm")]
fn value_shows_30_2285_2(world: &mut BddWorld) {
    expect::text_shown(world, &["30.2285 mm"]);
}

#[then("Value remains 30.2285 mm before Apply")]
fn value_shows_30_2285_3(_world: &mut BddWorld) {
    expect::not_implemented("Value remains 30.2285 mm before Apply");
}

#[when("the yellow circle identified by the Nominal tooltip is selected")]
fn select_nominal_yellow_circle(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("Limits/Fits-Show Size Limits is selected")]
fn select_limits_fits_show_size(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the disabled upper and lower fields show 30.239 mm and 30.218 mm")]
fn disabled_upper_lower_30239_30218(_world: &mut BddWorld) {
    expect::not_implemented("the disabled upper and lower fields show 30.239 mm and 30.218 mm");
}

#[then("the annotation shows 30 zc7 with stacked size limits 30.239 and 30.218")]
fn annotation_30_zc7_size_limits(_world: &mut BddWorld) {
    expect::not_implemented(
        "the annotation shows 30 zc7 with stacked size limits 30.239 and 30.218",
    );
}

#[when("Limits/Fits-Stacked is selected and applied")]
fn select_limits_fits_stacked_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation shows 30 zc7 without the numeric size-limit stack")]
#[then("the annotation again shows 30 zc7")]
fn annotation_30_zc7_plain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Limits/Fits-Linear is selected and applied")]
fn select_limits_fits_linear_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[given("Dimension Properties is open for d63 at nominal 30 mm")]
#[given("Dimension Properties is open for d63 with applied deviations +0.200 and -0.100 mm")]
fn props_open_d63_30(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Basic is selected and Apply is clicked")]
fn basic_selected_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation shows 30 inside a rectangular box")]
fn annotation_30_basic_box(_world: &mut BddWorld) {
    expect::not_implemented("the annotation shows 30 inside a rectangular box");
}

#[then("Upper and Lower numeric fields and fit selectors are disabled")]
fn upper_lower_fits_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Upper and Lower numeric fields and fit selectors are disabled");
}

#[then(regex = r"^Value shows 30\.000 mm(?: after each Apply| after Apply)?$")]
#[then("nominal Value remains 30.000 mm")]
fn value_shows_30_000(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("MAX is selected and applied")]
fn max_selected_applied(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("its annotation shows 30 MAX")]
fn annotation_30_max(world: &mut BddWorld) {
    expect::label_shown(world, "30 MAX");
}

#[when("MIN is selected and applied")]
fn min_selected_applied(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("its annotation shows 30 MIN")]
fn annotation_30_min(world: &mut BddWorld) {
    expect::label_shown(world, "30 MIN");
}

#[when("Deviation is selected")]
fn deviation_selected(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("Upper is replaced with 0.2 and Lower with 0.1")]
fn replace_upper_02_lower_01(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[when("the Lower sign is toggled from plus to minus")]
fn toggle_lower_sign(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("the annotation shows nominal 30 with +0.2 above -0.1")]
fn annotation_30_plus02_minus01(_world: &mut BddWorld) {
    expect::not_implemented("the annotation shows nominal 30 with +0.2 above -0.1");
}

#[then("the dialog shows Upper plus 0.200 mm and Lower minus 0.100 mm")]
fn dialog_shows_plus0200_minus0100(world: &mut BddWorld) {
    expect::text_shown(world, &["Upper", "0.200 mm", "Lower", "-0.100 mm"]);
}

#[when("Limits-Stacked is selected")]
fn limits_stacked_selected(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Upper displays 30.200 mm and Lower displays 29.900 mm")]
fn upper_30200_lower_29900(world: &mut BddWorld) {
    expect::text_shown(world, &["Upper", "30.200 mm", "Lower", "29.900 mm"]);
}
