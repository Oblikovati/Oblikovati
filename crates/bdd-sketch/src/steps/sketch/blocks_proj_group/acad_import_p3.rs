// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `acad-import` (#4306, #4430).

use super::{acad_import_shapes as acad, drawing_tool as tool, ops};
use crate::{
    steps::{
        expect,
        sketch::{measure_tool, trace},
    },
    world::BddWorld,
};
use cucumber::then;

#[then("no imported rectangle or circle appears")]
fn then_no_imported_appears(world: &mut BddWorld) {
    acad::assert_shapes_absent(world);
    trace::is_unchanged(world);
}

#[then("the sketch remains at 5 dimensions needed")]
fn then_remains_at_5_dof(world: &mut BddWorld) {
    expect::dimensions_needed(world, 5);
}

#[then("Constrain End Points and Apply geometric constraints are unchecked")]
fn then_constraints_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &[tool::JOIN, tool::RELATE], false);
}

#[then("Apply geometric constraints is disabled")]
fn then_apply_geo_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &[tool::RELATE], false);
}

#[then("Import parametric constraints is available")]
fn then_import_param_is_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &[tool::PARAMETRIC], true);
}

#[then("the rectangle and separate circle appear")]
fn then_rect_and_separate_circle_appear(world: &mut BddWorld) {
    acad::assert_shapes_present(world);
}

#[then("Ready reports 13 dimensions needed")]
fn then_ready_reports_13_dof(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, 13);
}

#[then("the imported rectangle edges measure 20 mm and 10 mm at 90 degrees")]
fn then_rect_edges_20_10_90_deg(world: &mut BddWorld) {
    tool::sides_are_measured(world);
    measure_tool::reports(world, &["Angle 90.00 deg"]);
}

#[then("the circle measures 3 mm radius and 6 mm diameter")]
fn then_circle_3_and_6(world: &mut BddWorld) {
    tool::circle_is_measured(world);
}

#[then("the circle center is global X=0 mm, Y=30 mm, Z=5 mm")]
fn then_circle_center(world: &mut BddWorld) {
    acad::assert_circle_center_global_mm(world, [0.0, 30.0, 5.0]);
    measure_tool::first_center_is(world, tool::CENTER);
}

#[then("the glyphs hide while the imported rectangle and circle remain")]
fn then_glyphs_hide_geometry_remains(world: &mut BddWorld) {
    ops::verify_sketch_glyphs_visible(world, false);
    acad::assert_shapes_present(world);
}

#[then("the status stays at 13 dimensions needed")]
fn then_status_stays_13(world: &mut BddWorld) {
    expect::dimensions_needed(world, 13);
}

#[then("the status returns to 5 dimensions needed")]
fn then_status_returns_5(world: &mut BddWorld) {
    expect::dimensions_needed(world, 5);
}

#[then("the imported geometry and constraint-glyph display return in order")]
fn then_geometry_and_glyphs_return(world: &mut BddWorld) {
    acad::assert_shapes_present(world);
    ops::verify_sketch_glyphs_visible(world, true);
}
