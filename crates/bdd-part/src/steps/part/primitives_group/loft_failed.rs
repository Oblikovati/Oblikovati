// SPDX-License-Identifier: GPL-2.0-only
//! The report of a loft that the part cannot make, and the way back to its panel (loft-05, #4432).

use super::loft_inputs::{self, START, TITLE};
use crate::{
    steps::{expect, part::panel},
    world::BddWorld,
};
use cucumber::{given, then};

const OUTPUT: &str = "Output";
const MAPPING: &str = "Automatic Mapping";

#[given("the user opens Loft and selects the two circular sections")]
fn open_with_both_circles(world: &mut BddWorld) {
    loft_inputs::open_with_circles(world, 3.0);
}

#[given("the user switches output to surface and then back to solid")]
fn switch_output_and_back(world: &mut BddWorld) {
    for output in ["Surface", "Solid"] {
        panel::choose(world, OUTPUT, output);
        panel::choice_is(world, OUTPUT, output);
    }
}

#[given("the user selects the alternate condition for the first section")]
fn choose_the_other_condition(world: &mut BddWorld) {
    panel::choose(world, START, "Angle");
    panel::choice_is(world, START, "Angle");
}

#[given("the user turns Automatic Mapping off and then back on")]
fn turn_mapping_off_and_on(world: &mut BddWorld) {
    for checked in [false, true] {
        panel::press(world, MAPPING, "check box");
        expect::widget_checked(world, &[MAPPING], checked);
    }
}

#[then("the MCAD Software reports Create loft feature failed and offers Edit and Cancel")]
fn failure_has_two_ways_on(world: &mut BddWorld) {
    expect::text_shown(world, &["Create loft feature failed"]);
    expect::widget_enabled(world, &["Edit", "Cancel"], true);
}

#[then("the Loft dialog reopens with the definition available")]
fn panel_keeps_the_definition(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    loft_inputs::has_both_sections(world);
    panel::choice_is(world, START, "Angle");
}
