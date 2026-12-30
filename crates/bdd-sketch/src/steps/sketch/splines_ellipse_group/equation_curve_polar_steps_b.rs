// SPDX-License-Identifier: GPL-2.0-only
//! Parametric polar equation curves and their buttons (equation-curve-14 to -17) (#4306, #4430).

use super::super::dimensions_group::annotation;
use super::{
    common,
    equation_curve_editing_steps_b::look_at_polygon,
    equation_preview,
    equation_tool::{self, QUARTER},
};
use crate::{
    steps::{drawing::panel_fields::enter_text, expect},
    world::BddWorld,
};
use cucumber::{given, then, when};

const RADIUS: &str = "r(t)";
const ANGLE: &str = "a(t)";
const APPLY: &str = "Apply";

fn range_is_0_to_1(world: &BddWorld) {
    expect::field_value(world, "tmin", "0");
    expect::field_value(world, "tmax", "1");
}

fn both_are_zero(world: &BddWorld) {
    for field in [RADIUS, ANGLE] {
        expect::field_value(world, field, "0");
    }
}

#[given("radius is 1 and the parameter range is 0 to 1")]
fn radius_1(world: &mut BddWorld) {
    expect::field_value(world, RADIUS, "1");
    range_is_0_to_1(world);
}

#[when("the user enter a constant angle 90")]
fn constant_angle(world: &mut BddWorld) {
    enter_text(world, ANGLE, "90");
}

#[then("acceptance is disabled and a warning is visible")]
fn constant_angle_refused(world: &mut BddWorld) {
    equation_tool::can_accept(world, false);
    expect::text_shown(world, &["Equation warning"]);
}

#[then("the incomplete 90* expression is red")]
fn incomplete_is_red(world: &mut BddWorld) {
    equation_tool::is_refused(world, ANGLE, "90*");
}

#[when("the user append t")]
fn append_t(world: &mut BddWorld) {
    common::type_value(world, "t");
}

#[then("acceptance is enabled and the round preview is shown")]
fn round_preview(world: &mut BddWorld) {
    equation_tool::can_accept(world, true);
    equation_preview::is_drawn(world, &equation_preview::arc(0.1, 90.0));
}

#[when("the user open its mini-toolbar options dropdown")]
fn open_options(world: &mut BddWorld) {
    // The ribbon has a control with a similar name, thus the name must be exact.
    let clicked = world.click_widget_with_role("Options", "button");
    clicked.expect("options of the Equation Curve panel");
}

#[then("Pin Mini-Toolbar Position and Auto Fade are listed")]
fn options_are_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade"]);
}

#[then("both the options menu and creation panel close and Ready returns")]
fn all_closed(world: &mut BddWorld) {
    equation_tool::is_open(world, false);
    expect::text_absent(world, &["Pin Mini-Toolbar Position"]);
    expect::status(world, &["Ready"]);
}

#[given("the user opens Equation Curve and chooses Parametric and Polar with t bounds 0 to 1")]
fn open_polar(world: &mut BddWorld) {
    equation_tool::open(world);
    equation_tool::choose(world, &QUARTER.form);
}

#[given("a fresh Parametric Polar panel has t bounds 0 to 1")]
fn fresh_polar(world: &mut BddWorld) {
    equation_tool::has_form(world, &QUARTER.form);
    range_is_0_to_1(world);
}

#[when("the user enter radius t with angle zero")]
fn radius_t(world: &mut BddWorld) {
    enter_text(world, RADIUS, "t");
    enter_text(world, ANGLE, "0");
}

#[when("the user hover the green plus")]
fn hover_apply(world: &mut BddWorld) {
    world
        .hover_widget(APPLY)
        .expect("move the pointer to Apply");
}

/// The button has the same accessible name, thus the tooltip is one more text.
#[then("its tooltip says Apply")]
fn tooltip_says_apply(world: &mut BddWorld) {
    let shown = || {
        let nodes = world.query_widgets().unwrap_or_default();
        let tips = nodes.iter().filter(|node| node.role != "button");
        tips.filter(|node| node.name == APPLY).count() > 0
    };
    let settled =
        crate::wait::wait_for(std::time::Duration::from_secs(3), || shown().then_some(()));
    assert!(settled.is_some(), "tooltip: expected {APPLY:?}");
}

#[then("the segment is committed and the panel stays open")]
fn applied_and_open(world: &mut BddWorld) {
    equation_tool::is_added(world);
    equation_tool::is_open(world, true);
}

#[then("both expressions reset to zero with acceptance disabled")]
fn reset_and_disabled(world: &mut BddWorld) {
    both_are_zero(world);
    equation_tool::can_accept(world, false);
}

#[when("the user cancel that reset panel")]
#[when("the user click the red X")]
#[when("the user cancel the inspection")]
fn cancel_panel(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
    equation_tool::is_open(world, false);
}

#[then("Ready returns and the applied segment is retained")]
#[then("Ready returns and the previous accepted geometry remains visible")]
fn ready_and_unchanged(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    equation_tool::is_at(world, 0);
}

#[given(
    "the user opens Equation Curve, selects Parametric and Polar, and selects the radius equation"
)]
fn open_polar_at_radius(world: &mut BddWorld) {
    open_polar(world);
    common::click_ui(world, RADIUS);
}

#[given("a fresh Parametric Polar invocation has both expressions reset to zero")]
fn fresh_polar_is_zero(world: &mut BddWorld) {
    equation_tool::has_form(world, &QUARTER.form);
    both_are_zero(world);
}

#[given("the radius equation is selected")]
fn radius_is_selected(world: &mut BddWorld) {
    let field = world.find_widget(RADIUS).expect("the field of the radius");
    assert!(field.focused, "radius: expected the focus, got {field:?}");
}

#[given("its radius expression is selected")]
fn edited_radius_is_selected(world: &mut BddWorld) {
    let field = world.find_widget("r(a)").expect("the field of the radius");
    assert!(field.focused, "radius: expected the focus, got {field:?}");
}

#[when("the user click the recorded polygon dimension annotation")]
fn click_dimension(world: &mut BddWorld) {
    look_at_polygon(world);
    annotation::click(world, "1");
}

#[then("d37 is inserted into the radius equation and the dimension is highlighted")]
fn dimension_is_inserted(world: &mut BddWorld) {
    expect::field_value(world, RADIUS, "d37");
    annotation::has_selection_color(world, "1", true);
}

#[when("the user tab to the angle equation and enter t")]
fn tab_to_angle(world: &mut BddWorld) {
    common::tap_key_step(world, "Tab");
    common::type_value(world, "t");
    expect::field_value(world, ANGLE, "t");
}
