// SPDX-License-Identifier: GPL-2.0-only
//! Polar equation curves in their panel (equation-curve-07, -12, -13) (#4306, #4430).

use super::{
    common,
    equation_curve_creation_steps_a::{EXPLICIT_FIELD, close_details},
    equation_preview,
    equation_tool::{self, QUARTER, UNITS},
};
use crate::{
    steps::{drawing::panel_fields::enter_text, expect},
    world::BddWorld,
};
use cucumber::{given, then, when};

const THIRD: &str = "Equation Curve3";

#[when("the user select Polar")]
fn select_polar(world: &mut BddWorld) {
    equation_tool::choose(world, &["Polar"]);
}

#[then("the panel shows r(a), amin zero, and amax 360deg")]
fn explicit_polar_defaults(world: &mut BddWorld) {
    expect::text_shown(world, &["r(a)"]);
    expect::field_value(world, "amin", "0");
    expect::field_value(world, "amax", "360deg");
}

#[when("the user enter 5 and enable Show units")]
fn enter_5_with_units(world: &mut BddWorld) {
    enter_text(world, "r(a)", "5");
    common::click_ui(world, UNITS);
}

#[then("the radius expression displays 5 mm and a closed circular preview is visible")]
fn circle_preview(world: &mut BddWorld) {
    expect::field_value(world, "r(a)", "5 mm");
    equation_preview::is_drawn(world, &equation_preview::arc(0.5, 360.0));
}

#[then("Equation Curve3 appears in the browser and 149 dimensions are needed")]
fn third_is_added(world: &mut BddWorld) {
    equation_tool::is_added(world);
    third_returns(world);
}

#[then("that curve and entry disappear and 146 dimensions are needed")]
fn third_is_undone(world: &mut BddWorld) {
    expect::browser_rows(world, &[THIRD], false);
    expect::dimensions_needed(world, 146);
    equation_tool::is_at(world, 1);
}

#[then("they return and 149 dimensions are needed")]
fn third_returns(world: &mut BddWorld) {
    expect::browser_rows(world, &[THIRD], true);
    expect::dimensions_needed(world, 149);
    equation_tool::is_at(world, 0);
}

#[given("the user zooms into the origin and opens Equation Curve")]
fn open_near_origin(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    super::super::pick::look_at_area(world, [0.0; 2], 0.6);
    equation_tool::open(world);
    // The panel starts with the form of the last curve, also of one in an earlier document.
    equation_tool::choose(world, &["Cartesian"]);
}

#[given("the user opens Equation Curve")]
#[given("the user opens a fresh Equation Curve panel")]
fn open_panel(world: &mut BddWorld) {
    equation_tool::open(world);
}

#[given("Equation Curve is newly opened in the recorded enlarged Sketch1")]
#[given("the recorded Equation Curve panel is open")]
#[given("the fresh Equation Curve panel is open")]
fn panel_is_open(world: &mut BddWorld) {
    equation_tool::is_open(world, true);
}

#[when("the user select Explicit and enter x")]
fn explicit_x(world: &mut BddWorld) {
    equation_tool::choose(world, &["Explicit"]);
    enter_text(world, EXPLICIT_FIELD, "x");
}

#[then("a straight preview appears and acceptance is enabled")]
fn straight_preview(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let is_explicit = nodes.iter().any(|node| node.name == EXPLICIT_FIELD);
    // y = x, or the radius t at the angle 0.
    let end = if is_explicit { [0.1, 0.1] } else { [0.1, 0.0] };
    equation_preview::is_drawn(world, &equation_preview::line(end));
    equation_tool::can_accept(world, true);
}

#[when("the user append multiplication and another x")]
fn append_times_x(world: &mut BddWorld) {
    for key in ["*", "x"] {
        common::type_value(world, key);
    }
}

#[when("the user dismiss those details and append /1 to the expression")]
fn dismiss_and_append(world: &mut BddWorld) {
    close_details(world);
    enter_text(world, EXPLICIT_FIELD, "x*x/1");
}

#[then("the warning clears and a bowed preview appears")]
fn bowed_preview(world: &mut BddWorld) {
    expect::text_absent(world, &["Equation warning"]);
    equation_preview::is_drawn(world, &equation_preview::parabola());
}

#[then("Ready appears with the curved segment retained")]
fn curved_segment_is_added(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    equation_tool::is_added(world);
}

#[then("that segment disappears")]
#[then("the applied segment disappears")]
fn segment_disappears(world: &mut BddWorld) {
    equation_tool::is_at(world, 1);
}

#[then("that segment returns")]
fn segment_returns(world: &mut BddWorld) {
    equation_tool::is_at(world, 0);
}

#[when("the user select Parametric and Polar")]
fn select_parametric_polar(world: &mut BddWorld) {
    equation_tool::choose(world, &QUARTER.form);
}

#[then("separate radius and angle equation fields and t bounds appear")]
fn parametric_polar_fields(world: &mut BddWorld) {
    expect::text_shown(world, &["r(t)", "a(t)", "tmin", "tmax"]);
}

#[when("the user enter radius 1 and angle t")]
fn radius_1_angle_t(world: &mut BddWorld) {
    enter_text(world, "r(t)", "1");
    enter_text(world, "a(t)", "t");
}

#[then("radius displays 1 mm and angle displays 1 deg * t")]
fn units_of_radius_and_angle(world: &mut BddWorld) {
    expect::field_value(world, "r(t)", "1 mm");
    expect::field_value(world, "a(t)", "1 deg * t");
}

#[when("the user replace the angle with 90*t and check Show units again")]
fn angle_90_with_units(world: &mut BddWorld) {
    enter_text(world, "a(t)", "90*t");
    common::click_ui(world, UNITS);
    expect::widget_checked(world, &[UNITS], true);
}

#[then("the angle displays 90 deg * t")]
fn angle_with_units(world: &mut BddWorld) {
    expect::field_value(world, "a(t)", "90 deg * t");
}

#[then("the panel closes and a quarter-turn-shaped segment is retained")]
fn quarter_turn_is_added(world: &mut BddWorld) {
    equation_tool::is_open(world, false);
    equation_tool::is_added(world);
    let [start, end] = equation_tool::ends(world);
    let near = |at: [f64; 2], wanted: [f64; 2]| {
        (at[0] - wanted[0]).hypot(at[1] - wanted[1]) < 1.0e-6 // tol:test
    };
    assert!(
        near(start, [0.1, 0.0]) && near(end, [0.0, 0.1]),
        "quarter turn of 1 mm: got {start:?} to {end:?} (cm)"
    );
}

#[given(
    "the user opens Equation Curve, chooses Parametric and Polar, and enters radius 1 with t bounds 0 to 1"
)]
fn open_polar_with_radius(world: &mut BddWorld) {
    equation_tool::open(world);
    equation_tool::choose(world, &QUARTER.form);
    for (field, value) in [("r(t)", "1"), ("tmin", "0"), ("tmax", "1")] {
        enter_text(world, field, value);
    }
}
