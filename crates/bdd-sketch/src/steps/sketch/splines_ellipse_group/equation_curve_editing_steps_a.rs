// SPDX-License-Identifier: GPL-2.0-only
//! The editor of a polar equation curve (equation-curve-08 to -11) (#4306, #4430).

use super::{
    common, equation_preview,
    equation_tool::{self, CIRCLE, EXPLICIT, PARAMETRIC, TRANSFORM},
};
use crate::{
    steps::{drawing::panel_fields::enter_text, expect},
    world::BddWorld,
};
use cucumber::{given, then, when};

const FIRST: &str = "Equation Curve1";
const THIRD: &str = "Equation Curve3";
const RADIUS: &str = "r(a)";
const LOW: &str = "amin";
const HIGH: &str = "amax";

/// The editor has the radius and the angles that the curve got at its creation.
fn has_circle_values(world: &BddWorld) {
    radius_is_5(world);
    expect::field_value(world, LOW, "0 deg");
    expect::field_value(world, HIGH, "360 deg");
}

fn radius_is_5(world: &BddWorld) {
    expect::field_value(world, RADIUS, "5 mm");
}

#[given(
    "the user created an Explicit Polar equation with radius 5 mm and bounds 0 to 360 degrees and reopened it"
)]
fn create_circle_and_edit(world: &mut BddWorld) {
    equation_tool::create(world, &CIRCLE);
    equation_tool::edit(world, FIRST);
}

#[when("the user edit the maximum bound to zero")]
fn high_to_zero(world: &mut BddWorld) {
    enter_text(world, HIGH, "0");
}

#[then("the minimum field is red and acceptance is disabled")]
fn low_is_red_and_refused(world: &mut BddWorld) {
    expect::red_text(world, LOW);
    equation_tool::can_accept(world, false);
}

#[when("the user cancel and reopen the definition")]
#[when("the user cancel and reopen the equation definition")]
fn cancel_and_edit_again(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
    equation_tool::is_open(world, false);
    let rows = world.query_widgets().expect("query widgets");
    let has_third = rows.iter().any(|node| node.name == THIRD);
    let name = if has_third { THIRD } else { FIRST };
    equation_tool::edit(world, name);
}

#[then("radius 5 mm and bounds 0 deg to 360 deg are retained")]
fn circle_values_kept(world: &mut BddWorld) {
    has_circle_values(world);
}

#[given(
    "the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t, the Explicit Cartesian curve y(x)=x*x / 1 mm, and an Explicit Polar curve with radius 5 mm"
)]
#[given(
    "the user created a Parametric Cartesian curve x(t)=t, y(t)=t*t, an Explicit Cartesian curve y(x)=x*x / 1 mm and an Explicit Polar radius-5 mm curve in that order"
)]
fn three_curves(world: &mut BddWorld) {
    for equation in [PARAMETRIC, EXPLICIT, CIRCLE] {
        equation_tool::create(world, &equation);
    }
}

#[given("the last curve is Equation Curve3")]
fn last_is_third(world: &mut BddWorld) {
    expect::browser_rows(world, &[THIRD], true);
}

#[given("its angle interval is 0 deg to 360 deg")]
#[given("Equation Curve3 has radius 5 mm and angle bounds 0 deg to 360 deg")]
fn edit_circle(world: &mut BddWorld) {
    equation_tool::edit(world, THIRD);
    has_circle_values(world);
}

#[when("the user edit its equation and replace the maximum angle with 0")]
fn edit_high_to_zero(world: &mut BddWorld) {
    high_to_zero(world);
}

#[then("the minimum-angle field is red")]
fn low_is_red(world: &mut BddWorld) {
    expect::red_text(world, LOW);
}

#[then("acceptance is disabled")]
fn acceptance_disabled(world: &mut BddWorld) {
    equation_tool::can_accept(world, false);
}

#[then("the existing curve remains visible")]
fn curve_remains(world: &mut BddWorld) {
    equation_tool::is_at(world, 0);
    equation_preview::has_circle(world, 0.5, 0.6);
}

#[then("the radius is 5 mm")]
fn radius_kept(world: &mut BddWorld) {
    radius_is_5(world);
}

#[then("the minimum angle is 0 deg")]
fn low_kept(world: &mut BddWorld) {
    expect::field_value(world, LOW, "0 deg");
}

#[then("the maximum angle is 360 deg")]
fn high_kept(world: &mut BddWorld) {
    expect::field_value(world, HIGH, "360 deg");
}

#[then("149 dimensions are still needed")]
#[then("149 dimensions are needed")]
fn needs_149(world: &mut BddWorld) {
    expect::dimensions_needed(world, 149);
}

#[given("Equation Curve3 is open in the equation editor")]
fn third_in_editor(world: &mut BddWorld) {
    equation_tool::edit(world, THIRD);
}

#[when("the user check Show transform")]
fn show_transform(world: &mut BddWorld) {
    common::click_ui(world, TRANSFORM);
    expect::widget_checked(world, &[TRANSFORM], true);
}

#[then("X and Y display 0,000 mm")]
fn place_is_origin(world: &mut BddWorld) {
    for field in ["X", "Y"] {
        expect::field_value(world, field, "0.000 mm");
    }
}

#[then("Rotation displays 0,00 deg")]
fn rotation_is_zero(world: &mut BddWorld) {
    expect::field_value(world, "Rotation", "0.00 deg");
}

#[when("the user click the displayed X value")]
fn click_x(world: &mut BddWorld) {
    common::click_ui(world, "X");
}

/// A key goes to the field with the focus, thus the field of the radius must have it.
#[then("the radius expression remains selected")]
fn radius_has_focus(world: &mut BddWorld) {
    let radius = world.find_widget(RADIUS).expect("the field of the radius");
    assert!(radius.focused, "radius: expected the focus, got {radius:?}");
}

#[when("the user uncheck Show transform")]
fn hide_transform(world: &mut BddWorld) {
    common::click_ui(world, TRANSFORM);
    expect::widget_checked(world, &[TRANSFORM], false);
}

#[then("the transform row is hidden")]
fn transform_is_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Rotation"]);
}

#[when("the user press 6 and accept the edit")]
fn type_6_and_accept(world: &mut BddWorld) {
    common::type_value(world, "6");
    equation_tool::accept(world);
}
