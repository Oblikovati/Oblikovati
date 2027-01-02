// SPDX-License-Identifier: GPL-2.0-only
//! Extrude makes a surface from a profile or from an open curve (#4424, #4432).

use super::extrude_ops::{COMMAND, TITLE, accept, open_circle_on_block, undo_and_redo};
use crate::{
    steps::{
        expect,
        part::{drawn_part, panel, preview_view, shared::open_part_fixture, solid_pick},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const OUTPUT: &str = "Surface Output";
const SURFACE: &str = "ExtrusionSrf1";
const SURFACE_BODIES: &str = "Surface Bodies(1)";

fn enable_surface_output(world: &mut BddWorld) {
    panel::press(world, OUTPUT, "check box");
    expect::widget_checked(world, &[OUTPUT], true);
}

fn shows_one_curve_and_surface_name(world: &mut BddWorld) {
    // An empty field shows "0 (min 1)", thus the number alone is not sufficient.
    panel::field_holds(world, "Profiles", "1 (min 1)");
    panel::field_holds(world, "Body Name", "Srf1");
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with the circular profile selected in a 10 mm Extrude preview"
)]
fn given_circle_with_preview(world: &mut BddWorld) {
    open_circle_on_block(world);
    panel::enter(world, "Distance", "10 mm");
    preview_view::shown_on_a_side(world);
}

#[when("the output-type icon is clicked")]
fn when_select_surface_output(world: &mut BddWorld) {
    enable_surface_output(world);
}

#[then("input shows 1 Curve and Body Name shows Srf1")]
fn then_input_is_one_curve(world: &mut BddWorld) {
    shows_one_curve_and_surface_name(world);
}

#[then("ExtrusionSrf1 and Surface Bodies(1) appear beside Solid Bodies(1)")]
fn then_surface_is_beside_the_solid(world: &mut BddWorld) {
    let rows = [SURFACE, SURFACE_BODIES, "Solid Bodies(1)"];
    expect::browser_rows(world, &rows, true);
    panel::healthy(world, SURFACE);
}

#[then("the surface disappears then returns")]
fn then_surface_returns(world: &mut BddWorld) {
    // The step before looks only at the solid, which the surface does not change.
    undo_and_redo(world, |world| {
        expect::browser_rows(world, &[SURFACE, SURFACE_BODIES], false);
    });
    then_surface_is_beside_the_solid(world);
}

#[given("a writable copy of `fixtures/cad/split/short-line.opd` is open")]
fn given_open_line(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/split/short-line.opd");
}

#[given("Sketch1 contains one finished open line segment")]
fn given_one_line(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1"], true);
    let lines = drawn_part::middles_of_lines(world, 0).len();
    assert_eq!(lines, 1, "lines in Sketch1");
}

#[when("the user starts Extrude and enables Surface output from the breadcrumb row")]
fn when_start_surface(world: &mut BddWorld) {
    panel::open(world, COMMAND, TITLE);
    enable_surface_output(world);
}

#[when("the user selects the curve and specifies a valid distance")]
fn when_select_curve(world: &mut BddWorld) {
    let [x, y] = drawn_part::middles_of_lines(world, 0)[0];
    panel::press(world, "Profiles", "button");
    solid_pick::click_space(world, [x, y, 0.0]);
    panel::enter(world, "Distance", "5 mm");
}

#[then("the panel reports one curve and offers a surface body name")]
fn then_one_curve(world: &mut BddWorld) {
    shows_one_curve_and_surface_name(world);
}

#[when("the user accepts the feature")]
fn when_accept(world: &mut BddWorld) {
    accept(world, SURFACE);
}

#[then("a surface body is present and no solid body is added")]
fn then_only_a_surface(world: &mut BddWorld) {
    expect::browser_rows(world, &[SURFACE, SURFACE_BODIES], true);
    expect::solid_count(world, 0);
}
