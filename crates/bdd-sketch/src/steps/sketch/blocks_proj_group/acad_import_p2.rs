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
use cucumber::{then, when};

#[when("I import `fixtures/cad/acad-import/drw/a.dxf` with Specify Units mm")]
fn when_import_with_specify_units_mm(world: &mut BddWorld) {
    tool::select_drawing(world);
    tool::specify_millimeters(world);
}

#[when("I enable Constrain End Points and Apply geometric constraints")]
fn when_enable_end_points_and_geometric(world: &mut BddWorld) {
    tool::constrain(world);
}

#[when("I finish the import")]
fn when_finish_import(world: &mut BddWorld) {
    tool::finish(world);
}

#[when("I show constraint glyphs and measure the imported geometry")]
fn when_show_glyphs_and_measure(world: &mut BddWorld) {
    tool::show_marks(world);
    tool::measure_sides(world);
}

#[when("I close Measure and press Ctrl+Z once")]
fn when_close_measure_and_undo_once(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}

#[when("I press Ctrl+Z again")]
fn when_press_ctrl_z_again(world: &mut BddWorld) {
    ops::undo(world);
}

#[when("I press Ctrl+Y twice")]
fn when_press_ctrl_y_twice(world: &mut BddWorld) {
    ops::redo(world);
    ops::redo(world);
}

#[then("the rectangle and circle appear as continuous sketch curves")]
fn then_rect_and_circle_continuous(world: &mut BddWorld) {
    acad::assert_shapes_present(world);
    tool::curves_are_continuous(world);
}

#[then("the rectangle edges measure 20.000 mm and 10.000 mm")]
fn then_rect_edges_20_and_10_precise(world: &mut BddWorld) {
    tool::sides_are_measured(world);
}

#[then("the circle measures 3.000 mm radius and 6.000 mm diameter")]
fn then_circle_3_and_6_precise(world: &mut BddWorld) {
    tool::circle_is_measured(world);
}

#[then("the circle center is global X=0.000 mm, Y=30.000 mm, Z=5.000 mm")]
fn then_circle_center_precise(world: &mut BddWorld) {
    acad::assert_circle_center_global_mm(world, [0.0, 30.0, 5.0]);
    measure_tool::first_center_is(world, tool::CENTER);
}

#[then("the unit selector is enabled with mm initially shown")]
fn then_unit_selector_enabled_mm(world: &mut BddWorld) {
    expect::field_enabled(world, tool::UNITS, true);
    expect::field_value(world, tool::UNITS, "mm");
}

#[then("Apply geometric constraints becomes available")]
fn then_apply_geo_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &[tool::RELATE], true);
}

#[then("Import parametric constraints becomes disabled")]
fn then_import_param_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &[tool::PARAMETRIC], false);
}

#[then("Apply geometric constraints becomes disabled")]
fn then_apply_geo_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &[tool::RELATE], false);
}

#[then("Import parametric constraints becomes available")]
fn then_import_param_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &[tool::PARAMETRIC], true);
}

#[then("the sketch returns to Ready without imported geometry")]
fn then_returns_to_ready_without_geometry(world: &mut BddWorld) {
    tool::is_ready(world);
    acad::assert_shapes_absent(world);
    trace::is_unchanged(world);
}

#[then("the imported rectangle and circle disappear")]
fn then_imported_disappear(world: &mut BddWorld) {
    acad::assert_shapes_absent(world);
    trace::went_away(world);
}

#[then("the rectangle and circle return together")]
fn then_rect_and_circle_return(world: &mut BddWorld) {
    acad::assert_shapes_present(world);
    trace::came_back(world);
}
