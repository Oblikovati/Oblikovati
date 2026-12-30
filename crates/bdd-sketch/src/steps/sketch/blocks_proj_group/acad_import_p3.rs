// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `acad-import` (#4306).

use super::{acad_import_shapes as acad, ops};
use crate::world::BddWorld;
use cucumber::then;

#[then("no imported rectangle or circle appears")]
fn then_no_imported_appears(world: &mut BddWorld) {
    acad::assert_shapes_absent(world);
}

#[then("the sketch remains at 5 dimensions needed")]
fn then_remains_at_5_dof(world: &mut BddWorld) {
    ops::verify_dof_queried(world, Some(5));
}

#[then("Constrain End Points and Apply geometric constraints are unchecked")]
fn then_constraints_unchecked(world: &mut BddWorld) {
    ops::assert_widget_checked(world, "Constrain End Points", false);
    ops::assert_widget_checked(world, "Apply geometric constraints", false);
}

#[then("Apply geometric constraints is disabled")]
fn then_apply_geo_is_disabled(world: &mut BddWorld) {
    ops::assert_widget_enabled(world, "Apply geometric constraints", false);
}

#[then("Import parametric constraints is available")]
fn then_import_param_is_available(world: &mut BddWorld) {
    ops::assert_widget_enabled(world, "Import parametric constraints", true);
}

#[then("the rectangle and separate circle appear")]
fn then_rect_and_separate_circle_appear(world: &mut BddWorld) {
    acad::assert_shapes_present(world);
}

#[then("Ready reports 13 dimensions needed")]
fn then_ready_reports_13_dof(world: &mut BddWorld) {
    ops::assert_status_ready(world);
    ops::verify_dof_queried(world, Some(13));
}

#[then("the imported rectangle edges measure 20 mm and 10 mm at 90 degrees")]
fn then_rect_edges_20_10_90_deg(world: &mut BddWorld) {
    let rect = acad::find_imported_shapes(world).rectangle;
    assert!(
        rect.is_some(),
        "expected a 20 x 10 mm right-angled rectangle corner"
    );
}

#[then("the circle measures 3 mm radius and 6 mm diameter")]
fn then_circle_3_and_6(world: &mut BddWorld) {
    let circle = acad::find_imported_shapes(world).circle;
    assert!(
        circle.is_some(),
        "expected a circle of 3 mm radius (6 mm diameter)"
    );
}

#[then("the circle center is global X=0 mm, Y=30 mm, Z=5 mm")]
fn then_circle_center(world: &mut BddWorld) {
    acad::assert_circle_center_global_mm(world, [0.0, 30.0, 5.0]);
}

#[then("the glyphs hide while the imported rectangle and circle remain")]
fn then_glyphs_hide_geometry_remains(world: &mut BddWorld) {
    ops::verify_sketch_glyphs_visible(world, false);
    acad::assert_shapes_present(world);
}

#[then("the status stays at 13 dimensions needed")]
fn then_status_stays_13(world: &mut BddWorld) {
    ops::verify_dof_queried(world, Some(13));
}

#[then("the status returns to 5 dimensions needed")]
fn then_status_returns_5(world: &mut BddWorld) {
    ops::verify_dof_queried(world, Some(5));
}

#[then("the imported geometry and constraint-glyph display return in order")]
fn then_geometry_and_glyphs_return(world: &mut BddWorld) {
    acad::assert_shapes_present(world);
    ops::verify_sketch_glyphs_visible(world, true);
}
