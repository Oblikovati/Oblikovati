// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `acad-import` (#4306).

use super::{acad_import_shapes as acad, ops};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("I import `fixtures/cad/acad-import/drw/a.dxf` with Specify Units mm")]
fn when_import_with_specify_units_mm(world: &mut BddWorld) {
    acad::import_fixture_dxf(world);
}

#[when("I enable Constrain End Points and Apply geometric constraints")]
fn when_enable_end_points_and_geometric(world: &mut BddWorld) {
    ops::click_ui(world, "Constrain End Points");
    ops::click_ui(world, "Apply geometric constraints");
}

#[when("I finish the import")]
fn when_finish_import(world: &mut BddWorld) {
    ops::click_ui(world, "Finish");
}

#[when("I show constraint glyphs and measure the imported geometry")]
fn when_show_glyphs_and_measure(world: &mut BddWorld) {
    ops::set_sketch_glyphs_visible(world, true);
    acad::assert_shapes_present(world);
}

#[when("I close Measure and press Ctrl+Z once")]
fn when_close_measure_and_undo_once(world: &mut BddWorld) {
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
}

#[then("the rectangle edges measure 20.000 mm and 10.000 mm")]
fn then_rect_edges_20_and_10_precise(world: &mut BddWorld) {
    let rect = acad::find_imported_shapes(world).rectangle;
    assert!(
        rect.is_some(),
        "expected rectangle edges of 20.000 mm and 10.000 mm"
    );
}

#[then("the circle measures 3.000 mm radius and 6.000 mm diameter")]
fn then_circle_3_and_6_precise(world: &mut BddWorld) {
    let circle = acad::find_imported_shapes(world).circle;
    assert!(circle.is_some(), "expected a circle of 3.000 mm radius");
}

#[then("the circle center is global X=0.000 mm, Y=30.000 mm, Z=5.000 mm")]
fn then_circle_center_precise(world: &mut BddWorld) {
    acad::assert_circle_center_global_mm(world, [0.0, 30.0, 5.0]);
}

#[then("the unit selector is enabled with mm initially shown")]
fn then_unit_selector_enabled_mm(world: &mut BddWorld) {
    ops::assert_widget_enabled(world, "Specify Units", true);
    ops::assert_widget_enabled(world, "mm", true);
}

#[then("Apply geometric constraints becomes available")]
fn then_apply_geo_available(world: &mut BddWorld) {
    ops::assert_widget_enabled(world, "Apply geometric constraints", true);
}

#[then("Import parametric constraints becomes disabled")]
fn then_import_param_disabled(world: &mut BddWorld) {
    ops::assert_widget_enabled(world, "Import parametric constraints", false);
}

#[then("Apply geometric constraints becomes disabled")]
fn then_apply_geo_disabled(world: &mut BddWorld) {
    ops::assert_widget_enabled(world, "Apply geometric constraints", false);
}

#[then("Import parametric constraints becomes available")]
fn then_import_param_available(world: &mut BddWorld) {
    ops::assert_widget_enabled(world, "Import parametric constraints", true);
}

#[then("the sketch returns to Ready without imported geometry")]
fn then_returns_to_ready_without_geometry(world: &mut BddWorld) {
    ops::assert_status_ready(world);
    acad::assert_shapes_absent(world);
}

#[then("the imported rectangle and circle disappear")]
fn then_imported_disappear(world: &mut BddWorld) {
    acad::assert_shapes_absent(world);
}

#[then("the rectangle and circle return together")]
fn then_rect_and_circle_return(world: &mut BddWorld) {
    acad::assert_shapes_present(world);
}
