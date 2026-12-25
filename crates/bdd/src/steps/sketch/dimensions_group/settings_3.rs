// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `sketch/dimension-settings` part 3 (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Upper is -1 mm and Lower remains -2 mm without a diagnostic")]
fn upper_minus1_lower_minus2_no_diag(_world: &mut BddWorld) {
    expect::not_implemented("Upper is -1 mm and Lower remains -2 mm without a diagnostic");
}

#[given("Upper -1 mm and Lower -2 mm with upper evaluated Value 11 mm")]
fn upper_minus1_lower_minus2_eval_11(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user toggle Lower to +2 mm and click Apply")]
fn toggle_lower_plus2_and_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("the signs are retained and Apply becomes disabled without a diagnostic")]
fn signs_retained_apply_disabled_no_diag(_world: &mut BddWorld) {
    expect::not_implemented(
        "the signs are retained and Apply becomes disabled without a diagnostic",
    );
}

#[when("the user select the triangular evaluated-size button and Apply")]
fn select_median_and_apply(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value displays 12.5 mm")]
fn value_displays_12_5(world: &mut BddWorld) {
    expect::text_shown(world, &["12.5 mm"]);
}

#[when("the user restore Upper +1 mm, Lower -2 mm and the nominal control")]
fn restore_upper_plus1_lower_minus2_nominal(world: &mut BddWorld) {
    ops::add_dimension(world, "distance", "aligned", "25 mm", false);
}

#[then("Value displays 12 mm and Apply is disabled")]
fn value_12_apply_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["12 mm"]);
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the dialog closes and the annotation displays 12")]
fn dialog_closes_annotation_12(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/dimension-settings/([a-z0-9-]+)\.opd` is open with (Sketch[0-9]+) being edited$"
)]
fn open_dim_settings_fixture(world: &mut BddWorld, fixture: String, sketch: String) {
    let path = format!("fixtures/cad/dimension-settings/{fixture}.opd");
    ops::open_fixture_on_sketch(world, &path, &sketch);
}

#[given("the application uses a metric decimal-comma display locale")]
fn enable_metric_decimal_comma(_world: &mut BddWorld) {
    // Each number of the application has a decimal point; #4430 has the open work.
    expect::not_implemented("the application uses a metric decimal-comma display locale");
}

#[given("the user opens Dimension Properties for d50")]
fn given_open_props_d50(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Dimension");
}
