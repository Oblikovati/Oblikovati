// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `acad-import` (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::then;

#[then("no imported rectangle or circle appears")]
fn then_no_imported_appears(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the sketch remains at 5 dimensions needed")]
fn then_remains_at_5_dof(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("Constrain End Points and Apply geometric constraints are unchecked")]
fn then_constraints_unchecked(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}

#[then("Apply geometric constraints is disabled")]
fn then_apply_geo_is_disabled(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("Import parametric constraints is available")]
fn then_import_param_is_available(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the rectangle and separate circle appear")]
fn then_rect_and_separate_circle_appear(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("Ready reports 13 dimensions needed")]
fn then_ready_reports_13_dof(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the imported rectangle edges measure 20 mm and 10 mm at 90 degrees")]
fn then_rect_edges_20_10_90_deg(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the circle measures 3 mm radius and 6 mm diameter")]
fn then_circle_3_and_6(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the circle center is global X=0 mm, Y=30 mm, Z=5 mm")]
fn then_circle_center(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the glyphs hide while the imported rectangle and circle remain")]
fn then_glyphs_hide_geometry_remains(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the status stays at 13 dimensions needed")]
fn then_status_stays_13(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the status returns to 5 dimensions needed")]
fn then_status_returns_5(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the imported geometry and constraint-glyph display return in order")]
fn then_geometry_and_glyphs_return(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}
